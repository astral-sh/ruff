# NewType

## Basic usage

`NewType` can be used to create distinct types that are based on existing types:

```py
from typing_extensions import NewType

UserId = NewType("UserId", int)

def _(user_id: UserId):
    reveal_type(user_id)  # revealed: UserId
```

A `NewType` constructor preserves its argument's runtime identity but gives the result its own
static tag. Applying an unrelated `NewType` constructor replaces the previous tag.

```py
MediaId = NewType("MediaId", int)

reveal_type(MediaId(UserId(1)))  # revealed: MediaId
```

## Subtyping

The basic purpose of `NewType` is that it acts like a subtype of its base, but not the exact same
type (i.e. not an alias).

```py
from typing_extensions import NewType
from ty_extensions import static_assert, Not, Intersection, AlwaysFalsy
from ty_extensions._internal import is_subtype_of, is_equivalent_to, is_assignable_to

Foo = NewType("Foo", int)
Bar = NewType("Bar", Foo)

static_assert(is_subtype_of(Foo, int))
static_assert(is_subtype_of(Foo, int | None))
static_assert(not is_equivalent_to(Foo, int))

static_assert(is_subtype_of(Bar, Foo))
static_assert(is_subtype_of(Bar, int))
static_assert(not is_equivalent_to(Bar, Foo))

Foo(42)
Foo(Foo(42))  # allowed: `Foo` is a subtype of `int`.
Foo(Bar(Foo(42)))  # allowed: `Bar` is a subtype of `int`.
Foo(True)  # allowed: `bool` is a subtype of `int`.
Foo("forty-two")  # error: [invalid-argument-type] "Argument is incorrect: Expected `int`, found `Literal["forty-two"]`"

def f(_: int): ...
def g(_: Foo): ...
def h(_: Bar): ...

f(42)
f(Foo(42))
f(Bar(Foo(42)))

g(42)  # error: [invalid-argument-type] "Argument to function `g` is incorrect: Expected `Foo`, found `Literal[42]`"
g(Foo(42))
g(Bar(Foo(42)))

h(42)  # error: [invalid-argument-type] "Argument to function `h` is incorrect: Expected `Bar`, found `Literal[42]`"
h(Foo(42))  # error: [invalid-argument-type] "Argument to function `h` is incorrect: Expected `Bar`, found `Foo`"
h(Bar(Foo(42)))

FloatNewType = NewType("FloatNewType", float)

static_assert(is_subtype_of(FloatNewType, float))
static_assert(is_subtype_of(FloatNewType, FloatNewType | None))
static_assert(is_subtype_of(Intersection[FloatNewType, AlwaysFalsy], float))
static_assert(is_subtype_of(Intersection[FloatNewType, AlwaysFalsy], FloatNewType))
static_assert(is_subtype_of(Intersection[FloatNewType, AlwaysFalsy], FloatNewType | None))
static_assert(is_subtype_of(Intersection[FloatNewType, Not[AlwaysFalsy]], float))
static_assert(is_subtype_of(Intersection[FloatNewType, Not[AlwaysFalsy]], FloatNewType))
static_assert(is_subtype_of(Intersection[FloatNewType, Not[AlwaysFalsy]], FloatNewType | None))

ComplexNewType = NewType("ComplexNewType", complex)

static_assert(is_subtype_of(ComplexNewType, complex))
static_assert(is_subtype_of(Intersection[ComplexNewType, AlwaysFalsy], complex))
static_assert(is_subtype_of(Intersection[ComplexNewType, AlwaysFalsy], ComplexNewType))
static_assert(is_subtype_of(Intersection[ComplexNewType, AlwaysFalsy], ComplexNewType | None))
static_assert(is_subtype_of(Intersection[ComplexNewType, Not[AlwaysFalsy]], complex))
static_assert(is_subtype_of(Intersection[ComplexNewType, Not[AlwaysFalsy]], ComplexNewType))
static_assert(is_subtype_of(Intersection[ComplexNewType, Not[AlwaysFalsy]], ComplexNewType | None))
static_assert(not is_assignable_to(ComplexNewType, float))
static_assert(not is_assignable_to(Intersection[ComplexNewType, AlwaysFalsy], float))
static_assert(not is_assignable_to(Intersection[ComplexNewType, Not[AlwaysFalsy]], float))
```

