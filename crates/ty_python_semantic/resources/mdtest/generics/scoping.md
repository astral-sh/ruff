# Scoping rules for type variables

```toml
[environment]
python-version = "3.12"
```

Most of these tests come from the [Scoping rules for type variables] section of the typing spec.

## Typevar used outside of generic function or class

Typevars may only be used in generic function or class definitions.

```py
from typing import TypeVar

T = TypeVar("T")

# error: [unbound-type-variable]
x: T

class C:
    # error: [unbound-type-variable]
    x: T

def f() -> None:
    # error: [unbound-type-variable]
    x: T
```

## Constructor calls require bound type variables

A type argument in a constructor call must be bound in an enclosing generic scope. Assigning the
result to a variable does not introduce a generic context, and nested type arguments follow the same
rule.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

# error: [unbound-type-variable]
list[T]()
# error: [unbound-type-variable]
items = list[T]()
# error: [unbound-type-variable]
list[list[T]]()

class Box(Generic[T]): ...

# error: [unbound-type-variable]
Box[T]()
```

Generic functions and classes can use their own type variables when calling constructors.

```py
def make(value: T) -> list[T]:
    result = list[T]([value])
    reveal_type(result)  # revealed: list[T@make]
    return result

class Factory(Generic[T]):
    def make(self, value: T) -> list[T]:
        return list[T]([value])

def modern[T](value: T) -> list[T]:
    return list[T]([value])
```

An alias assignment or a class base can introduce a generic context. Calling a generic alias without
explicit type arguments also remains valid.

```py
Alias = list[T]
reveal_type(Alias[int]())  # revealed: list[int]
Alias()

class Derived(list[T]): ...
```

## Constructor calls in stubs

Constructor calls in stubs follow the same scoping rules as calls in Python source files.

```pyi
from typing import TypeVar

T = TypeVar("T")

# error: [unbound-type-variable]
list[T]()
# error: [unbound-type-variable]
items = list[T]()
```

## Legacy typevar used multiple times

> A type variable used in a generic function could be inferred to represent different types in the
> same code block.

This only applies to typevars defined using the legacy syntax, since the PEP 695 syntax creates a
new distinct typevar for each occurrence.

```py
from typing import TypeVar

T = TypeVar("T")

def f1(x: T) -> T:
    return x

def f2(x: T) -> T:
    return x

f1(1)
f2("a")
```

## Typevar inferred multiple times

> A type variable used in a generic function could be inferred to represent different types in the
> same code block.

This also applies to a single generic function being used multiple times, instantiating the typevar
to a different type each time.

```py
def f[T](x: T) -> T:
    return x

reveal_type(f(1))  # revealed: Literal[1]
reveal_type(f("a"))  # revealed: Literal["a"]
```

## Methods can mention class typevars

> A type variable used in a method of a generic class that coincides with one of the variables that
> parameterize this class is always bound to that variable.

```py
class C[T]:
    def m1(self, x: T) -> T:
        return x

    def m2(self, x: T) -> T:
        return x

c: C[int] = C[int]()
c.m1(1)
c.m2(1)
# error: [invalid-argument-type] "Argument to bound method `C.m2` is incorrect: Expected `int`, found `Literal["string"]`"
c.m2("string")
```

## Passing bounded class typevars to broader parameters

A class typevar is fixed by the receiver. Passing it to an `object` parameter must not infer a new
specialization of the class typevar from that parameter's annotation.

```py
class G[T: int]:
    def takes_object(self, value: object) -> None: ...
    def echo(self, value: T) -> T:
        return value

    def caller(self, value: T, other: "G[int]") -> None:
        self.takes_object(value)
        other.takes_object(value)
        reveal_type(self.echo(value))  # revealed: T@G
        # error: [invalid-argument-type] "Expected `int`"
        other.echo("bad")

    def explicit_receiver(self: "G[T]", value: T) -> None:
        self.takes_object(value)
```

The same applies to classmethods and to membership tests, which call `__contains__`.

```py
class Container[T: int]:
    @classmethod
    def takes_object(cls, value: object) -> None: ...
    def __contains__(self, value: object) -> bool:
        return False

    def caller(self, value: T) -> None:
        self.takes_object(value)
        self.__contains__(value)
        reveal_type(value in self)  # revealed: bool
```

## Passing class typevars to a superclass of their bound

The parameter need not be `object`: any superclass of the typevar's bound accepts its values.

```py
class Base: ...
class Child(Base): ...

class G[T: Child]:
    def takes_base(self, value: Base) -> None: ...
    def caller(self, value: T) -> None:
        self.takes_base(value)
```

## Passing constrained class typevars to broader parameters

Every allowed specialization is assignable to `object`, without selecting one of the constraints
again at the method call.

```py
class G[T: (int, str)]:
    def takes_object(self, value: object) -> None: ...
    def echo(self, value: T) -> T:
        return value

    def caller(self, value: T) -> None:
        self.takes_object(value)
        reveal_type(self.echo(value))  # revealed: T@G
```

## Passing legacy class typevars to broader parameters

Legacy class typevars follow the same rule.

```py
from typing import Generic, TypeVar

T = TypeVar("T", bound=int)

class G(Generic[T]):
    def takes_object(self, value: object) -> None: ...
    def caller(self, value: T) -> None:
        self.takes_object(value)
```

## Functions on generic classes are descriptors

This repeats the tests in the [Functions as descriptors](../call/methods.md) test suite, but on a
generic class. This ensures that we are carrying any specializations through the entirety of the
descriptor protocol, which is how `self` parameters are bound to instance methods.

```py
from inspect import getattr_static

class C[T]:
    def f(self, x: T) -> str:
        return "a"

reveal_type(getattr_static(C[int], "f"))  # revealed: def f(self, x: int) -> str
reveal_type(getattr_static(C[int], "f").__get__)  # revealed: <method-wrapper '__get__' of function 'f'>
reveal_type(getattr_static(C[int], "f").__get__(None, C[int]))  # revealed: def f(self, x: int) -> str
# revealed: bound method C[int].f(x: int) -> str
reveal_type(getattr_static(C[int], "f").__get__(C[int](), C[int]))

reveal_type(C[int].f)  # revealed: def f(self, x: int) -> str
reveal_type(C[int]().f)  # revealed: bound method C[int].f(x: int) -> str

bound_method = C[int]().f
reveal_type(bound_method.__self__)  # revealed: C[int]
reveal_type(bound_method.__func__)  # revealed: def f(self, x: int) -> str

reveal_type(C[int]().f(1))  # revealed: str
reveal_type(bound_method(1))  # revealed: str

# error: [invalid-argument-type] "Argument to function `C.f` is incorrect: Argument type `Literal[1]` does not satisfy upper bound `C[int]` of type variable `Self`"
C[int].f(1)  # error: [missing-argument]
reveal_type(C[int].f(C[int](), 1))  # revealed: str

class D[U](C[U]):
    pass

reveal_type(D[int]().f)  # revealed: bound method D[int].f(x: int) -> str
```

## Methods can mention other typevars

> A type variable used in a method that does not match any of the variables that parameterize the
> class makes this method a generic function in that variable.

```py
from typing import TypeVar, Generic

T = TypeVar("T")
S = TypeVar("S")

class Legacy(Generic[T]):
    def m(self, x: T, y: S) -> S:
        return y

legacy: Legacy[int] = Legacy[int]()
reveal_type(legacy.m(1, "string"))  # revealed: Literal["string"]
```

The class typevar in the method signature does not bind a _new_ instance of the typevar; it was
already solved and specialized when the class was specialized:

```py
from ty_extensions._internal import generic_context

legacy.m("string", None)  # error: [invalid-argument-type]
reveal_type(legacy.m)  # revealed: bound method Legacy[int].m[S](x: int, y: S) -> S
# revealed: ty_extensions._internal.GenericContext[T@Legacy]
reveal_type(generic_context(Legacy))
# revealed: ty_extensions._internal.GenericContext[Self@m, S@m]
reveal_type(generic_context(legacy.m))
```

With PEP 695 syntax, it is clearer that the method uses a separate typevar:

```py
class C[T]:
    def m[S](self, x: T, y: S) -> S:
        return y