## Member and method lookup work

```py
from typing_extensions import NewType

class Foo:
    foo_member: str = "hello"
    def foo_method(self) -> int:
        return 42

Bar = NewType("Bar", Foo)
Baz = NewType("Baz", Bar)
baz = Baz(Bar(Foo()))
reveal_type(baz.foo_member)  # revealed: str
reveal_type(baz.foo_method())  # revealed: int
```

We also infer member access on the `NewType` pseudo-type itself correctly:

```py
reveal_type(Bar.__supertype__)  # revealed: type | NewType
reveal_type(Baz.__supertype__)  # revealed: type | NewType
```

## `NewType` wrapper functions are `Callable`

```py
from collections.abc import Callable
from typing_extensions import NewType
from ty_extensions._internal import RegularCallableTypeOf

Foo = NewType("Foo", int)

def _(obj: RegularCallableTypeOf[Foo]):
    reveal_type(obj)  # revealed: (int, /) -> Foo

def f(_: Callable[[int], Foo]): ...

f(Foo)
map(Foo, [1, 2, 3])

def g(_: Callable[[str], Foo]): ...

g(Foo)  # error: [invalid-argument-type]
```

## `NewType` pseudo-classes participate in PEP 604 unions

```py
from typing import NewType

Foo = NewType("Foo", int)

reveal_type(Foo | str)  # revealed: <types.UnionType special-form 'Foo | str'>
reveal_type(str | Foo)  # revealed: <types.UnionType special-form 'str | Foo'>
```

## `NewType` instances are `Callable` if the base type is

```py
from typing import NewType, Callable, Any
from ty_extensions._internal import RegularCallableTypeOf

N = NewType("N", int)
i = N(42)

y: Callable[..., Any] = i  # error: [invalid-assignment] "Object of type `N` is not assignable to `(...) -> Any`"

# error: [invalid-type-form] "Expected the first argument to `ty_extensions._internal.RegularCallableTypeOf` to be a callable object, but got an object of type `N`"
def f(x: RegularCallableTypeOf[i]):
    reveal_type(x)  # revealed: Unknown

class SomethingCallable:
    def __call__(self, a: str) -> bytes:
        raise NotImplementedError

N2 = NewType("N2", SomethingCallable)
j = N2(SomethingCallable())

z: Callable[[str], bytes] = j  # fine

def g(x: RegularCallableTypeOf[j]):
    reveal_type(x)  # revealed: (a: str) -> bytes
```

When `__call__` returns `Self`, the `NewType` satisfies a callback protocol that also returns
`Self`. It is also assignable to a `Callable` that returns the `NewType`.

```py
from typing import Protocol
from typing_extensions import Self

class SelfCallback(Protocol):
    def __call__(self) -> Self: ...

class Cloner:
    def __call__(self) -> Self:
        return self

NewCloner = NewType("NewCloner", Cloner)

def _(clone: NewCloner):
    reveal_type(clone())  # revealed: NewCloner
    callback: SelfCallback = clone  # ok
    func: Callable[[], NewCloner] = clone  # ok
```

If the base class explicitly inherits from `Any`, its instances remain assignable to any `Callable`,
even when the declared `__call__` signature differs.

```py
class Dynamic(Any):
    def __call__(self) -> int:
        return 1

NewDynamic = NewType("NewDynamic", Dynamic)

def _(callback: NewDynamic):
    func: Callable[[], str] = callback  # ok
```

## Names passed through a variable

When the name argument has type `str`, `mismatched-newtype-name` reports that ty cannot verify that
it matches the assignment target. The assigned variable still defines a new type, and diagnostics
display it using the assigned name.

```py
from typing_extensions import NewType

def _(name: str) -> None:
    UserId = NewType(name, int)  # error: [mismatched-newtype-name]
    reveal_type(UserId(1))  # revealed: UserId

    def as_user_id(value: int) -> UserId:
        # snapshot: invalid-explicit-return
        return value
```