c: C[int] = C()
reveal_type(c.m(1, "string"))  # revealed: Literal["string"]
```

## Unbound typevars

> Unbound type variables should not appear in the bodies of generic functions, or in the class
> bodies apart from method definitions.

This is true with the legacy syntax:

```py
from typing import TypeVar, Generic

T = TypeVar("T")
S = TypeVar("S")

def f(x: T) -> None:
    x: list[T] = []
    # error: [unbound-type-variable]
    y: list[S] = []

class C(Generic[T]):
    # error: [unbound-type-variable]
    x: list[S] = []

    # This is not an error, as shown in the previous test
    def m(self, x: S) -> S:
        return x
```

This is true with PEP 695 syntax, as well, though we must use the legacy syntax to define the
unbound typevars:

`pep695.py`:

```py
from typing import TypeVar

S = TypeVar("S")

def f[T](x: T) -> None:
    x: list[T] = []
    # error: [unbound-type-variable]
    y: list[S] = []

class C[T]:
    # error: [unbound-type-variable]
    x: list[S] = []

    def m1(self, x: S) -> S:
        return x

    def m2[S](self, x: S) -> S:
        return x
```

## Should `Callable` annotations create an implicit generic context?

There is disagreement among type checkers around how to handle this case. For now, we do not emit an
error on the following snippet, but we may change this in the future.

```py
from typing import TypeVar, Callable
from ty_extensions._internal import generic_context

T = TypeVar("T")

x: Callable[[T], T] = lambda obj: obj

# TODO: if we decide that `Callable` annotations always create an implicit generic context,
# all of these revealed types and `invalid-argument-type` diagnostics are incorrect.
# If we decide that they do not, we should emit `unbound-type-variable` on both the
# declaration of `x` in the global scope and the parameter annotation of `y`.
#
# NOTE: all the `reveal_type`s are inside a function here so that we test the behaviour
# of the declared type (from the annotation) rather than the local inferred type
def test(y: Callable[[T], T]):
    # revealed: None
    reveal_type(generic_context(x))
    # revealed: (<TypeVar instance 'T'>, /) -> <TypeVar instance 'T'>
    reveal_type(x)
    # error: [invalid-argument-type]
    # revealed: <TypeVar instance 'T'>
    reveal_type(x(42))

    # revealed: None
    reveal_type(generic_context(y))
    # revealed: (T@test, /) -> T@test
    reveal_type(y)
    # error: [invalid-argument-type]
    # revealed: T@test
    reveal_type(y(42))
```

## Nested formal typevars must be distinct

Generic functions and classes can be nested in each other, but it is an error for the same typevar
to be used in nested generic definitions.

Note that the typing spec only mentions two specific versions of this rule:

> A generic class definition that appears inside a generic function should not use type variables
> that parameterize the generic function.

and

> A generic class nested in another generic class cannot use the same type variables.

We assume that the more general form holds.

### Generic function within generic function

```py
def f[T](x: T, y: T) -> None:
    def ok[S](a: S, b: S) -> None: ...

    # snapshot: shadowed-type-variable
    def bad[T](a: T, b: T) -> None: ...
```

```snapshot
error[shadowed-type-variable]: Generic function `bad` uses type variable `T` already bound by an enclosing scope
 --> src/mdtest_snippet.py:5:9
  |
5 |     def bad[T](a: T, b: T) -> None: ...
  |         ^^^ `T` used in function definition here
  |
 ::: src/mdtest_snippet.py:1:5
  |
1 | def f[T](x: T, y: T) -> None:
  |     ------------------------ Type variable `T` is bound in this enclosing scope
```

### Generic TypeVarTuple within generic function

```py
def outer[*Ts](*args: *Ts) -> None:
    def ok[*Us](*ok_args: *Us) -> None: ...

    # snapshot: shadowed-type-variable
    def bad[*Ts](*bad_args: *Ts) -> None: ...
```

```snapshot
error[shadowed-type-variable]: Generic function `bad` uses TypeVarTuple `Ts` already bound by an enclosing scope
 --> src/mdtest_snippet.py:5:9
  |
5 |     def bad[*Ts](*bad_args: *Ts) -> None: ...
  |         ^^^ `Ts` used in function definition here
  |
 ::: src/mdtest_snippet.py:1:5
  |
1 | def outer[*Ts](*args: *Ts) -> None:
  |     ------------------------------ TypeVarTuple `Ts` is bound in this enclosing scope