```snapshot
error[invalid-explicit-return]: Return type does not match returned value
 --> src/mdtest_snippet.py:9:16
  |
7 |     def as_user_id(value: int) -> UserId:
  |                                   ------ Expected `UserId` because of return type
8 |         # snapshot: invalid-explicit-return
9 |         return value
  |                ^^^^^ expected `UserId`, found `int`
```

If ty infers a string literal type for the name argument, it can compare the value with the assigned
variable:

```py
name = "Foo"
Foo = NewType(name, int)
reveal_type(Foo)  # revealed: <NewType pseudo-class 'Foo'>
```

## The assigned name should match the constructor name

```py
from typing_extensions import NewType
from ty_extensions._internal import is_subtype_of

# snapshot: mismatched-newtype-name
UserId = NewType("Id", int)
reveal_type(UserId)  # revealed: <NewType pseudo-class 'Id'>
reveal_type(is_subtype_of(UserId, int))  # revealed: ConstraintSet[Literal[True]]
```

```snapshot
warning[mismatched-newtype-name]: The name passed to `NewType` must match the variable it is assigned to
 --> src/mdtest_snippet.py:5:18
  |
5 | UserId = NewType("Id", int)
  |                  ^^^^ Expected "UserId", got "Id"
help: Use `"UserId"` as the name
  |
4 | # snapshot: mismatched-newtype-name
  - UserId = NewType("Id", int)
5 + UserId = NewType("UserId", int)
6 | reveal_type(UserId)  # revealed: <NewType pseudo-class 'Id'>
  |
```

```py
Id = int
# snapshot: mismatched-newtype-name
UsesExistingId = NewType("Id", "Id")
UsesExistingId(1)
```

```snapshot
warning[mismatched-newtype-name]: The name passed to `NewType` must match the variable it is assigned to
  --> src/mdtest_snippet.py:10:26
   |
10 | UsesExistingId = NewType("Id", "Id")
   |                          ^^^^ Expected "UsesExistingId", got "Id"
help: Use `"UsesExistingId"` as the name
   |
9  | # snapshot: mismatched-newtype-name
   - UsesExistingId = NewType("Id", "Id")
10 + UsesExistingId = NewType("UsesExistingId", "Id")
11 | UsesExistingId(1)
   |
```

## The base must be a class type or another newtype

Other typing constructs like `Union` are not _generally_ allowed. (However, see the next section for
a couple special cases.)

```py
from typing_extensions import NewType

# error: [invalid-newtype] "invalid base for `typing.NewType`"
Foo = NewType("Foo", int | str)
```

We don't emit the "invalid base" diagnostic for `Unknown`, because that typically results from other
errors that already have a diagnostic, and there's no need to pile on. For example, this mistake
gives you an "Int literals are not allowed" error, and we'd rather not see an "invalid base" error
on top of that:

```py
# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
Foo = NewType("Foo", 42)
```

## `NewType`s in arithmetic and comparison expressions might or might not act as their base

These expressions are valid because `Foo` acts as its base type, `int`:

```py
from typing import NewType

Foo = NewType("Foo", int)

reveal_type(Foo(42) + 1)  # revealed: int
reveal_type(1 + Foo(42))  # revealed: int
reveal_type(Foo(42) + Foo(42))  # revealed: int
reveal_type(Foo(42) == 42)  # revealed: bool
reveal_type(42 == Foo(42))  # revealed: bool
reveal_type(Foo(42) == Foo(42))  # revealed: bool
```

However, we can't always substitute `int` for `Foo` to evaluate expressions like these. In the
following cases, only `Foo` itself is valid:

```py
class Bar:
    def __add__(self, other: Foo) -> Foo:
        return other

    def __radd__(self, other: Foo) -> Foo:
        return other

    def __lt__(self, other: Foo) -> bool:
        return True

    def __gt__(self, other: Foo) -> bool:
        return True

    def __contains__(self, key: Foo) -> bool:
        return True

reveal_type(Foo(42) + Bar())  # revealed: Foo
reveal_type(Bar() + Foo(42))  # revealed: Foo
reveal_type(Foo(42) < Bar())  # revealed: bool
reveal_type(Bar() < Foo(42))  # revealed: bool
reveal_type(Foo(42) in Bar())  # revealed: bool

42 + Bar()  # error: [unsupported-operator]
Bar() + 42  # error: [unsupported-operator]
42 < Bar()  # error: [unsupported-operator]
Bar() < 42  # error: [unsupported-operator]
42 in Bar()  # error: [unsupported-operator]
```

## `float` and `complex` special cases

`float` and `complex` are subject to a special case in the typing spec, which we currently interpret
to mean that `float` in type position is `int | float`, and `complex` in type position is
`int | float | complex`. This is awkward for `NewType`, because as we just tested above, unions
aren't generally valid `NewType` bases. However, `float` and `complex` _are_ valid `NewType` bases,
and we accept the unions they expand into.

```py
from typing import NewType
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

Foo = NewType("Foo", float)
Foo(3.14)
Foo(42)
Foo("hello")  # error: [invalid-argument-type] "Argument is incorrect: Expected `float`, found `Literal["hello"]`"

reveal_type(Foo(3.14).__class__)  # revealed: type[float]
reveal_type(Foo(42).__class__)  # revealed: type[float]
static_assert(is_assignable_to(Foo, float))
static_assert(is_assignable_to(Foo, int | float))
static_assert(is_assignable_to(Foo, int | float | None))
# The assignments above require treating `Foo` as its underlying union type. Each of its members is
# assignable to the union on the right, so `Foo` is assignable to the union, even though `Foo` as a
# whole isn't assignable to any one member. However, as in the previous section, we need to be sure
# that this treatment doesn't break cases like the assignment below, where `Foo` *is* assignable to
# the union on the right, even though its members *aren't*.
static_assert(is_assignable_to(Foo, Foo | None))

Bar = NewType("Bar", complex)
Bar(1 + 2j)
Bar(3.14)
Bar(42)
Bar("goodbye")  # error: [invalid-argument-type]

reveal_type(Bar(1 + 2j).__class__)  # revealed: type[complex]
reveal_type(Bar(3.14).__class__)  # revealed: type[complex]
reveal_type(Bar(42).__class__)  # revealed: type[complex]
static_assert(is_assignable_to(Bar, complex))
static_assert(is_assignable_to(Bar, int | float | complex))
static_assert(is_assignable_to(Bar, int | float | complex | None))
# See the `Foo | None` case above.
static_assert(is_assignable_to(Bar, Bar | None))
```

`NewType`s can be arbitrarily deeply nested. Check the same properties on a doubly nested example:

```py
FooFoo = NewType("FooFoo", Foo)
reveal_type(FooFoo(Foo(3.14)).__class__)  # revealed: type[float]
reveal_type(FooFoo(Foo(42)).__class__)  # revealed: type[float]
static_assert(is_assignable_to(FooFoo, float))
static_assert(is_assignable_to(FooFoo, Foo))
static_assert(is_assignable_to(FooFoo, int | float))
static_assert(is_assignable_to(FooFoo, int | float | None))
static_assert(is_assignable_to(FooFoo, FooFoo | None))
static_assert(is_assignable_to(FooFoo, Foo | None))
```

We don't currently try to distinguish between an implicit union (e.g. `float`) and the equivalent
explicit union (e.g. `int | float`), so these two explicit unions are also allowed. But again, most
unions are not allowed:

```py
Baz = NewType("Baz", int | float)
Baz = NewType("Baz", int | float | complex)
Baz = NewType("Baz", int | str)  # error: [invalid-newtype] "invalid base for `typing.NewType`"
```

Similarly, a `NewType` of `float` or `complex` is valid as a `Callable` of the corresponding union
type:

```py
from collections.abc import Callable

def f(_: Callable[[int | float], Foo]): ...

f(Foo)

def g(_: Callable[[int | float | complex], Bar]): ...

g(Bar)
```