```

### Generic method within generic class

```py
class C[T]:
    def ok[S](self, a: S, b: S) -> None: ...

    # snapshot: shadowed-type-variable
    def bad[T](self, a: T, b: T) -> None: ...
```

```snapshot
error[shadowed-type-variable]: Generic function `bad` uses type variable `T` already bound by an enclosing scope
 --> src/mdtest_snippet.py:5:9
  |
5 |     def bad[T](self, a: T, b: T) -> None: ...
  |         ^^^ `T` used in function definition here
  |
 ::: src/mdtest_snippet.py:1:7
  |
1 | class C[T]:
  |       - Type variable `T` is bound in this enclosing scope
```

### Generic class within generic function

```py
from typing import Iterable

def f[T](x: T, y: T) -> None:
    class Ok[S]: ...
    # snapshot: shadowed-type-variable
    class Bad1[T]: ...
    # snapshot: shadowed-type-variable
    class Bad2(Iterable[T]): ...
```

```snapshot
error[shadowed-type-variable]: Generic class `Bad1` uses type variable `T` already bound by an enclosing scope
 --> src/mdtest_snippet.py:6:11
  |
3 | def f[T](x: T, y: T) -> None:
  |     ------------------------ Type variable `T` is bound in this enclosing scope
4 |     class Ok[S]: ...
5 |     # snapshot: shadowed-type-variable
6 |     class Bad1[T]: ...
  |           ^^^^ `T` used in class definition here


error[shadowed-type-variable]: Generic class `Bad2` uses type variable `T` already bound by an enclosing scope
 --> src/mdtest_snippet.py:8:11
  |
3 | def f[T](x: T, y: T) -> None:
  |     ------------------------ Type variable `T` is bound in this enclosing scope
4 |     class Ok[S]: ...
5 |     # snapshot: shadowed-type-variable
6 |     class Bad1[T]: ...
7 |     # snapshot: shadowed-type-variable
8 |     class Bad2(Iterable[T]): ...
  |           ^^^^^^^^^^^^^^^^^ `T` used in class definition here
```

### Generic class within generic class

```py
from typing import Iterable

class C[T]:
    class Ok1[S]: ...
    # snapshot: shadowed-type-variable
    class Bad1[T]: ...
    # snapshot: shadowed-type-variable
    class Bad2(Iterable[T]): ...
```

```snapshot
error[shadowed-type-variable]: Generic class `Bad1` uses type variable `T` already bound by an enclosing scope
 --> src/mdtest_snippet.py:6:11
  |
3 | class C[T]:
  |       - Type variable `T` is bound in this enclosing scope
4 |     class Ok1[S]: ...
5 |     # snapshot: shadowed-type-variable
6 |     class Bad1[T]: ...
  |           ^^^^ `T` used in class definition here


error[shadowed-type-variable]: Generic class `Bad2` uses type variable `T` already bound by an enclosing scope
 --> src/mdtest_snippet.py:8:11
  |
3 | class C[T]:
  |       - Type variable `T` is bound in this enclosing scope
4 |     class Ok1[S]: ...
5 |     # snapshot: shadowed-type-variable
6 |     class Bad1[T]: ...
7 |     # snapshot: shadowed-type-variable
8 |     class Bad2(Iterable[T]): ...
  |           ^^^^^^^^^^^^^^^^^ `T` used in class definition here
```

### Generic class with base that has same-named typevar as enclosing scope

A nested generic class that inherits from a generic base should not be flagged when the base class
happens to have a type parameter with the same name as the enclosing scope's type parameter, as long
as the nested class only uses its own type parameters.

```py
class Base[T]:
    pass

class Outer[T]:
    class Inner[U](Base[U]):
        pass
```

But it is still an error to directly reference the enclosing scope's type variable in the base class
list:

```py
class Outer[T]:
    # error: [shadowed-type-variable]
    class Bad(list[T]): ...
```

## Class bases are evaluated within the type parameter scope

```py
class C[_T](
    # error: [unresolved-reference] "Name `C` used when not defined"
    C
): ...

# `D` in `list[D]` is resolved to be a type variable of class `D`.
class D[D](list[D]): ...