The arithmetic and comparison test cases in the previous section used a `NewType` of `int`, but
`NewType`s of `float` and `complex` are more complicated, because their base type is a union, and
that union needs special handling in binary expressions. In these examples, we we need to lower
`Foo` to `int | float` and then check each member of that union _individually_, as we would with an
explicit `Union` on the left side:

```py
reveal_type(Foo(3.14) < Foo(42))  # revealed: bool
reveal_type(Foo(3.14) == Foo(42))  # revealed: bool
reveal_type(Foo(3.14) + Foo(42))  # revealed: float
reveal_type(Foo(3.14) / Foo(42))  # revealed: float
reveal_type(FooFoo(Foo(3.14)) < FooFoo(Foo(42)))  # revealed: bool
reveal_type(FooFoo(Foo(3.14)) == FooFoo(Foo(42)))  # revealed: bool
reveal_type(FooFoo(Foo(3.14)) + FooFoo(Foo(42)))  # revealed: float
reveal_type(FooFoo(Foo(3.14)) / FooFoo(Foo(42)))  # revealed: float
```

But again as above, we can't _always_ lower `Foo` to `int | float`, because there are also binary
expressions where only `Foo` itself is valid:

```py
class Bing:
    def __add__(self, other: Foo) -> Foo:
        return other

    def __radd__(self, other: Foo) -> Foo:
        return other

    def __lt__(self, other: Foo) -> bool:
        return True

    def __gt__(self, other: Foo) -> bool:
        return True

    def __contains__(self, key: Foo) -> bool:
        return True

reveal_type(Foo(3.14) + Bing())  # revealed: Foo
reveal_type(Bing() + Foo(42))  # revealed: Foo
reveal_type(Foo(3.14) < Bing())  # revealed: bool
reveal_type(Bing() < Foo(42))  # revealed: bool
reveal_type(Foo(3.14) in Bing())  # revealed: bool

3.14 + Bing()  # error: [unsupported-operator]
Bing() + 3.14  # error: [unsupported-operator]
3.14 < Bing()  # error: [unsupported-operator]
Bing() < 3.14  # error: [unsupported-operator]
3.14 in Bing()  # error: [unsupported-operator]
```

`Unknown` should still propagate through these operations.

```py
from typing import NewType
from doesnotexist import unknown  # error: [import-not-found]

MyFloat = NewType("MyFloat", float)

reveal_type(unknown)  # revealed: Unknown
reveal_type(1.0 * unknown)  # revealed: Unknown
reveal_type(MyFloat(1.0) * unknown)  # revealed: Unknown
reveal_type(unknown * MyFloat(1.0))  # revealed: Unknown
```

Unary operations take a different codepath and need their own test cases:

```py
reveal_type(-Foo(3.14))  # revealed: float
reveal_type(+Foo(3.14))  # revealed: float
~Foo(3.14)  # error: [unsupported-operator]
reveal_type(not Foo(3.14))  # revealed: bool
reveal_type(-Bar(1 + 2j))  # revealed: complex
reveal_type(+Bar(1 + 2j))  # revealed: complex
~Bar(1 + 2j)  # error: [unsupported-operator]
reveal_type(not Bar(1 + 2j))  # revealed: bool
reveal_type(-FooFoo(Foo(3.14)))  # revealed: float
reveal_type(+FooFoo(Foo(3.14)))  # revealed: float
~FooFoo(Foo(3.14))  # error: [unsupported-operator]
reveal_type(not FooFoo(Foo(3.14)))  # revealed: bool

class Unary:
    # __pos__ is deliberately left out, giving an error below.
    def __neg__(self) -> str:
        return "negated"

    def __invert__(self) -> list[int]:
        return [1, 2, 3]

UnaryNT = NewType("UnaryNT", Unary)

reveal_type(-UnaryNT(Unary()))  # revealed: str
+UnaryNT(Unary())  # error: [unsupported-operator]
reveal_type(~UnaryNT(Unary()))  # revealed: list[int]
reveal_type(not UnaryNT(Unary()))  # revealed: bool
```

Make sure we handle the case where a `NewType` of `float` or `complex` participates in a larger
union:

```py
def _(x: Foo | float, y: Bar | complex):
    reveal_type(-x)  # revealed: float
    reveal_type(+x)  # revealed: float
    ~x  # error: [unsupported-operator]
    reveal_type(not x)  # revealed: bool

    reveal_type(-y)  # revealed: complex
    reveal_type(+y)  # revealed: complex
    ~y  # error: [unsupported-operator]
    reveal_type(not y)  # revealed: bool
```

Intersections with `NewType`s solve to `Never` if the intersection with the `NewType`'s concrete
base type would also solve to `Never`:

```py
TFloat = NewType("TFloat", float)

def f(x: TFloat) -> None:
    if not isinstance(x, float | int):
        reveal_type(x)  # revealed: Never
```

## A `NewType` definition must be a simple variable assignment

```py
from typing import NewType

N: NewType = NewType("N", int)  # error: [invalid-newtype] "A `NewType` definition must be a simple variable assignment"
```

## Newtypes can be cyclic in various ways

Cyclic newtypes are kind of silly, but it's possible for the user to express them, and it's
important that we don't go into infinite recursive loops and crash with a stack overflow. In fact,
this is _why_ base type evaluation is deferred; otherwise Salsa itself would crash.

```py
from typing_extensions import NewType, reveal_type, cast

# Define a directly cyclic newtype.
A = NewType("A", "A")
reveal_type(A)  # revealed: <NewType pseudo-class 'A'>

# Typechecking still works. We can't construct an `A` "honestly", but we can `cast` into one.
a: A
a = 42  # error: [invalid-assignment] "Object of type `Literal[42]` is not assignable to `A`"
a = A(42)  # error: [invalid-argument-type] "Argument is incorrect: Expected `A`, found `Literal[42]`"
a = cast(A, 42)
reveal_type(a)  # revealed: A

# A newtype cycle might involve more than one step.
B = NewType("B", "C")
C = NewType("C", "B")
reveal_type(B)  # revealed: <NewType pseudo-class 'B'>
reveal_type(C)  # revealed: <NewType pseudo-class 'C'>
b: B = cast(B, 42)
c: C = C(b)
reveal_type(b)  # revealed: B
reveal_type(c)  # revealed: C
# Cyclic types behave in surprising ways. These assignments are legal, even though B and C aren't
# the same type, because each of them is a subtype of the other.
b = c
c = b

# Another newtype could inherit from a cyclic one.
D = NewType("D", C)
reveal_type(D)  # revealed: <NewType pseudo-class 'D'>
d: D
d = D(42)  # error: [invalid-argument-type] "Argument is incorrect: Expected `C`, found `Literal[42]`"
d = D(c)
d = D(b)  # Allowed, the same surprise as above. B and C are subtypes of each other.
reveal_type(d)  # revealed: D
```

Normal classes can't inherit from newtypes, but generic classes can be parametrized with them, so we
also need to detect "ordinary" type cycles that happen to involve a newtype.

```py
E = NewType("E", list["E"])
reveal_type(E)  # revealed: <NewType pseudo-class 'E'>
e: E = E([])
reveal_type(e)  # revealed: E
reveal_type(E(E(E(E(E([]))))))  # revealed: E
reveal_type(E([E([E([]), E([E([])])]), E([])]))  # revealed: E
E(["foo"])  # error: [invalid-argument-type]
E(E(E(["foo"])))  # error: [invalid-argument-type]
```

## `NewType` wrapping preserves singleton-ness

```py
from typing_extensions import NewType
from ty_extensions import static_assert
from ty_extensions._internal import is_singleton
from types import EllipsisType

A = NewType("A", EllipsisType)
static_assert(is_singleton(A))
reveal_type(type(A(...)) is EllipsisType)  # revealed: Literal[True]
reveal_type(A(...) is ...)  # revealed: Literal[True]

B = NewType("B", int)
static_assert(not is_singleton(B))
```

## `NewType`s of tuples can be iterated/unpacked

```py
from typing import NewType

N = NewType("N", tuple[int, str])

a, b = N((1, "foo"))

reveal_type(a)  # revealed: int
reveal_type(b)  # revealed: str
```