# error: [unresolved-reference] "Name `E` used when not defined"
if E:
    class E[_T](
        # error: [unresolved-reference] "Name `E` used when not defined"
        E
    ): ...

# error: [unresolved-reference] "Name `F` used when not defined"
F

# error: [unresolved-reference] "Name `F` used when not defined"
class F[_T](F): ...

def foo():
    class G[_T](
        # error: [unresolved-reference] "Name `G` used when not defined"
        G
    ): ...
    # error: [unresolved-reference] "Name `H` used when not defined"
    if H:
        class H[_T](
            # error: [unresolved-reference] "Name `H` used when not defined"
            H
        ): ...
```

## Legacy class typevars do not cover inner class scopes

Legacy typevars bound by a generic class are not available in nested class scopes. A method of the
nested class can introduce its own independent binding for the same typevar.

```py
from typing import Generic, TypeVar

T = TypeVar("T")
S = TypeVar("S")

class C(Generic[T]):
    ok1: list[T] = []

    class Bad:
        # error: [unbound-type-variable]
        bad: list[T] = []

        def method(self, value: T) -> T:
            return value

    class Inner(Generic[S]): ...
    ok2: Inner[T]

reveal_type(C.Bad.method)  # revealed: def method[T](self, value: T) -> T
```

## PEP 695 class type parameters remain bound in inner scopes

PEP 695 type parameters belong to the class that declares them and remain visible in nested classes.
References in a nested class body or method retain that binding.

```py
class Outer[T]:
    class Inner:
        values: list[T] = []

        def method(self, value: T) -> T:
            reveal_type(value)  # revealed: T@Outer
            return value

reveal_type(Outer.Inner.method)  # revealed: def method(self, value: T@Outer) -> T@Outer
```

## PEP 695 type parameters in generic nested classes

A generic nested class can use both its own type parameters and those of the outer class. Nested
functions inside its methods also retain the outer class's binding.

```py
class Outer[T]:
    class Inner[U]:
        def method(self, value: T, other: U) -> tuple[T, U]:
            reveal_type(value)  # revealed: T@Outer
            reveal_type(other)  # revealed: U@Inner

            def nested(value: T) -> T:
                return value

            reveal_type(nested)  # revealed: def nested(value: T@Outer) -> T@Outer
            return nested(value), other
```

## PEP 695 `TypeVarTuple` bindings in nested classes

The same rule applies to a `TypeVarTuple` declared by the outer class.

```py
class Outer[*Ts]:
    class Inner:
        def method(self, value: tuple[*Ts]) -> tuple[*Ts]:
            return value

# revealed: def method(self, value: tuple[*Ts@Outer]) -> tuple[*Ts@Outer]
reveal_type(Outer.Inner.method)
```

## PEP 695 type parameters across intervening methods

An intervening method does not hide the outer class's type parameter from a nested class.

```py
class Outer[T]:
    def method(self, value: T) -> None:
        class Inner:
            def nested(self, value: T) -> T:
                return value

        reveal_type(Inner.nested)  # revealed: def nested(self, value: T@Outer) -> T@Outer
```

## Type parameter defaults cannot reference outer-scope type parameters

```toml
[environment]
python-version = "3.13"
```

Per the [typing spec][scoping rules], the default of a type parameter must not reference type
parameters from an outer scope. Out-of-scope defaults on class type parameters are validated as part
of `invalid-generic-class`; the tests here cover the remaining cases for PEP 695 function and type
alias scopes, as well as legacy `TypeVar`s used in function/method signatures.

### Nested functions

```py
def outer[T]():
    # snapshot: invalid-type-variable-default
    def inner[U = T](): ...
    def ok[U = int](): ...  # OK
```

```snapshot
error[invalid-type-variable-default]: Invalid default for type parameter `U`
 --> src/mdtest_snippet.py:3:19
  |
1 | def outer[T]():
  |           - `T` defined here
2 |     # snapshot: invalid-type-variable-default
3 |     def inner[U = T](): ...
  |                   ^ `T` is a type parameter bound in an outer scope
info: See https://typing.python.org/en/latest/spec/generics.html#scoping-rules
```

### Function nested in class

```py
class C[T]:
    # snapshot: invalid-type-variable-default
    def f[U = T](self): ...
    def g[U = int](self): ...  # OK