## `isinstance` of a `NewType` instance and its base class is inferred as `Literal[True]`

```py
from typing import NewType

N = NewType("N", int)

def f(x: N):
    reveal_type(isinstance(x, int))  # revealed: Literal[True]
```

However, a `NewType` isn't a real class, so it isn't a valid second argument to `isinstance`:

```py
def f(x: N):
    # error: [invalid-argument-type] "Argument to function `isinstance` is incorrect"
    reveal_type(isinstance(x, N))  # revealed: bool
```

Because of that, we don't generate any narrowing constraints for it:

```py
def f(x: N | str):
    if isinstance(x, N):  # error: [invalid-argument-type]
        reveal_type(x)  # revealed: N | str
    else:
        reveal_type(x)  # revealed: N | str
```

## Trying to subclass a `NewType` produces an error matching CPython

```py
from typing import NewType

X = NewType("X", int)

# snapshot: invalid-base
class Foo(X): ...
```

```snapshot
error[invalid-base]: Cannot subclass an instance of NewType
 --> src/mdtest_snippet.py:6:11
  |
6 | class Foo(X): ...
  |           ^
info: Perhaps you were looking for: `Foo = NewType('Foo', X)`
info: Definition of class `Foo` will raise `TypeError` at runtime
```

## `NewType`-wrapped enums

A `NewType` constructor returns its argument unchanged at runtime, and an ordinary literal does not
restrict `NewType` tags. An enum member can therefore inhabit both its literal type and a `NewType`
based on the enum. Each arm retains both types, and matching every enum member is exhaustive.

```py
from enum import Enum
from typing import NewType

class Foo(Enum):
    X = 0
    Y = 1

N = NewType("N", Foo)

def f(x: N):
    reveal_type(x.value)  # revealed: Literal[0, 1]
    match x:
        case Foo.X:
            reveal_type(x)  # revealed: N & Literal[Foo.X]
        case Foo.Y:
            reveal_type(x)  # revealed: N & Literal[Foo.Y]
        case _:  # error: [unreachable-case]
            reveal_type(x)  # revealed: Never
```

If the enum annotates `_value_` with `Self`, both `value` and `_value_` bind it to the receiver.

```py
from typing_extensions import Self

class Link(Enum):
    _value_: Self | str
    START = "start"
    END = "end"

Node = NewType("Node", Link)

def _(node: Node):
    reveal_type(node.value)  # revealed: Node | str
    reveal_type(node._value_)  # revealed: Node | str
    if node is Link.END:
        reveal_type(node.value)  # revealed: (Node & Literal[Link.END]) | str
```

If an enum overrides `value` with a method, the method remains callable through a `NewType`.

```py
class Labeled(Enum):
    ITEM = 1

    def value(self) -> str:
        return "label"

Item = NewType("Item", Labeled)

reveal_type(Labeled.ITEM.value())  # revealed: str
reveal_type(Item(Labeled.ITEM).value())  # revealed: str
```

## The base of a `NewType` can't be a protocol class or a `TypedDict`

```py
from typing import NewType, Protocol, TypedDict

class Id(Protocol):
    code: int

# snapshot: invalid-newtype
UserId = NewType("UserId", Id)
```

```snapshot
error[invalid-newtype]: invalid base for `typing.NewType`
 --> src/mdtest_snippet.py:7:28
  |
7 | UserId = NewType("UserId", Id)
  |                            ^^ type `Id`
info: The base of a `NewType` is not allowed to be a protocol class.
```

```py
class Foo(TypedDict):
    a: int

# snapshot: invalid-newtype
Bar = NewType("Bar", Foo)
```

```snapshot
error[invalid-newtype]: invalid base for `typing.NewType`
  --> src/mdtest_snippet.py:12:22
   |
12 | Bar = NewType("Bar", Foo)
   |                      ^^^ type `Foo`
info: The base of a `NewType` is not allowed to be a `TypedDict`.
```

## A `NewType` cannot be generic