```

```snapshot
error[invalid-type-variable-default]: Invalid default for type parameter `U`
 --> src/mdtest_snippet.py:3:15
  |
1 | class C[T]:
  |         - `T` defined here
2 |     # snapshot: invalid-type-variable-default
3 |     def f[U = T](self): ...
  |               ^ `T` is a type parameter bound in an outer scope
info: See https://typing.python.org/en/latest/spec/generics.html#scoping-rules
```

### Type alias nested in class

```py
class C[T]:
    # snapshot: invalid-type-variable-default
    type Alias[U = T] = list[U]

    type Ok[U = int] = list[U]  # OK
```

```snapshot
error[invalid-type-variable-default]: Invalid default for type parameter `U`
 --> src/mdtest_snippet.py:3:20
  |
1 | class C[T]:
  |         - `T` defined here
2 |     # snapshot: invalid-type-variable-default
3 |     type Alias[U = T] = list[U]
  |                    ^ `T` is a type parameter bound in an outer scope
info: See https://typing.python.org/en/latest/spec/generics.html#scoping-rules
```

### Unbound type variable tuple in a default

A type variable tuple declared at module scope cannot supply the default for a PEP 695 type
parameter. A function can use a pack declared earlier in its own parameter list.

```py
from typing import TypeVarTuple, Unpack

Ts = TypeVarTuple("Ts")

# error: [unbound-type-variable]
type Alias[*Us = Unpack[Ts]] = tuple[*Us]

# error: [unbound-type-variable]
def invalid[*Us = *Ts](*args: *Us) -> tuple[*Us]:
    return args

# error: [unbound-type-variable]
type Nested[*Us = Unpack[tuple[int, Unpack[Ts]]]] = tuple[*Us]

type Valid[T, *Us = Unpack[tuple[T]]] = tuple[*Us]  # ok

def valid[*Ts, *Us = Unpack[Ts]](x: tuple[*Ts], y: tuple[*Us]) -> tuple[*Us]:  # ok
    return y
```

### Legacy TypeVar in method with outer-scope class TypeVar

```py
from typing import TypeVar, Generic

T1 = TypeVar("T1")
T2 = TypeVar("T2", default=T1)

class Foo(Generic[T1]):
    # snapshot: invalid-type-variable-default
    def method(self, x: T2) -> T2:
        return x
```

```snapshot
error[invalid-type-variable-default]: Invalid use of type variable `T2`
 --> src/mdtest_snippet.py:8:25
  |
4 | T2 = TypeVar("T2", default=T1)
  | ------------------------------ `T2` defined here
5 |
6 | class Foo(Generic[T1]):
7 |     # snapshot: invalid-type-variable-default
8 |     def method(self, x: T2) -> T2:
  |                         ^^ Default of `T2` references out-of-scope type variable `T1`
info: See https://typing.python.org/en/latest/spec/generics.html#scoping-rules
```

### Legacy TypeVar in nested function

```py
from typing import TypeVar, Generic

T = TypeVar("T")
U = TypeVar("U", default=T)

def outer(x: T) -> T:
    # snapshot: invalid-type-variable-default
    def inner(y: U) -> U:
        return y
    return x
```

```snapshot
error[invalid-type-variable-default]: Invalid use of type variable `U`
 --> src/mdtest_snippet.py:8:18
  |
4 | U = TypeVar("U", default=T)
  | --------------------------- `U` defined here
5 |
6 | def outer(x: T) -> T:
7 |     # snapshot: invalid-type-variable-default
8 |     def inner(y: U) -> U:
  |                  ^ Default of `U` references out-of-scope type variable `T`
info: See https://typing.python.org/en/latest/spec/generics.html#scoping-rules
```

### Legacy TypeVar with default referring to later Typevar

```py
from typing import TypeVar, Generic

T = TypeVar("T", default=int)
U = TypeVar("U", default=T)

# snapshot: invalid-type-variable-default
def bad(y: U, z: T) -> tuple[U, T]:
    return y, z

# OK, because the typevar with the default comes after the one without
def fine(y: T, z: U) -> tuple[U, T]:
    return z, y
```

```snapshot
error[invalid-type-variable-default]: Invalid use of type variable `U`
 --> src/mdtest_snippet.py:7:12
  |
4 | U = TypeVar("U", default=T)
  | --------------------------- `U` defined here
5 |
6 | # snapshot: invalid-type-variable-default
7 | def bad(y: U, z: T) -> tuple[U, T]:
  |            ^ Default of `U` references later type parameter `T`
info: See https://typing.python.org/en/latest/spec/generics.html#scoping-rules
```

### Legacy TypeVar ordering: default before non-default in function

```py
from typing import TypeVar

T1 = TypeVar("T1", default=int)
T2 = TypeVar("T2")
T3 = TypeVar("T3")
DefaultStrT = TypeVar("DefaultStrT", default=str)

# snapshot: invalid-type-variable-default
def f(x: T1, y: T2) -> tuple[T1, T2]:
    return x, y

# snapshot: invalid-type-variable-default
def g(x: T2, y: T1, z: T3) -> tuple[T2, T1, T3]:
    return x, y, z

# snapshot: invalid-type-variable-default
def h(x: T1, y: T2, z: DefaultStrT, w: T3) -> tuple[T1, T2, DefaultStrT, T3]:
    return x, y, z, w

def ok(x: T2, y: T1) -> tuple[T2, T1]:
    return x, y

def ok2(x: T1, y: DefaultStrT) -> tuple[T1, DefaultStrT]:
    return x, y
```

```snapshot
error[invalid-type-variable-default]: Type parameters without defaults cannot follow type parameters with defaults
 --> src/mdtest_snippet.py:9:17
  |
9 | def f(x: T1, y: T2) -> tuple[T1, T2]:
  |          --     ^^ Type variable `T2` does not have a default
  |          |
  |          Earlier TypeVar `T1` has a default
  |
 ::: src/mdtest_snippet.py:3:1
  |
3 | T1 = TypeVar("T1", default=int)
  | ------------------------------- `T1` defined here
4 | T2 = TypeVar("T2")
  | ------------------ `T2` defined here


error[invalid-type-variable-default]: Type parameters without defaults cannot follow type parameters with defaults
  --> src/mdtest_snippet.py:13:24
   |
13 | def g(x: T2, y: T1, z: T3) -> tuple[T2, T1, T3]:
   |                 --     ^^ Type variable `T3` does not have a default
   |                 |
   |                 Earlier TypeVar `T1` has a default
   |
  ::: src/mdtest_snippet.py:3:1
   |
 3 | T1 = TypeVar("T1", default=int)
   | ------------------------------- `T1` defined here
 4 | T2 = TypeVar("T2")
 5 | T3 = TypeVar("T3")
   | ------------------ `T3` defined here


error[invalid-type-variable-default]: Type parameters without defaults cannot follow type parameters with defaults
  --> src/mdtest_snippet.py:17:17
   |
17 | def h(x: T1, y: T2, z: DefaultStrT, w: T3) -> tuple[T1, T2, DefaultStrT, T3]:
   |          --     ^^ Type variables `T2` and `T3` do not have defaults
   |          |
   |          Earlier TypeVar `T1` has a default
   |
  ::: src/mdtest_snippet.py:3:1
   |
 3 | T1 = TypeVar("T1", default=int)
   | ------------------------------- `T1` defined here
 4 | T2 = TypeVar("T2")
   | ------------------ `T2` defined here
```

## Mixed-scope type parameters

Methods can have type parameters that are scoped to the method itself, while also referring to type
parameters from the enclosing class.

```py
from typing import Generic, TypeVar

from ty_extensions._internal import into_regular_callable

T = TypeVar("T")
S = TypeVar("S")

class Foo(Generic[T]):
    def bar(self, x: T, y: S) -> tuple[T, S]:
        raise NotImplementedError

def f(x: type[Foo[T]]) -> T:
    # revealed: [S](self, x: T@f, y: S) -> tuple[T@f, S]
    reveal_type(into_regular_callable(x.bar))
    raise NotImplementedError
```

[scoping rules]: https://typing.python.org/en/latest/spec/generics.html#scoping-rules
[scoping rules for type variables]: https://typing.python.org/en/latest/spec/generics.html#scoping-rules-for-type-variables