```py
from typing import Any, NewType, TypeVar, Generic

# All of these are allowed.
A = NewType("A", list)  # error: [missing-type-argument]
B = NewType("B", list[int])
B = NewType("B", list[Any])

# But a free typevar is not allowed.
T = TypeVar("T")
C = NewType("C", list[T])  # error: [invalid-newtype]

D = dict[str, T]
E = NewType("E", D[T])  # error: [invalid-newtype]

class Foo(Generic[T]):
    N = NewType("N", list[T])  # error: [invalid-newtype]

# this is fine: omitting the type argument means that this is equivalent
# to `F = NewType("F", dict[str, Any])
F = NewType("F", D)
```

## Forward references in stub files

Stubs natively support forward references, so patterns that would raise `NameError` at runtime are
allowed in stub files:

`stub.pyi`:

```pyi
from typing import NewType

N = NewType("N", A)

class A: ...
```

`main.py`:

```py
from stub import N, A

n = N(A())  # fine

def f(x: A): ...

f(n)  # fine

class Invalid: ...

bad = N(Invalid())  # error: [invalid-argument-type]
```

## `typing.Self` respects `NewType` subtypes

```py
from typing_extensions import NewType, Self

class C:
    def copy(self) -> Self:
        return self

NT = NewType("NT", C)

x = NT(C())
reveal_type(x.copy())  # revealed: NT
```

## Assignability to protocols

A `NewType` satisfies the protocols that its base type satisfies:

```py
from typing import NewType, SupportsFloat, SupportsIndex

UserId = NewType("UserId", int)

def _(user_id: UserId):
    index: SupportsIndex = user_id  # ok
```

A `NewType` of `float` has the base type `int | float`, so it only satisfies a protocol that both
`int` and `float` satisfy. `float` has no `__index__` method:

```py
Ratio = NewType("Ratio", float)

def _(ratio: Ratio):
    as_float: SupportsFloat = ratio  # ok
    as_index: SupportsIndex = ratio  # error: [invalid-assignment]
```

When a method of the base type returns `Self`, the method seen through the protocol returns the
`NewType`, not the base type:

```py
from typing import Protocol, TypeVar
from typing_extensions import Self

T_co = TypeVar("T_co", covariant=True)

class SupportsCopy(Protocol[T_co]):
    def copy(self) -> T_co: ...

class Document:
    def copy(self) -> Self:
        return self

Draft = NewType("Draft", Document)

def copy(value: SupportsCopy[T_co]) -> T_co:
    return value.copy()

def _(draft: Draft):
    reveal_type(copy(draft))  # revealed: Draft
    copyable: SupportsCopy[Draft] = draft  # ok
```

A method that names the base type in its return annotation still returns the base type:

```py
class SupportsNeg(Protocol[T_co]):
    def __neg__(self) -> T_co: ...

def negate(value: SupportsNeg[T_co]) -> T_co:
    return -value

def _(user_id: UserId):
    reveal_type(negate(user_id))  # revealed: int
```

The same applies to context managers from the standard library, whose `__enter__` method usually
returns `Self`:

```py
from contextlib import AbstractContextManager, ExitStack

class Connection:
    def __enter__(self) -> Self:
        return self

    def __exit__(self, *args: object) -> None: ...

Primary = NewType("Primary", Connection)

def _(primary: Primary):
    with ExitStack() as stack:
        reveal_type(stack.enter_context(primary))  # revealed: Primary

    manager: AbstractContextManager[Primary] = primary  # ok
```

## TypeVar solving for `NewType`s in combination with generic `Protocol`s

In an early version of <https://github.com/astral-sh/ruff/pull/24109>, we revealed `F[Baz]` on the
final line here, rather than `F[N]`:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import NewType, Protocol, overload

class Foo: ...
class Bar: ...
class Baz: ...

N = NewType("N", Baz)

class I[T](Protocol):
    def f(self) -> T: ...

class F[T]:
    @overload
    def __new__(cls, xs: I[T | Foo]): ...
    @overload
    def __new__(cls, xs: I[T]): ...
    def __new__(cls, xs):
        raise NotImplementedError

def taxa(xs: I[N]):
    reveal_type(F(xs))  # revealed: F[N]
```
