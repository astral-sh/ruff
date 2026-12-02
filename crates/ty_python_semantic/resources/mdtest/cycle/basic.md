# Cycles

## Recursive lambda in a loop condition

A lambda is always truthy. Determining whether the final assignment is reachable must not require
inferring the lambda's return type, which depends on that same assignment.

```py
(f := lambda: f)
while lambda: f:  # error: [redundant-condition] "always truthy"
    pass
f = 0
```

## Recursive lambda in a conditional

The same cycle can arise when a conditional filters the bindings visible to a recursive lambda.

```py
f = lambda: f
if not (lambda: f):  # error: [redundant-condition] "always truthy"
    f = 0
```

## Function signature

Deferred annotations can result in cycles in resolving a function signature:

```py
from __future__ import annotations

# error: [invalid-type-form]
def f(x: f):
    pass

reveal_type(f)  # revealed: def f(x: Unknown) -> Unknown
```

## A `TypeVar` name depends on its own `__name__`

The name passed to `TypeVar` comes from `T.__name__` in another module. Inferring `T.__name__` leads
back to the name argument, so ty falls back to `str` for the attribute.

`parameter.py`:

```py
from typing import TypeVar
from typing_extensions import reveal_type
from names import name

T = TypeVar(name)  # error: [mismatched-typevar-name]
reveal_type(T.__name__)  # revealed: str
```

`names.py`:

```py
from parameter import T

name = T.__name__
```

## Unpacking a recursively growing tuple

This is a regression test for <https://github.com/astral-sh/ty/issues/3838>.

```py
while 1:
    # error: [possibly-unresolved-reference]
    # error: [possibly-unresolved-reference]
    x = (*x, x)

while 1:
    y = (y, *y)
```

## Concatenating a recursively growing tuple

A loop can append any number of elements. The inferred tuple becomes variable-length instead of
accumulating a new fixed-length alternative on each inference iteration.

```py
def repeat(flag: bool) -> None:
    value = ()
    while flag:
        value += (1,)
    reveal_type(value)  # revealed: tuple[Literal[1], ...]
```

## Alternating between fixed-length tuples

A loop can alternate between a finite set of tuple shapes without growing the tuple. The inferred
type preserves those shapes:

```py
def alternate(flag: bool):
    value = (1,)
    while flag:
        value = ("a", "b") if len(value) == 1 else (1,)
    reveal_type(value)  # revealed: tuple[Literal[1]] | tuple[Literal["a"], Literal["b"]]
```

## Unpacking a value with a growing type argument

Each time through the loop, the first unpacked value has another callable nested in its type.
Inference falls back to `Unknown` for that value. The initial `Box[int]` also reaches the read after
the loop.

```toml
[environment]
python-version = "3.14"
```

```py
from collections.abc import Callable

class Box[T]:
    next: tuple[Box[Callable[[], T]], bool]

def read(more: bool):
    value = Box[int]()
    while more:
        value, more = value.next
    reveal_type(value)  # revealed: Box[int] | Unknown
```

## Generic `NamedTuple` with recursive fields

This is a regression test for <https://github.com/astral-sh/ty/issues/3872>. Computing the
`NamedTuple` fields while building the class's MRO must not try to determine whether the same class
is a `TypedDict`.

```toml
[environment]
python-version = "3.14"
```

```py
from typing import NamedTuple

class Node[KT, VT](NamedTuple):
    children: tuple[Node[KT, VT], ...] | tuple[Leaf[VT], ...]

class Leaf[VT](NamedTuple):
    values: tuple[VT, ...]
```

## Literal reduction during cycle recovery

This is a regression test for <https://github.com/astral-sh/ty/issues/3851>. Constructing a union
during cycle recovery must not run redundancy checks between a literal and a protocol instance.
Resolving the protocol interface can depend on the expression inference query that is already being
recovered, which would introduce a new Salsa cycle.

```toml
[environment]
python-version = "3.14"
```

```py
from typing import Protocol, runtime_checkable

_: Any

@property
def prop(self) -> A:
    raise NotImplementedError

@runtime_checkable
class B(Protocol):
    _: A

x = 5

while isinstance(x, B):
    x = B()  # error: [abstract-class-instantiation]

type(x)
x = 2

from typing import Any, assert_type

assert_type(prop, property)

if bool:
    x = 5

while isinstance(x, B):
    x = B()  # error: [abstract-class-instantiation]

class A: ...
```

## Literal widening during cycle recovery

Once a recursively growing group of integer literals widens to `int`, later iterations must not
reintroduce individual literals. Otherwise, the inferred type continues changing and the cycle never
converges. This is a reduced regression test from SciPy's iterative sparse solvers.

```py
def solve(maxiter, a, b, c, d, e):
    iteration = 0
    stop = 0
    while iteration < maxiter:
        iteration = iteration + 1
        if iteration >= maxiter:
            stop = 7
        if a:
            stop = 6
        if b:
            stop = 5
        if c:
            stop = 4
        if d:
            stop = 3
        if e:
            stop = 2
        if stop > 0:
            break
    return stop
```

## Self-referential bare type alias

```toml
[environment]
python-version = "3.12"  # typing.TypeAliasType
```

```py
from typing import Union, TypeAliasType, Sequence, Mapping

A = list["A | None"]

def f(x: A):
    reveal_type(x)  # revealed: A
    reveal_type(x[0])  # revealed: A | None

JSONPrimitive = Union[str, int, float, bool, None]
JSONValue = TypeAliasType("JSONValue", 'Union[JSONPrimitive, Sequence["JSONValue"], Mapping[str, "JSONValue"]]')

def _(x: JSONValue):
    reveal_type(x)  # revealed: Sequence[JSONValue] | float | None | Mapping[str, JSONValue]
```

## Self-referential legacy type variables

```py
from typing import Generic, TypeVar

B = TypeVar("B", bound="Base")  # error: [missing-type-argument]

class Base(Generic[B]):
    pass
```

## Parameter default values

This is a regression test for <https://github.com/astral-sh/ty/issues/1402>. When a parameter has a
default value that references the callable itself, we currently prevent infinite recursion by simply
falling back to `Unknown` for the type of the default value, which does not have any practical
impact except for the displayed type. We could also consider inferring `Divergent` when we encounter
too many layers of nesting (instead of just one), but that would require a type traversal which
could have performance implications. So for now, we mainly make sure not to panic or stack overflow
for these seemingly rare cases.

### Functions

```py
class C:
    def f(self: "C"):
        def inner_a(positional=self.a):
            return
        self.a = inner_a
        # revealed: def inner_a(positional=...) -> Unknown
        reveal_type(inner_a)

        def inner_b(*, kw_only=self.b):
            return
        self.b = inner_b
        # revealed: def inner_b(*, kw_only=...) -> Unknown
        reveal_type(inner_b)

        def inner_c(positional_only=self.c, /):
            return
        self.c = inner_c
        # revealed: def inner_c(positional_only=..., /) -> Unknown
        reveal_type(inner_c)

        def inner_d(*, kw_only=self.d):
            return
        self.d = inner_d
        # revealed: def inner_d(*, kw_only=...) -> Unknown
        reveal_type(inner_d)
```

We do, however, still check assignability of the default value to the parameter type:

```py
class D:
    def f(self: "D"):
        # error: [invalid-parameter-default] "Default value of type `(a: int = ...) -> Unknown` is not assignable to annotated parameter type `int`"
        def inner_a(a: int = self.a): ...
        self.a = inner_a
```

### Lambdas

```py
class C:
    def f(self: "C"):
        self.a = lambda positional=self.a: positional
        self.b = lambda *, kw_only=self.b: kw_only
        self.c = lambda positional_only=self.c, /: positional_only
        self.d = lambda *, kw_only=self.d: kw_only

        # revealed: (positional=...) -> Unknown | ((positional=...) -> Divergent)
        reveal_type(self.a)

        # revealed: (*, kw_only=...) -> Unknown | ((*, kw_only=...) -> Divergent)
        reveal_type(self.b)

        # revealed: (positional_only=..., /) -> Unknown | ((positional_only=..., /) -> Divergent)
        reveal_type(self.c)

        # revealed: (*, kw_only=...) -> Unknown | ((*, kw_only=...) -> Divergent)
        reveal_type(self.d)
```

### Self-referential decorated functions

Resolving a decorated function's callable signature must not eagerly infer its default values.
Otherwise, a default that refers back to the decorated name can re-enter the reachability check for
an earlier assertion and prevent inference from converging. This is a regression test for
<https://github.com/astral-sh/ty/issues/4308>.

```py
f = lambda: f
assert f  # error: [redundant-condition] "always truthy"

@property
def f(x=lambda: f): ...
```

The same cycle must converge when the parameter and return type are annotated:

```py
g = lambda: g
assert g  # error: [redundant-condition] "always truthy"

@property
def g(x: object = lambda: g) -> None: ...
```

### Diagnostics for self-referential decorated functions

We reject a decorator that expects an integer instead of a function. Displaying the function's
signature in that diagnostic can infer its self-referential default value. We report the error after
function inference finishes, so diagnostic formatting does not create a cycle through the
reachability check for the earlier assertion. This is a regression test for
<https://github.com/astral-sh/ty/issues/4440>.

```py
def decorator(value: int) -> int:
    return value

f = lambda: f
assert f  # error: [redundant-condition] "always truthy"

# error: [invalid-argument-type] "Expected `int`, found `def f(x=...) -> Unknown`"
@decorator
def f(x=lambda: f): ...
```

### Self-referential property construction

Constructing a property explicitly has the same behavior as decorator syntax:

```py
f = lambda: f
assert f  # error: [redundant-condition] "always truthy"

def getter(x=lambda: f): ...

f = property(getter)
```

### Self-referential callable decorators

The cycle is not specific to properties. A decorator that returns a callable with a fixed signature
must also terminate:

```py
from collections.abc import Callable
from typing import Any

def decorator(fn: Callable[[Any], Any]) -> Callable[[Any], Any]:
    return fn

f = lambda: f
assert f  # error: [redundant-condition] "always truthy"

@decorator
def f(x=lambda: f): ...
```

### Self-referential ParamSpec decorators

A decorator can capture a function's parameters and return a callable with a different signature.
Capturing those parameters must not evaluate a self-referential default.

```toml
[environment]
python-version = "3.12"
```

```py
from collections.abc import Callable

def decorator[**P](fn: Callable[P, None]) -> Callable[[], None]:
    return lambda: None

f = lambda: f
assert f  # error: [redundant-condition] "always truthy"

@decorator
def f(x=lambda: f) -> None: ...

reveal_type(f)  # revealed: () -> None
```

### Self-referential generic properties

A generic getter's annotations are inferred in its type-parameter scope. Constructing the property
must not pull its self-referential default into that inference.

```toml
[environment]
python-version = "3.12"
```

```py
f = lambda: f
assert f  # error: [redundant-condition] "always truthy"

@property
def f[T](value: T, callback=lambda: f) -> T:
    return value

reveal_type(f)  # revealed: property
```

## Class decorator annotations depend on the decorated class

A decorator's annotations can refer to an instance of the decorated class. We report the invalid
annotations and preserve the class binding, so constructor calls can still be checked.

```pyi
from typing_extensions import reveal_type

# error: [invalid-type-form] "Variable `annotation` cannot be used as a type"
# error: [invalid-type-form] "Variable `annotation` cannot be used as a type"
def identity(value: annotation) -> annotation: ...

@identity
class Example:
    def __init__(self, name: str) -> None: ...

annotation = Example("example")

reveal_type(Example)  # revealed: <class 'Example'>
Example(123)  # error: [invalid-argument-type] "Expected `str`, found `Literal[123]`"
```

## Class decorator annotations depend on the decorated class through a type alias

A type alias can introduce the same dependency on the decorated class. Importers still see the class
and can check its constructor arguments.

```toml
[environment]
python-version = "3.12"
```

`example.pyi`:

```pyi
type Alias = annotation

def identity(value: Alias) -> Alias: ...

@identity
class Example:
    def __init__(self, name: str) -> None: ...

annotation = type[Example]
```

`main.py`:

```py
from example import Example

reveal_type(Example)  # revealed: <class 'Example'>
Example("example")
Example(123)  # error: [invalid-argument-type] "Expected `str`, found `Literal[123]`"
```

## Inherited annotations depend on the result of overload resolution

Looking up `kind` to select a decorator overload requires resolving the bases, which refer back to
the decorated class. Since `kind` is `int`, the second overload applies and `Child.Item` resolves to
the type alias on `Result`.

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing import NamedTuple, Protocol, overload

class Result:
    type Item = int

class HasStrKind(Protocol):
    kind: type[str] | None

class Base:
    kind: type["Child.Item"] | None

class Record(NamedTuple):
    item: "Child.Item"

@overload
def choose[T: HasStrKind](cls: type[T]) -> type[T]: ...
@overload
def choose(cls: type[Base]) -> type[Result]: ...

@choose
class Child(Base, Record):
    kind = int
    Item = kind

reveal_type(Child)  # revealed: type[Result]
```

## Dataclass outside a decorator whose annotations depend on the class

An outer `@dataclass` still generates an initializer when the inner decorator's annotations depend
on the decorated class.

```pyi
from dataclasses import dataclass
from typing_extensions import reveal_type

# error: [invalid-type-form] "Variable `annotation` cannot be used as a type"
# error: [invalid-type-form] "Variable `annotation` cannot be used as a type"
def identity(value: annotation) -> annotation: ...

@dataclass
@identity
class Example:
    name: str

annotation = Example("example")

reveal_type(Example)  # revealed: <class 'Example'>
reveal_type(Example("example").name)  # revealed: str
Example()  # error: [missing-argument] "No argument provided for required parameter `name`"
Example(123)  # error: [invalid-argument-type] "Expected `str`, found `Literal[123]`"
```

## Recursive lambda used as a class decorator

The lambda returns a name that can refer back to the lambda itself. Inferring the decorated class
converges even when another binding of that name has an unknown type.

```py
make = lambda cls: result
try:
    raise Exception
except Exception:
    @make
    class result: ...

    result = make
finally:
    from unknown_module import member as result  # error: [import-not-found]
```

## Decorated methods with implicit class attributes

This is a regression test for <https://github.com/astral-sh/ty/issues/3471>.

```py
from collections.abc import Callable
from typing import TypeVar

class A: ...

T = TypeVar("T")
U = TypeVar("U", bound=A)
C = Callable[[T, U], object]

def d() -> Callable[[C[U, A]], object]:
    raise NotImplementedError

class B:
    @d()
    def m1(self, p):
        pass

    @d()
    def m2(self, p):
        self.__slots__  # error: [missing-attribute]
```

## Function annotation and dynamic `NamedTuple` / `NewType`

This is a regression test for <https://github.com/astral-sh/ty/issues/3485> and
<https://github.com/astral-sh/ty/issues/3682>. Type traversal during cycle recovery should not force
the lazy base of a `NewType`.

```py
class C:
    pass

def f():
    pass

def g() -> T:  # error: [unresolved-reference]
    pass

g()

from typing import NamedTuple, NewType

X = NamedTuple("X", [("x", "X")]), None  # error: [invalid-type-form]

list(X)
min(X)  # error: [invalid-argument-type]
T = f()

X = NewType("X", C)
```

The runtime callable returned by `NewType` also carries the lazy base and must use the same
cycle-safe traversal.

```py
class C: ...

def f(): ...
def g() -> T: ...

g()
from typing import NamedTuple, NewType

X = NewType("X", C)
Y = NamedTuple("Y", [("a", "Y")]), X  # error: [invalid-type-form]
min(Y)  # error: [invalid-argument-type]
T = f()
```

## Decorator defined on a base class with constrained typevars, accessed from a subclass with decorated generic parameters

This example was minimized from
[a real issue in `robotframework`](https://github.com/astral-sh/ty/issues/2637#issuecomment-3807037935).
It created
[a complicated cycle with multiple cycle heads](https://gist.github.com/oconnor663/c996ed2cc97d172dd4b9a8d8207dc7ac),
which also involved
[a tricky Salsa behavior that comes up when a query oscillates between being a cycle head and not being one](https://gist.github.com/oconnor663/c2a7662e3d88048b691754da957121d1).

`entry.py`:

```py
from derived import Derived

Derived.decorate
# revealed: bound method <class 'Derived'>.decorate[T](item_class: type[T]) -> type[T]
reveal_type(Derived.decorate)
```

`derived.py`:

```py
from ty_extensions._internal import reveal_mro
import bases

class Derived(bases.GenericBase["Foo", "Bar"]): ...

@Derived.decorate
class Foo(bases.Foo): ...

# revealed: <class 'Foo'>
reveal_type(Foo)
# revealed: (<class 'derived.Foo'>, <class 'bases.Foo'>, <class 'object'>)
reveal_mro(Foo)

@Derived.decorate
class Bar(bases.Bar): ...

# revealed: <class 'Bar'>
reveal_type(Bar)
# revealed: (<class 'derived.Bar'>, <class 'bases.Bar'>, <class 'object'>)
reveal_mro(Bar)
```

`bases.py`:

```py
from typing import Generic, TypeVar, Type
from ty_extensions._internal import reveal_mro

T = TypeVar("T")
B1 = TypeVar("B1", bound="Foo")
B2 = TypeVar("B2", bound="Bar")

class GenericBase(Generic[B1, B2]):
    @classmethod
    def decorate(cls, item_class: Type[T]) -> Type[T]:
        return item_class

# revealed: <class 'GenericBase'>
reveal_type(GenericBase)
# revealed: (<class 'GenericBase[Unknown, Unknown]'>, typing.Generic, <class 'object'>)
reveal_mro(GenericBase)
# revealed: (<class 'GenericBase[Foo, Bar]'>, typing.Generic, <class 'object'>)
reveal_mro(GenericBase["Foo", "Bar"])

class Foo: ...
class Bar: ...
```

## Known class instances with a shadowed typing module

```toml
[environment]
python-version = "3.10"
```

String members retain their types when a local `typing.py` introduces an inference cycle. Resolving
`str`'s bases looks up `Sequence` in that module. Determining whether the assignment is reachable
requires inferring `trigger`'s return annotation. Resolving `C.attribute` requires determining `C`'s
metaclass. Checking a call to that unknown metaclass constructs a class namespace with `str` keys,
completing the cycle. The consumer is checked before the shadowing module.

This is a regression test for <https://github.com/astral-sh/ty/issues/4456>.

`m.py`:

```py
reveal_type("a".encode())  # revealed: bytes
```

`typing.py`:

```py
class C(metaclass=missing): ...  # error: [unresolved-reference]

def trigger() -> C.attribute: ...

trigger()
Sequence = object
```

## Known class instances after checking the shadowing module

```toml
[environment]
python-version = "3.10"
```

String members retain their types when the shadowing module is checked first, as they do when the
consumer is checked first.

`typing.py`:

```py
class C(metaclass=missing): ...  # error: [unresolved-reference]

def trigger() -> C.attribute: ...

trigger()
Sequence = object
```

`m.py`:

```py
reveal_type("a".encode())  # revealed: bytes
```

## Dynamic class metaclasses in loop conditions

Determining whether a loop body is reachable can depend on the metaclass of a dynamic class created
in the loop, whose base in turn depends on that reachability.

### `type`

```py
value = 0
while value:
    value = type("C", (value,), {})
```

### `types.new_class`

```py
from types import new_class

value = 0
while value:
    value = new_class("C", (value,))
```

## Generic call constraining a list initializer

```toml
[environment]
python-version = "3.12"
```

An unannotated list receives element types from both its initializer and its later uses. Here the
return annotation supplies `T` through `keep`, but the list also contains an `int`. Returning it as
`list[T]` would be unsafe.

```py
def keep[U](values: list[U]) -> list[U]:
    return values

def make[T](arg: T) -> list[T]:
    values = [42]
    reveal_type(values)  # revealed: list[T@make | int]
    return keep(values)  # error: [invalid-explicit-return]
```

## A nested union inside and outside a bound method

Both alternatives for `items` are one-element tuples. While normalizing the outer `copy` method, ty
can encounter the same method on the inner frozenset. That recursion must not affect the independent
tuple in the next field.

```py
from typing import Literal

def check(flag: bool):
    items = (frozenset({1}).copy,) if flag else (0,)
    state = None
    for _ in range(2):
        state = (frozenset((items,)).copy, items, state)
        size: Literal[1] = len(state[1])
        state[1].append(42)  # error: [missing-attribute]
```

## A decorator whose inferred return type changes during cycle recovery

The decorator's overload depends on `Child.item`, whose inherited type depends in turn on the
decorated `Child`. Even if we widen the public binding to include both overload results, the class
body still needs the original class to infer `self`.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Any, Protocol, overload

class HasItem(Protocol):
    item: type[str]

@overload
def wrap[T: HasItem](cls: type[T]) -> type[T]: ...
@overload
def wrap(cls: type) -> type[Any]: ...
def wrap(cls: type) -> type:
    return cls

class Base[T = "Child.Item"]:
    item: type[T]

@wrap
class Child(Base):
    item = str
    Item = item

    def read(self):
        reveal_type(self)  # revealed: Self@read
```

## Recursive return annotations

### An annotation that refers to its own return

A call in its own return annotation provides no evidence that the function never returns. A separate
union member can provide a result, even when that member is `Never`.

```py
from typing_extensions import Never, assert_type
from ty_extensions._internal import TypeOf, Unknown

def f() -> "TypeOf[f()]":
    return 1

f()
bad: str = 1  # error: [invalid-assignment]
reveal_type(f)  # revealed: def f() -> Unknown
x: str = f()

def g() -> "int | TypeOf[g()]":
    return 1

assert_type(g(), int)

def unknown() -> "Unknown | TypeOf[unknown()]":
    return 1

assert_type(unknown(), Unknown)

def never() -> "Never | TypeOf[never()]":
    raise RuntimeError

reveal_type(never)  # revealed: def never() -> Never
never()
unreachable: str = 1
```

### Adding an empty alternative to a conditional result

The second field supplies `None` to the first. Evaluating the condition at that input also gives
`None`. Adding `Never` to the union leaves that result unchanged.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def fields() -> "tuple[TypeOf[fields()[1]] | TypeOf[1 if fields()[0] is not None else None] | Never, None]":
    raise RuntimeError

def read() -> "TypeOf[fields()[0]]":
    return 1  # error: [invalid-explicit-return]

reveal_type(read)  # revealed: def read() -> None
```

### A condition and a restriction on the same input

Both alternatives produce integers. Neither can produce a string, even if the input is gradual.

```py
from ty_extensions import Intersection, Top
from ty_extensions._internal import TypeOf as T

def a() -> "T[1 if b() else 2] | Intersection[Top[T[b()]], int]":
    return "wrong"  # error: [invalid-explicit-return]

def b() -> "T[1 if a() else 2] | Intersection[Top[T[a()]], int]":
    return 1

wrong: bytes = b()  # error: [invalid-assignment]
reveal_type(a())  # revealed: int
```

The condition can also read a different field than the restriction.

```py
def fields() -> tuple[
    "T[1 if fields()[1] else 2] | Intersection[Top[T[fields()[0]]], int]",
    "Intersection[Top[T[fields()[1]]], int] | T[1 if fields()[0] else 2]",
]:
    raise RuntimeError

def read() -> "T[fields()[0]]":
    return "bad"  # error: [invalid-explicit-return]

bad: bytes = read()  # error: [invalid-assignment]
reveal_type(fields()[0])  # revealed: int
```

### Multiple observations of a late input in the same expression

On `None` the first disjunction produces `1`, so the second disjunction supplies `2`. On `2` both
disjunctions produce `2`.

```py
from ty_extensions._internal import TypeOf as T

def f() -> tuple[
    "T[(f()[1] or 1) and (f()[1] or 2)]",
    "T[(f()[2] or 1) and (f()[2] or 2)]",
    "T[(f()[3] or 1) and (f()[3] or 2)]",
    "T[(f()[4] or 1) and (f()[4] or 2)]",
    "T[(f()[5] or 1) and (f()[5] or 2)]",
    "T[(f()[6] or 1) and (f()[6] or 2)]",
    "T[(f()[7] or 1) and (f()[7] or 2)]",
    "T[(f()[8] or 1) and (f()[8] or 2)]",
    "T[(f()[9] or 1) and (f()[9] or 2)]",
    "T[(f()[10] or 1) and (f()[10] or 2)]",
    "T[(f()[11] or 1) and (f()[11] or 2)]",
    "T[(f()[12] or 1) and (f()[12] or 2)]",
    "T[(f()[13] or 1) and (f()[13] or 2)]",
    "T[(f()[14] or 1) and (f()[14] or 2)]",
    "T[(f()[15] or 1) and (f()[15] or 2)]",
    "T[(f()[16] or 1) and (f()[16] or 2)]",
    "T[(f()[17] or 1) and (f()[17] or 2)]",
    "T[(f()[18] or 1) and (f()[18] or 2)]",
    None,
]:
    raise RuntimeError

def read() -> "T[f()[0]]":
    return "bad"  # error: [invalid-explicit-return]

read()
bad: str = 1  # error: [invalid-assignment]
reveal_type(f()[0])  # revealed: Literal[2]
```

### An empty alternative with an input pending in another signature

The explicit `Never` on each copy contributes no values. The independent input supplies `None`.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf as T

def f() -> tuple["T[g()[0]] | Never", None]:
    raise RuntimeError

def g() -> tuple[
    "T[g()[1]] | Never",
    "T[g()[2]] | Never",
    "T[g()[3]] | Never",
    "T[g()[4]] | Never",
    "T[f()[1]] | Never",
]:
    raise RuntimeError

def read() -> "T[f()[0]]":
    return "bad"  # error: [invalid-explicit-return]

if read() is not None:
    unreachable: str = 1
reachable: str = 1  # error: [invalid-assignment]
reveal_type(read())  # revealed: None
```

### Reading one of several mutually dependent conditions first

Every alternative produces a truthy integer. A computed input has its own dependencies even when a
second condition in the same union selects the same value.

```py
from ty_extensions._internal import TypeOf as T

def a() -> "T[1 if b() else 2] | T[1 if c() else 3]":
    return "bad"  # error: [invalid-explicit-return]

def b() -> "T[1 if d() else 3] | T[1 if c() else 2]":
    raise RuntimeError

def c() -> "T[1 if d() else 2] | T[1 if a() else 3]":
    raise RuntimeError

def d() -> "T[1 if b() else 3] | T[1 if a() else 2]":
    raise RuntimeError

d()
bad: bytes = a()  # error: [invalid-assignment]
reveal_type(a())  # revealed: Literal[1]
```

### Comparable answers from different heads

The int bound can arrive at different times. Widening to it still excludes a string.

```py
from ty_extensions import Intersection as I, Top
from ty_extensions._internal import TypeOf as T

def a() -> "T[1 if b() else 2] | I[Top[T[d()]], int]":
    return "bad"  # error: [invalid-explicit-return]

def b() -> "I[Top[T[a()]], int] | T[1 if c() else 2]":
    raise RuntimeError

def c() -> "T[1 if d() else 2] | I[Top[T[b()]], int]":
    raise RuntimeError

def d() -> "I[Top[T[c()]], int] | T[1 if a() else 2]":
    raise RuntimeError

a()
bad: bytes = a()  # error: [invalid-assignment]
reveal_type(a())  # revealed: int
```

### Maintaining a restriction after literal widening

Reading the third function first can make the integer literals arrive after the restricted gradual
input. Combining these alternatives still excludes strings and bytes.

```py
from ty_extensions import Intersection as I
from ty_extensions._internal import TypeOf as T

def a() -> "T[1 if b() else 2] | I[T[d()], int]":
    return "bad"  # error: [invalid-explicit-return]

def b() -> "I[T[a()], int] | T[1 if c() else 2]":
    raise RuntimeError

def c() -> "T[1 if d() else 2] | I[T[b()], int]":
    raise RuntimeError

def d() -> "I[T[c()], int] | T[1 if a() else 2]":
    raise RuntimeError

c()
bad: bytes = a()  # error: [invalid-assignment]
```

### A selected arm copies its input

The constant condition never tests the recursive input. Its selected arm forwards the tuple element.
The explicit empty alternative can resolve that positive cycle.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf as T

def fields() -> "tuple[T[h()], int]":
    raise RuntimeError

def h() -> "T[fields()[0] if True else 0] | Never":
    return 1  # error: [invalid-explicit-return]

fields()
reveal_type(h)  # revealed: def h() -> Never
h()
unreachable: str = 1
```

### An independent input to another condition arrives later

Both conditions yield `None` when the last field supplies `None`. Recovering the first condition
gradually before reading the second would retain a speculative `1`.

```py
from ty_extensions._internal import TypeOf as T

def f() -> tuple[
    "T[1 if f()[0] else None] | T[1 if f()[1] is not None else None]",
    "T[f()[2]]",
    None,
]:
    raise RuntimeError

def read() -> "T[f()[0]]":
    return 1  # error: [invalid-explicit-return]

if read() is not None:
    unreachable: str = 1
reveal_type(f()[0])  # revealed: None
```

### The signature and annotation must both replace a tentative result

The last predicate can supply `None` through four separate groups of overloads. Testing the first
input before it receives this value could temporarily select `2`. Once the input is `None`, the only
reachable arm calls `die`.

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf as T

def die() -> Never:
    raise RuntimeError

@overload
def f3(i: Literal[10]) -> "T[f0(11)]": ...
@overload
def f3(i: Literal[3]) -> "T[f2(4)]": ...
def f3(i):
    raise RuntimeError

@overload
def f2(i: Literal[6]) -> "T[f1(7)]": ...
@overload
def f2(i: Literal[4]) -> "T[f2(5)]": ...
@overload
def f2(i: Literal[5]) -> "T[f2(6)]": ...
def f2(i):
    raise RuntimeError

@overload
def f1(i: Literal[7]) -> "T[f1(8)]": ...
@overload
def f1(i: Literal[8]) -> "T[f1(9)]": ...
@overload
def f1(i: Literal[9]) -> "T[f3(10)]": ...
def f1(i):
    raise RuntimeError

@overload
def f0(i: Literal[0]) -> "T[2 if f0(1) else die()]": ...
@overload
def f0(i: Literal[11]) -> "T[None if f0(1) else None]": ...
@overload
def f0(i: Literal[1]) -> "T[f0(2)]": ...
@overload
def f0(i: Literal[2]) -> "T[f3(3)]": ...
def f0(i):
    raise RuntimeError

def read() -> "T[f0(0)]":
    return 2  # error: [invalid-explicit-return]

def use():
    read()
    unreachable: str = 1

def inspect():
    reveal_type(f0(1))  # revealed: None
    reveal_type(f0(0))  # revealed: Never
```

### An intersection with a late input

The first eight positions refer back to one another. The other input to the intersection eventually
supplies `int`, which excludes a string. The circular input does not prove that the reader never
returns.

```py
from ty_extensions._internal import TypeOf as T
from ty_extensions import Intersection

def read() -> "T[f()[0]]":
    return "bad"  # error: [invalid-explicit-return]

def f() -> (
    "tuple[Intersection[T[f()[7]], T[f()[8]]], T[f()[0]], T[f()[1]], T[f()[2]], T[f()[3]], T[f()[4]], T[f()[5]], T[f()[6]], T[f()[9]], int]"
):
    raise RuntimeError

read()
reachable: str = 1  # error: [invalid-assignment]
```

### Widening a changing field preserves an independent empty result

The first eight fields circulate the result of the Boolean operation. Widening those fields leaves
the last field alone.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf as T

def f() -> "tuple[T[f()[7] and 1], T[f()[0]], T[f()[1]], T[f()[2]], T[f()[3]], T[f()[4]], T[f()[5]], T[f()[6]], Never]":
    raise RuntimeError

f()
reachable: str = 1  # error: [invalid-assignment]

def stop() -> "T[f()[8]]":
    raise RuntimeError

stop()
unreachable: str = 1
```

### Completing a condition is necessary even when both arms agree

Each field tests a different return position. The last field is empty, so none of those tests can
finish evaluating.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def fields() -> tuple[
    "TypeOf[1 if fields()[1] else 1]",
    "TypeOf[1 if fields()[2] else 1]",
    "TypeOf[1 if fields()[3] else 1]",
    "TypeOf[1 if fields()[4] else 1]",
    "TypeOf[1 if fields()[5] else 1]",
    "TypeOf[1 if fields()[6] else 1]",
    "TypeOf[1 if fields()[7] else 1]",
    "TypeOf[1 if fields()[8] else 1]",
    "TypeOf[1 if fields()[9] else 1]",
    "TypeOf[1 if fields()[10] else 1]",
    "TypeOf[1 if fields()[11] else 1]",
    "TypeOf[1 if fields()[12] else 1]",
    "TypeOf[1 if fields()[13] else 1]",
    "TypeOf[1 if fields()[14] else 1]",
    "TypeOf[1 if fields()[15] else 1]",
    "TypeOf[1 if fields()[16] else 1]",
    Never,
]:
    raise RuntimeError

def first() -> "TypeOf[fields()[0]]":
    return 1  # error: [invalid-explicit-return]

first()
unreachable: str = 1
```

### Successive decisions can invert the truth value of their input

The even-numbered results are `None`. Passing the truth value of an input straight through the test
would pick the wrong arm.

```py
from ty_extensions._internal import TypeOf

def fields() -> tuple[
    "TypeOf[1 if fields()[1] is None else None]",
    "TypeOf[1 if fields()[2] is None else None]",
    "TypeOf[1 if fields()[3] is None else None]",
    "TypeOf[1 if fields()[4] is None else None]",
    "TypeOf[1 if fields()[5] is None else None]",
    "TypeOf[1 if fields()[6] is None else None]",
    "TypeOf[1 if fields()[7] is None else None]",
    "TypeOf[1 if fields()[8] is None else None]",
    "TypeOf[1 if fields()[9] is None else None]",
    "TypeOf[1 if fields()[10] is None else None]",
    "TypeOf[1 if fields()[11] is None else None]",
    "TypeOf[1 if fields()[12] is None else None]",
    "TypeOf[1 if fields()[13] is None else None]",
    "TypeOf[1 if fields()[14] is None else None]",
    "TypeOf[1 if fields()[15] is None else None]",
    "TypeOf[1 if fields()[16] is None else None]",
    None,
]:
    raise RuntimeError

reveal_type(fields()[0])  # revealed: None
reveal_type(fields()[1])  # revealed: Literal[1]

if fields()[0] is not None:
    unreachable: int = ""
```

### Dependencies shared by two recursive returns

The last positions of `f` and `g` supply the inputs for the preceding positions. Each step tests the
result of a test in the other function. Even though the declarations depend on each other, every
field can be evaluated using fields closer to the end of the tuples.

```py
from typing import Literal
from ty_extensions._internal import TypeOf

def f() -> tuple[
    "TypeOf[1 if g()[0] is None or g()[1] is None else None]",
    "TypeOf[1 if g()[1] is None or g()[2] is None else None]",
    "TypeOf[1 if g()[2] is None or g()[3] is None else None]",
    "TypeOf[1 if g()[3] is None or g()[4] is None else None]",
    "TypeOf[1 if g()[4] is None or g()[5] is None else None]",
    "TypeOf[1 if g()[5] is None or g()[6] is None else None]",
    "TypeOf[1 if g()[6] is None or g()[7] is None else None]",
    "TypeOf[1 if g()[7] is None or g()[8] is None else None]",
    "TypeOf[1 if g()[8] is None or g()[9] is None else None]",
    "TypeOf[1 if g()[9] is None or g()[10] is None else None]",
    "TypeOf[1 if g()[10] is None or g()[11] is None else None]",
    "TypeOf[1 if g()[11] is None or g()[12] is None else None]",
    "TypeOf[1 if g()[12] is None or g()[13] is None else None]",
    "TypeOf[1 if g()[13] is None or g()[14] is None else None]",
    "TypeOf[1 if g()[14] is None or g()[15] is None else None]",
    "TypeOf[1 if g()[15] is None or g()[16] is None else None]",
    "TypeOf[1 if g()[16] is None or g()[17] is None else None]",
    None,
]:
    raise RuntimeError

def g() -> tuple[
    "TypeOf[1 if f()[1] is None else None]",
    "TypeOf[1 if f()[2] is None else None]",
    "TypeOf[1 if f()[3] is None else None]",
    "TypeOf[1 if f()[4] is None else None]",
    "TypeOf[1 if f()[5] is None else None]",
    "TypeOf[1 if f()[6] is None else None]",
    "TypeOf[1 if f()[7] is None else None]",
    "TypeOf[1 if f()[8] is None else None]",
    "TypeOf[1 if f()[9] is None else None]",
    "TypeOf[1 if f()[10] is None else None]",
    "TypeOf[1 if f()[11] is None else None]",
    "TypeOf[1 if f()[12] is None else None]",
    "TypeOf[1 if f()[13] is None else None]",
    "TypeOf[1 if f()[14] is None else None]",
    "TypeOf[1 if f()[15] is None else None]",
    "TypeOf[1 if f()[16] is None else None]",
    "TypeOf[1 if f()[17] is None else None]",
    Literal[1],
]:
    raise RuntimeError

reveal_type(f()[0])  # revealed: None
reveal_type(g()[0])  # revealed: Literal[1]

if f()[0] is not None:
    unreachable: int = ""

def first() -> "TypeOf[g()[0]]":
    return None  # error: [invalid-explicit-return]
```

### A finished input of an unfinished test

The test receives `True` through both signatures. Selecting a recursive arm cannot by itself supply
an answer. The third test also receives `None` and `bool`. Reordering those alternatives must
preserve both.

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

@overload
def f(x: Literal[0]) -> "TypeOf[f(x=0) if g(1) else 'other']": ...
@overload
def f(x: Literal[1]) -> "TypeOf[f(1) if g(1) else 'other']": ...
@overload
def f(x: Literal[2]) -> "None | TypeOf[f(2) if g(1) else 'other'] | TypeOf[bool(g(1))] | Never": ...
@overload
def f(x: Literal[3]) -> "TypeOf[g(2)]": ...
def f(x):
    raise ValueError

@overload
def g(x: Literal[1]) -> "TypeOf[f(3)]": ...
@overload
def g(x: Literal[2]) -> Literal[True]: ...
def g(x):
    raise ValueError

g(1)

def ok() -> "TypeOf[42 if f(0) else 43]":
    return 42

def wrong() -> "TypeOf[42 if f(1) else 43]":
    return b"wrong"  # error: [invalid-explicit-return]

def constrained() -> "TypeOf[f(2)]":
    return b"wrong"  # error: [invalid-explicit-return]

reveal_type(ok())  # revealed: Literal[42, 43]
reveal_type(wrong())  # revealed: Literal[42, 43]
reveal_type(constrained())  # revealed: None | bool
bad: str = 1  # error: [invalid-assignment]
```

### An independent alternative in a test with multiple inputs

The first two overloads each refer to themselves and test a different input. Both have a written
`int` alternative. Only the second test can supply a string.

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def coin() -> bool:
    return True

def die() -> Never:
    raise RuntimeError

@overload
def f(x: Literal[0]) -> "int | TypeOf[f(0) if coin() else ('other' if f(2) else die())]": ...
@overload
def f(x: Literal[1]) -> "int | TypeOf[f(1) if coin() else ('other' if f(3) else die())]": ...
@overload
def f(x: Literal[2]) -> "TypeOf[f(4)]": ...
@overload
def f(x: Literal[3]) -> "TypeOf[f(5)]": ...
@overload
def f(x: Literal[4]) -> None: ...
@overload
def f(x: Literal[5]) -> Literal[True]: ...
def f(x):
    raise RuntimeError

reveal_type(f(0))  # revealed: int
reveal_type(f(1))  # revealed: int | Literal["other"]
```

### Separate calls can have different truth values

Two reads of the same position have the same type. A true value from one call leaves a second call
free to return false. The expression `x or 1` is always truthy if it finishes evaluating. An outer
test with two truthy alternatives must still evaluate its condition.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def die() -> Never:
    raise RuntimeError

def fields() -> tuple[
    "TypeOf[die() if (fields()[2] if fields()[2] else 1) else 1]",
    "TypeOf[die() if (fields()[2] or 1) else 1]",
    "TypeOf[fields()[4]]",
    "TypeOf[1 if (1 if fields()[1] else 2) else None]",
    bool,
]:
    raise RuntimeError

def separate_calls():
    reveal_type(fields()[0])  # revealed: Literal[1]
    bad: int = ""  # error: [invalid-assignment]

def required():
    reveal_type(fields()[3])  # revealed: Never
    unreachable: int = ""

reveal_type(fields()[1])  # revealed: Never
```

### An independent path through a test

A true flag skips the recursive input. Its branch and the branch that depends on the next field can
both contribute to the result.

```py
from ty_extensions._internal import TypeOf

def flag() -> bool:
    return True

def fields() -> tuple[
    "TypeOf[1 if flag() or fields()[1] is None else None]",
    "TypeOf[1 if flag() or fields()[2] is None else None]",
    "TypeOf[1 if flag() or fields()[3] is None else None]",
    "TypeOf[1 if flag() or fields()[4] is None else None]",
    "TypeOf[1 if flag() or fields()[5] is None else None]",
    "TypeOf[1 if flag() or fields()[6] is None else None]",
    "TypeOf[1 if flag() or fields()[7] is None else None]",
    "TypeOf[1 if flag() or fields()[8] is None else None]",
    "TypeOf[1 if flag() or fields()[9] is None else None]",
    "TypeOf[1 if flag() or fields()[10] is None else None]",
    "TypeOf[1 if flag() or fields()[11] is None else None]",
    "TypeOf[1 if flag() or fields()[12] is None else None]",
    "TypeOf[1 if flag() or fields()[13] is None else None]",
    "TypeOf[1 if flag() or fields()[14] is None else None]",
    "TypeOf[1 if flag() or fields()[15] is None else None]",
    "TypeOf[1 if flag() or fields()[16] is None else None]",
    None,
]:
    raise RuntimeError

def read() -> "TypeOf[fields()[0]]":
    return "wrong"  # error: [invalid-explicit-return]

read()
reachable: str = 1  # error: [invalid-assignment]
```

### A known list supplies its element to another return

The element is a positive recursive reference. The explicit empty alternative can also reach the
list and the call that reads it. The first call here is to the function returning the list.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def items() -> "list[TypeOf[read()]]":
    return []

def read() -> "TypeOf[items()[0]] | Never":
    return 1  # error: [invalid-explicit-return]

items()
reveal_type(items)  # revealed: def items() -> list[Never]
read()
unreachable: str = 1
```

### Preserving the selected type through a generic call

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never
from ty_extensions._internal import TypeOf

def identity[T](x: T) -> T:
    return x

def pair() -> "tuple[TypeOf[read()], Never | TypeOf[read()]]":
    raise RuntimeError

def read() -> "TypeOf[identity(pair()[0])] | TypeOf[pair()[1]]":
    return 1  # error: [invalid-explicit-return]

pair()
read()
unreachable: str = 1
```

### A computation passed through an identity function

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never
from ty_extensions._internal import TypeOf

def identity[T](x: T) -> T:
    return x

def items() -> "list[TypeOf[read()]]":
    return []

def read() -> "TypeOf[identity(items()[0] + 1)] | Never":
    return 1

items()
read()
bad: str = 1  # error: [invalid-assignment]
```

### A choice and a positive reference in the same union

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def first() -> "TypeOf[1 if first() else 2] | TypeOf[first()] | Never":
    return 1

def second() -> "Never | TypeOf[second()] | TypeOf[1 if second() else 2]":
    return 1

first()
a: str = 1  # error: [invalid-assignment]
second()
b: str = 1  # error: [invalid-assignment]
```

A bound on a pending choice also needs the result of that choice.

```py
from ty_extensions import Top

def table() -> "dict[str, TypeOf[choose()]]":
    return {}

def choose() -> "Top[TypeOf[1 if table()['a'] else 2]] | Never":
    return 1

table()
choose()
c: str = 1  # error: [invalid-assignment]
```

### A supplied empty alternative and a computed input

A condition depending on an unresolved call still has to be evaluated. Adding `Never` to the
annotation cannot decide the condition or make the following statement unreachable.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def choose() -> "Never | TypeOf[1 if choose() else 2]":
    return 1

choose()
bad: str = 1  # error: [invalid-assignment]
reveal_type(choose)  # revealed: def choose() -> Literal[1]
```

The same applies to an element of a return type used in a computation.

```py
def pair() -> "tuple[Never | TypeOf[pair()[0] + 1], int]":
    return 1, 2

def read() -> "TypeOf[pair()[0]]":
    return 1

read()
bad_again: str = 1  # error: [invalid-assignment]
```

A copy of an element can instead use a supplied empty alternative.

```py
def fields() -> "tuple[TypeOf[(fields()[0], 0)[0]] | TypeOf[fields()[1]], Never]":
    raise RuntimeError

def stop() -> "TypeOf[fields()[0]]":
    raise RuntimeError

reveal_type(stop)  # revealed: def stop() -> Never
stop()
unreachable: str = 1
```

### The empty alternative reaches an entire group of positive references

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def fields() -> "tuple[TypeOf[fields()[1]], TypeOf[stop()]]":
    raise RuntimeError

def stop() -> "TypeOf[stop()] | Never | TypeOf[fields()[0]]":
    raise RuntimeError

fields
reveal_type(stop)  # revealed: def stop() -> Never
stop()
unreachable: str = 1
```

### Recursive growth through a union

The recursive calls supply no element type. The list still constrains the return value, even when
the annotation copies the entire result alongside it.

```py
from ty_extensions._internal import TypeOf

def items() -> "TypeOf[items()] | list[TypeOf[items()]]":
    return 1  # error: [invalid-explicit-return]

reveal_type(items())  # revealed: list[Unknown]
bad: str = items()  # error: [invalid-assignment]
```

An overload in another signature can copy the same partial list.

```py
from typing import Literal, overload

@overload
def f(x: Literal[0]) -> "TypeOf[f(1)] | list[TypeOf[f(1)]]": ...
@overload
def f(x: Literal[1]) -> "TypeOf[g(2)]": ...
def f(x):
    raise RuntimeError

@overload
def g(x: Literal[2]) -> "TypeOf[f(0)]": ...
@overload
def g(x: str) -> str: ...
def g(x):
    raise RuntimeError

g(2)
reveal_type(f(0))  # revealed: list[Unknown]
s: str = f(0)  # error: [invalid-assignment]
```

### Repeated occurrences of a recursive field

```toml
[environment]
python-version = "3.12"
```

```py
from ty_extensions._internal import TypeOf

type Four[T] = tuple[T, T, T, T] | T

def fields() -> "Four[TypeOf[fields()]]":
    raise RuntimeError

reveal_type(fields())  # revealed: tuple[Unknown, Unknown, Unknown, Unknown]
```

### A constructed alternative with the same shape as a recursive one

The recursive alternative copies the entire union into every position. The tuple shape and the
independently supplied alternative still constrain the result.

```toml
[environment]
python-version = "3.12"
```

```py
from ty_extensions import Top
from ty_extensions._internal import TypeOf

type Pair[T] = tuple[T, T]

def pair() -> "Pair[TypeOf[pair()]] | Pair[str]":
    return 1  # error: [invalid-explicit-return]

bad: bytes = pair()  # error: [invalid-assignment]

def bounded() -> "None | Pair[Top[TypeOf[bounded()]]]":
    return 1  # error: [invalid-explicit-return]

bad_bound: bytes = bounded()  # error: [invalid-assignment]

def cls() -> "type[list[TypeOf[cls()] | int]]":
    return 1  # error: [invalid-explicit-return]
```

A finite input can also contain an entire earlier alternative. All positions should get the actual
element type in this case.

```py
from typing import Literal, assert_type, overload

@overload
def f(x: Literal[0]) -> "Pair[TypeOf[f(1)]] | Pair[str]": ...
@overload
def f(x: Literal[1]) -> "TypeOf[f(2)]": ...
@overload
def f(x: Literal[2]) -> Pair[str]: ...
def f(x):
    raise RuntimeError

assert_type(f(0), Pair[Pair[str]] | Pair[str])
```

### Recursively growing tuple lengths and literal unions

```py
from typing import Literal
from ty_extensions._internal import TypeOf

def seq() -> "tuple[()] | TypeOf[seq() + (1,)]":
    return ()

def count() -> "Literal[1] | TypeOf[count() + 1]":
    return 1

reveal_type(seq())  # revealed: tuple[Literal[1], ...]
reveal_type(count())  # revealed: int
```

A growing literal union can also be the result of a single finite update.

```py
from typing import overload
from typing_extensions import assert_type

@overload
def f(x: Literal[0]) -> "TypeOf[f(1)] | TypeOf[f(0)] | Literal[1, 2]": ...
@overload
def f(x: Literal[1]) -> Literal[3, 4, 5, 6, 7, 8, 9]: ...
def f(x):
    raise RuntimeError

assert_type(f(0), Literal[1, 2, 3, 4, 5, 6, 7, 8, 9])
```

### Checking a function body before calling it

There is no module-level read of the signature. All the returns depend on each other, so the list
alternative applies to every overload. Its unknown element type is part of the declared input.

```py
from typing import overload
from typing_extensions import assert_type
from ty_extensions._internal import TypeOf, Unknown

@overload
def f(*, a) -> "TypeOf[f(d=1)] | TypeOf[f(b=1)]": ...
@overload
def f(*, b) -> "TypeOf[f(c=1)]": ...
@overload
def f(*, c) -> "TypeOf[f(a=1)] | list[Unknown]": ...
@overload
def f(*, d) -> "TypeOf[f(a=1)]": ...
def f(**kwargs): ...
def read() -> "TypeOf[f(c=1)]":
    return 1  # error: [invalid-explicit-return]

def check():
    assert_type(f(c=1), list[Unknown])
    if f(c=1) is None:
        bad: str = 1
```

### An uncalled reader of two mutually recursive overloads

```py
from typing import overload
from ty_extensions._internal import TypeOf

@overload
def f(*, b) -> "int | TypeOf[f(c=1)]": ...
@overload
def f(*, c) -> "TypeOf[g(d=1)]": ...
def f(**kwargs):
    raise RuntimeError

@overload
def g(*, a) -> "TypeOf[f(b=1)]": ...
@overload
def g(*, d) -> "TypeOf[f(c=1)] | TypeOf[g(a=1)]": ...
def g(**kwargs):
    raise RuntimeError

def read() -> "TypeOf[f(c=1)]":
    return b"bad"  # error: [invalid-explicit-return]
```

### Two negations of a recursive input

```py
from ty_extensions import Not
from ty_extensions._internal import TypeOf

def a() -> "Not[Not[TypeOf[c()]]] | TypeOf[b()]":
    raise RuntimeError

def b() -> "TypeOf[a()] | int":
    raise RuntimeError

def c() -> "TypeOf[a()]":
    raise RuntimeError

def read() -> "TypeOf[b()]":
    return b"bad"  # error: [invalid-explicit-return]
```

### Explicit bounds on a union of recursive inputs

```py
from typing import overload
from ty_extensions import Bottom, Top
from ty_extensions._internal import TypeOf

@overload
def f(*, a) -> "Bottom[Top[TypeOf[g()] | TypeOf[f(b=1)]]]": ...
@overload
def f(*, b) -> "TypeOf[f(c=1)]": ...
@overload
def f(*, c) -> "TypeOf[f(a=1)] | int": ...
def f(*args, **kw):
    raise RuntimeError

def read() -> "TypeOf[f(c=1)]":
    return b"bad"  # error: [invalid-explicit-return]

def g() -> "TypeOf[f(a=1)]":
    raise RuntimeError
```

### An intersection on one input of a recursive union

```py
from typing import overload
from ty_extensions import Intersection, Not
from ty_extensions._internal import TypeOf

@overload
def f(*, a) -> "Intersection[TypeOf[f(d=1)], Not[str]] | TypeOf[f(b=1)]": ...
@overload
def f(*, b) -> "TypeOf[f(c=1)]": ...
@overload
def f(*, c) -> "TypeOf[f(a=1)] | int": ...
@overload
def f(*, d) -> "TypeOf[f(a=1)]": ...
def f(**kw):
    raise RuntimeError

def read() -> "TypeOf[f(c=1)]":
    return b"bad"  # error: [invalid-explicit-return]
```

### A parameter annotation selects the source of a recursive return

```py
from typing import Literal, overload
from ty_extensions._internal import TypeOf

@overload
def f(x: Literal[0]) -> "TypeOf[f(1)]": ...
@overload
def f(x: Literal[1]) -> "TypeOf[f(0)] | TypeOf[f(1)] | int": ...
def f(x): ...
def read() -> "TypeOf[f(1)]":
    return "wrong"  # error: [invalid-explicit-return]
```

### An independent recursive overload in an uncalled function

The second overload includes the return of `f(2)`. Nothing establishes that `f(2)` never returns.

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

@overload
def f(x: Literal[0]) -> "TypeOf[f(1)]": ...
@overload
def f(x: Literal[1]) -> "TypeOf[f(0)] | TypeOf[f(1)] | Never | TypeOf[f(2)]": ...
@overload
def f(x: Literal[2]) -> "TypeOf[f(2)]": ...
def f(x):
    raise RuntimeError

def read() -> "TypeOf[f(1)]":
    return "ok"

def check():
    f(1)
    bad: str = 1  # error: [invalid-assignment]
```

### Negating a late answer

Once `f(c=1)` resolves to `Never`, its complement is `object`.

```py
from typing import overload
from typing_extensions import Never
from ty_extensions import Not
from ty_extensions._internal import TypeOf

@overload
def f(*, c) -> "TypeOf[f(a=1)] | Never": ...
@overload
def f(*, a) -> "TypeOf[f(d=1)] | TypeOf[f(b=1)]": ...
@overload
def f(*, b) -> "TypeOf[f(c=1)]": ...
@overload
def f(*, d) -> "TypeOf[f(a=1)]": ...
def f(**kwargs):
    raise RuntimeError

def negative() -> "Not[TypeOf[f(c=1)] | Never] | Never":
    return 1

def check():
    negative()
    bad: str = 1  # error: [invalid-assignment]
    f(c=1)
    unreachable: str = 1
```

### A union of unfinished fields

Each operand can depend on a different field. An explicitly written alternative supplies an initial
answer, even if it is the empty type. Without an alternative, both inputs are unresolved.

```py
from typing_extensions import Never, assert_type
from ty_extensions._internal import TypeOf, Unknown

def pair() -> "tuple[TypeOf[pair()[0]] | TypeOf[pair()[1]], TypeOf[pair()[0]] | TypeOf[pair()[1]]]":
    return 1, 1

def read() -> "TypeOf[pair()[1]] | Never":
    return 1

assert_type(read(), Unknown)
bad: str = 1  # error: [invalid-assignment]

def stop() -> "tuple[TypeOf[stop()[0]] | TypeOf[stop()[1]] | Never, TypeOf[stop()[0]]]":
    raise RuntimeError

def run() -> "TypeOf[stop()[0]]":
    return 1  # error: [invalid-explicit-return]

reveal_type(run)  # revealed: def run() -> Never
run()
unreachable: str = 1
```

### A transformation in a recursive union

Neither the upper bound of the provisional input nor a speculative branch should circulate when the
other field supplies `None`.

```py
from ty_extensions import Top
from ty_extensions._internal import TypeOf

def f() -> "tuple[TypeOf[f()[0]] | Top[TypeOf[f()[1]]], None]":
    return None, None

reveal_type(f()[0])  # revealed: None
if f()[0] is not None:
    unreachable: str = 1
```

```py
from typing_extensions import Never

def die() -> Never:
    raise RuntimeError

def g() -> "tuple[TypeOf[1 if g()[0] else die()] | TypeOf[g()[1]], TypeOf[g()[2]], None]":
    raise RuntimeError

reveal_type(g()[0])  # revealed: None
if g()[0] is not None:
    unreachable: str = 1
```

### A condition waiting on another condition

The first element of `g()` is explicitly empty. Propagating it through the first condition in `f`
also settles the short-circuit operation in `g`.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def die() -> Never:
    raise RuntimeError

def f() -> "tuple[TypeOf[1 if g()[0] else 2], TypeOf[1 if test() else die()]]":
    raise RuntimeError

def g() -> "tuple[Never, TypeOf[f()[1] and f()[0]]]":
    raise RuntimeError

def test() -> "TypeOf[g()[1]]":
    raise RuntimeError

def read() -> "TypeOf[f()[1]]":
    raise RuntimeError

reveal_type(read)  # revealed: def read() -> Never
read()
unreachable: str = 1
```

### A conditional and a copy of its eventual result

No branch of the conditional is supplied by its own pending copy. An independent field eventually
supplies `None` to the condition.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def die() -> Never:
    raise RuntimeError

def f() -> "tuple[TypeOf[1 if g()[0] else die()] | TypeOf[f()[0]], TypeOf[g()[1]], None]":
    raise RuntimeError

def g() -> "tuple[TypeOf[f()[1]] | Never, TypeOf[f()[2]]]":
    raise RuntimeError

f()[0]

def read() -> "TypeOf[f()[0]]":
    return 1  # error: [invalid-explicit-return]

def use():
    read()
    unreachable: str = 1
```

### A condition that reads a settled recursive input

Neither `fields` nor `value` supplies a concrete type. Both branches of an independent conditional
are possible. The result of the conditional still constrains the caller.

```py
from ty_extensions._internal import TypeOf

def fields() -> "tuple[TypeOf[fields()[1]], TypeOf[fields()[1]] | TypeOf[value()]]":
    raise RuntimeError

def value() -> "TypeOf[fields()[0]] | TypeOf[value()]":
    raise RuntimeError

def first() -> "TypeOf[1 if value() else 2]":
    return 1

def other() -> "TypeOf[1 if value() else 2]":
    return "bad"  # error: [invalid-explicit-return]

reveal_type(first())  # revealed: Literal[1, 2]
```

### A cycle of two conditional expressions

Resolving an input gradually lets either branch supply the result. Neither branch produces a string.

```py
from ty_extensions import Bottom
from ty_extensions._internal import TypeOf

def check():
    x: str = a()  # error: [invalid-assignment]

def a() -> "TypeOf[1 if b() else None]":
    return "wrong"  # error: [invalid-explicit-return]

def b() -> "TypeOf[1 if a() else None]":
    return 1

def read() -> "Bottom[TypeOf[b()]]":
    return 1

reveal_type(read())  # revealed: Literal[1] | None
bad: str = 1  # error: [invalid-assignment]
```

### A Boolean operation restricts a gradual recursive input

`x and 1` can return `x` only if `x` is falsy. This remains true when several overloads depend on
the value.

```py
from typing import Literal, overload
from ty_extensions._internal import TypeOf

@overload
def f(x: Literal[0]) -> "TypeOf[f(1) and 1]": ...
@overload
def f(x: Literal[1]) -> "TypeOf[f(0)]": ...
def f(x):
    raise RuntimeError

def read() -> "TypeOf[f(0)]":
    return "wrong"  # error: [invalid-explicit-return]

f(0)
bad: str = 1  # error: [invalid-assignment]
reveal_type(f(0))  # revealed: (Unknown & ~AlwaysTruthy) | Literal[1]
```

### A test with an unfinished element

The return type of `any` is known even when its argument contains a recursive reference.

```py
from ty_extensions._internal import TypeOf

def f() -> "tuple[TypeOf[g()], TypeOf[f()[0]] | TypeOf[f()[1]], TypeOf[1 if any([f()[0]]) else 2]]":
    raise RuntimeError

def g() -> "TypeOf[f()[0]] | TypeOf[f()[1]]":
    raise RuntimeError

def check() -> "TypeOf[f()[2]]":
    return "bad"  # error: [invalid-explicit-return]

reveal_type(check())  # revealed: Literal[1, 2]
```

### Stable positions inside a varying signature

Two fields can keep exchanging estimates. An unrelated return of a nested callable is fully
determined even when its parameter type depends on those fields.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, Callable, Never
from ty_extensions._internal import TypeOf

def identity[T](value: T) -> T:
    return value

def f() -> tuple[
    "TypeOf[f()[1]]",
    "TypeOf[identity(f()[0])]",
    Callable[["TypeOf[f()[1]]"], Never],
]:
    raise RuntimeError

def arg() -> Any:
    return 1

def g() -> "TypeOf[f()[2](arg())]":
    return 1  # error: [invalid-explicit-return]

g()
unreachable: str = 1
```

### Materializing a recovered return twice

A materialization is already fully static, even when an unproductive return supplied the gradual
type. Applying the opposite materialization preserves that result.

```py
from ty_extensions import Bottom, Top
from ty_extensions._internal import TypeOf

def f() -> "TypeOf[f()]":
    return 1

def upper() -> "Bottom[Top[TypeOf[f()]]]":
    return 1

def lower() -> "Top[Bottom[TypeOf[f()]]]":
    raise RuntimeError

reveal_type(upper())  # revealed: object
bad: str = 1  # error: [invalid-assignment]
reveal_type(lower)  # revealed: def lower() -> Never
lower()
unreachable: str = 1
```

### A recursive field with a known sibling

```py
from ty_extensions._internal import TypeOf

def pair() -> "tuple[TypeOf[pair()[0]], int]":
    return (1, 2)

def read() -> "TypeOf[pair()[0]]":
    return 1

reveal_type(pair()[1])  # revealed: int
read()
bad: str = 1  # error: [invalid-assignment]
```

Unioning the unresolved field with `Never` in a separate declaration still gives no evidence that
this call never returns.

```py
from typing_extensions import Never

def read_again() -> "TypeOf[pair()[0]] | Never":
    return 1

read_again()
another: str = 1  # error: [invalid-assignment]
```

The unresolved field might also be `None`. Discarding the first branch would make the call below
look non-returning.

```py
def die() -> Never:
    raise RuntimeError

def choose() -> "TypeOf[1 if pair()[0] is None else die()]":
    return 1

choose()
still_checked: str = 1  # error: [invalid-assignment]
```

### Feedback to another field

A return can depend on two different positions within the same constructor. Only a field that feeds
back into itself can drop its own unresolved reference in favor of a supplied alternative.

```py
from typing_extensions import Never, assert_type
from ty_extensions._internal import TypeOf, Unknown

def fields() -> tuple[
    tuple["TypeOf[fields()[0][0]]", ...],
    "TypeOf[fields()[0][0]] | TypeOf[fields()[3]]",
    "TypeOf[fields()[2]] | TypeOf[fields()[3]]",
    Never,
]:
    raise RuntimeError

def read() -> "TypeOf[fields()[1]]":
    return 1

def stop() -> "TypeOf[fields()[2]]":
    return 1  # error: [invalid-explicit-return]

def maybe() -> "None | TypeOf[fields()[0][0]]":
    return 1

assert_type(maybe(), Unknown | None)
assert_type(read(), Unknown)
bad: str = 1  # error: [invalid-assignment]
reveal_type(stop)  # revealed: def stop() -> Never
stop()
unreachable: str = 1
```

### A condition depends on the result of another field

Once the first field supplies `None`, the test in the last field can be evaluated. An earlier choice
based on an incomplete return must not circulate among the fields.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import assert_type
from ty_extensions._internal import TypeOf

type Id[T] = T

def fields() -> tuple[
    "None | TypeOf[fields()[1]]",
    "Id[TypeOf[fields()[2]]]",
    "Id[TypeOf[fields()[3]]]",
    "TypeOf[1 if fields()[0] else None]",
]:
    raise RuntimeError

bad: str = fields()[0]  # error: [invalid-assignment]
assert_type(fields()[3], None)
if fields()[2] is not None:
    unreachable: str = 1
```

### A long chain with a computation in the middle

Most fields just copy the next field. The addition has to be evaluated before its result feeds back
into the first field. An earlier alternative could otherwise persist in the union.

```py
from typing import Literal
from typing_extensions import assert_type
from ty_extensions._internal import TypeOf

def fields() -> tuple[
    "TypeOf[fields()[0]] | TypeOf[fields()[1]]",
    "TypeOf[fields()[2]]",
    "TypeOf[fields()[3]]",
    "TypeOf[fields()[4]]",
    "TypeOf[fields()[5]]",
    "TypeOf[fields()[6]]",
    "TypeOf[fields()[7]]",
    "TypeOf[fields()[8]]",
    "TypeOf[fields()[9]]",
    "TypeOf[fields()[10]]",
    "TypeOf[fields()[11]]",
    "TypeOf[fields()[12]]",
    "TypeOf[fields()[13]]",
    "TypeOf[fields()[14]]",
    "TypeOf[fields()[15]]",
    "TypeOf[fields()[16] + 1]",
    "TypeOf[fields()[17]]",
    "TypeOf[fields()[18]]",
    Literal[1],
]:
    raise RuntimeError

assert_type(fields()[0], Literal[2])
assert_type(fields()[15], Literal[2])
assert_type(fields()[16], Literal[1])
bad: Literal[1] = fields()[0]  # error: [invalid-assignment]
```

### A chain of references split between two returns

Both tuples read from the other. The first element of `f` depends on the last one through all eight
elements of `g`.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def f() -> tuple[
    "TypeOf[f()[1]]",
    "TypeOf[f()[2]]",
    "TypeOf[f()[3]]",
    "TypeOf[f()[4]]",
    "TypeOf[f()[5]]",
    "TypeOf[f()[6]]",
    "TypeOf[f()[7]]",
    "TypeOf[g()[0]]",
    "TypeOf[f()[9]]",
    Never,
]:
    raise RuntimeError

def g() -> tuple[
    "TypeOf[g()[1]]",
    "TypeOf[g()[2]]",
    "TypeOf[g()[3]]",
    "TypeOf[g()[4]]",
    "TypeOf[g()[5]]",
    "TypeOf[g()[6]]",
    "TypeOf[g()[7]]",
    "TypeOf[f()[8]]",
]:
    raise RuntimeError

def stop() -> "TypeOf[f()[0]]":
    return 1  # error: [invalid-explicit-return]

stop()
unreachable: str = 1
```

### Two choices waiting for each other

The first position of `g` has type `Never`. Testing the second position of `f` can only return `1`,
in which case the `and` expression must evaluate that uninhabited input.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def die() -> Never:
    raise RuntimeError

def f() -> "tuple[TypeOf[g()[0]], TypeOf[1 if g()[1] else die()]]":
    raise RuntimeError

def g() -> "tuple[Never, TypeOf[f()[1] and f()[0]]]":
    raise RuntimeError

def read() -> "TypeOf[f()[1]]":
    return 1  # error: [invalid-explicit-return]

reveal_type(read)  # revealed: def read() -> Never
read()
unreachable: str = 1
```

### An implicit truthiness test

The result of `__bool__` depends on another position of the same return.

```py
from typing import Literal
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def die() -> Never:
    raise RuntimeError

class C:
    def __bool__(self) -> "TypeOf[fields()[1]]":
        return False

def fields() -> "tuple[TypeOf[fields()[0]] | TypeOf[1 if C() else die()], TypeOf[fields()[2]], Literal[False]]":
    raise RuntimeError

def read() -> "TypeOf[fields()[0]]":
    return 1  # error: [invalid-explicit-return]

read()
unreachable: str = 1
```

### Delayed growth through another field

The first two fields repeatedly wrap the same input. The last field has an independent answer.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def fields() -> tuple[
    "TypeOf[fields()[1]] | tuple[TypeOf[fields()[1]], TypeOf[fields()[1]]]",
    "TypeOf[fields()[0]]",
    Never,
]:
    return 1  # error: [invalid-explicit-return]

def stop() -> "TypeOf[fields()[2]]":
    return 1  # error: [invalid-explicit-return]

stop()
unreachable: str = 1
```

### Multiple recursive alternatives

Both alternatives supply a tuple. Unbounded growth of its contents must leave that constraint
intact.

```py
from ty_extensions._internal import TypeOf
from ty_extensions import Top, Bottom

def direct() -> "tuple[TypeOf[direct()]] | tuple[TypeOf[direct()] | None]":
    return 1  # error: [invalid-explicit-return]

def bounded() -> "Top[tuple[TypeOf[bounded()] | int]] | Bottom[tuple[TypeOf[bounded()] | None]]":
    return 1  # error: [invalid-explicit-return]
```

### Bounds on repeated aliases

A specialized argument can itself contain the previous expansion of the alias. Shortening that copy
must preserve a known outer type and the other positions in the return.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never, assert_type
from ty_extensions import Top, Bottom
from ty_extensions._internal import TypeOf

type More[T] = T | tuple[T | int, T | int]

def cls() -> "type[More[Top[TypeOf[cls()]]]] | type[More[Bottom[TypeOf[cls()]]]]":
    return 1  # error: [invalid-explicit-return]

def values() -> (
    "tuple[type[More[Top[TypeOf[values()[1]]]]] | type[More[Bottom[TypeOf[values()[1]]]]], TypeOf[values()[0]], Never]"
):
    return 1  # error: [invalid-explicit-return]

def repeated() -> "More[Top[More[TypeOf[repeated()]]]] | More[Bottom[More[TypeOf[repeated()]]]]":
    raise RuntimeError

repeated()
bad: str = 1  # error: [invalid-assignment]
assert_type(values()[2], Never)
```

### Growth across constructor fields

The list can contain another list from the previous pass, even though it came from a different
position. An integer can't satisfy the first element of the returned tuple.

```py
from ty_extensions._internal import TypeOf

def f() -> "tuple[list[TypeOf[f()[1]]] | None, TypeOf[f()[0]]]":
    return 1, 1  # error: [invalid-explicit-return]

f()
bad: str = 1  # error: [invalid-assignment]
```

The first two positions can both wrap the other position. This does not affect the third.

```py
from typing_extensions import Never

def pair() -> "tuple[type[tuple[TypeOf[pair()[1]] | int] | tuple[TypeOf[pair()[1]] | None]], tuple[TypeOf[pair()[0]]], Never]":
    return 1  # error: [invalid-explicit-return]

def stop() -> "TypeOf[pair()[2]]":
    return 1  # error: [invalid-explicit-return]

stop()
unreachable: str = 1
```

### Copies of a bounded input

```py
from typing_extensions import Never
from ty_extensions import Top
from ty_extensions._internal import TypeOf

def f() -> "tuple[Top[tuple[TypeOf[f()[1]], TypeOf[f()[1]], TypeOf[f()[1]]]] | None, TypeOf[f()[0]], Never]":
    return 1  # error: [invalid-explicit-return]

def stop() -> "TypeOf[f()[2]]":
    raise RuntimeError

stop()
unreachable: str = 1
```

### A finite type resembling an earlier recursive alternative

When the last field supplies a concrete type, both copies of that type must survive, including the
one nested under another tuple.

```py
from typing_extensions import assert_type
from ty_extensions._internal import TypeOf

def f() -> tuple[
    "tuple[TypeOf[f()[2]] | int] | tuple[TypeOf[f()[2]] | None]",
    "TypeOf[f()[0]]",
    "tuple[TypeOf[f()[3]] | int] | tuple[TypeOf[f()[3]] | None]",
    "TypeOf[f()[4]]",
    str,
]:
    raise RuntimeError

Inner = tuple[str | int] | tuple[str | None]
assert_type(f()[0], tuple[Inner | int] | tuple[Inner | None])
assert_type(f()[1], tuple[Inner | int] | tuple[Inner | None])
```

### Growth in one field

An unbounded expansion should leave an independently supplied return available.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never
from ty_extensions._internal import TypeOf

type Grow[T] = list[Grow[T]] | T

def fields() -> "tuple[Grow[None | TypeOf[fields()[0]]], Never]":
    raise RuntimeError

def read() -> "TypeOf[fields()[1]]":
    return 1  # error: [invalid-explicit-return]

read()
unreachable: str = 1
```

### An independent field in a nested return

The first field would keep adding copies of the identity alias. Shortening it leaves the other
fields available for propagation.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never
from ty_extensions._internal import TypeOf

type Identity[T] = T

def fields() -> "tuple[tuple[Identity[TypeOf[fields()[0][0]]], TypeOf[fields()[0][2]], Never]]":
    raise RuntimeError

def read() -> "TypeOf[fields()[0][1]]":
    return 1  # error: [invalid-explicit-return]

reveal_type(read)  # revealed: def read() -> Never
read()
unreachable: str = 1
```

### A recursive field with a supplied alternative

Here the `Never` alternative feeds back into the declaration of the field itself.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def source() -> "tuple[Never, TypeOf[pair()[0]]]":
    raise RuntimeError

def pair() -> "tuple[TypeOf[source()[0]] | TypeOf[pair()[0]], int]":
    raise RuntimeError

def read() -> "TypeOf[pair()[0]]":
    raise RuntimeError

source()
reveal_type(read)  # revealed: def read() -> Never
read()
unreachable: str = 1
```

### A lower bound explicitly requested in a generic default

```toml
[environment]
python-version = "3.13"
```

```py
from ty_extensions import Bottom
from ty_extensions._internal import TypeOf

class C[T = Bottom[TypeOf[f()]], U = Bottom[TypeOf[g()]]]:
    a: T
    b: U
    flag: bool

def get() -> "C":
    raise RuntimeError

def f() -> "TypeOf[get().a if get().flag else get().b]":
    raise RuntimeError

def g() -> "TypeOf[get().a]":
    raise RuntimeError

reveal_type(get())  # revealed: C[Never, Never]
reveal_type(g)  # revealed: def g() -> Never
```

### An unrelated overload supplies no information about a recursive return

The call and the body must be checked consistently, whichever signature is needed first.

```py
from typing import overload
from ty_extensions._internal import TypeOf

@overload
def f(x: int) -> "TypeOf[g()]": ...
@overload
def f(x: str) -> int: ...
def f(x):
    return 1

def g() -> "TypeOf[f(0)]":
    return 1

f(0)
bad: str = 1  # error: [invalid-assignment]
```

### Call the other function first

```py
from typing import overload
from ty_extensions._internal import TypeOf

@overload
def f(x: int) -> "TypeOf[g()]": ...
@overload
def f(x: str) -> int: ...
def f(x):
    return 1

def g() -> "TypeOf[f(0)]":
    return 1

g()
f(0)
bad: str = 1  # error: [invalid-assignment]
reveal_type(f(""))  # revealed: int
reveal_type(g)  # revealed: def g() -> Unknown
```

### Overloads can resolve independently

The selected declaration depends on other returns in the same group. Applying `Top` or testing the
truthiness of an intermediate result must use the resolved type.

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions import Top
from ty_extensions._internal import TypeOf

def die() -> Never:
    raise RuntimeError

@overload
def f(x: Literal[0]) -> "Top[TypeOf[f(1)]]": ...
@overload
def f(x: Literal[1]) -> "TypeOf[f(2)]": ...
@overload
def f(x: Literal[2]) -> "TypeOf[f(3)]": ...
@overload
def f(x: Literal[3]) -> "TypeOf[f(4)]": ...
@overload
def f(x: Literal[4]) -> None: ...
@overload
def f(x: Literal[5]) -> "TypeOf[1 if f(1) else die()]": ...
def f(x):
    raise RuntimeError

reveal_type(f(0))  # revealed: None
n: None = f(0)
if f(0) is not None:
    bad: str = 1

reveal_type(f(5))  # revealed: Never
f(5)
unreachable: str = 1
```

### A chain with an optional generic parameter

A chain of overloaded calls can resolve even with a generic parameter and an argument that needs
contextual inference. A bad argument must still fail overload resolution.

```py
from typing import Literal, TypeVar, overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

T = TypeVar("T")

def die() -> Never:
    raise RuntimeError

@overload
def f(x: Literal[0], items: list[int], y: T | None = None) -> "TypeOf[1 if f(1, []) else die()]": ...
@overload
def f(x: Literal[1], items: list[int]) -> "TypeOf[f(2, [])]": ...
@overload
def f(x: Literal[2], items: list[int]) -> "TypeOf[f(3, [])]": ...
@overload
def f(x: Literal[3], items: list[int]) -> "TypeOf[f(4, [])]": ...
@overload
def f(x: Literal[4], items: list[int]) -> "TypeOf[f(5, [])]": ...
@overload
def f(x: Literal[5], items: list[int]) -> "TypeOf[f(6, [])]": ...
@overload
def f(x: Literal[6], items: list[int]) -> "TypeOf[f(7, [])]": ...
@overload
def f(x: Literal[7], items: list[int]) -> "TypeOf[f(8, [])]": ...
@overload
def f(x: Literal[8], items: list[int]) -> "TypeOf[f(9, [])]": ...
@overload
def f(x: Literal[9], items: list[int]) -> "TypeOf[f(10, [])]": ...
@overload
def f(x: Literal[10], items: list[int]) -> "TypeOf[f(11, [])]": ...
@overload
def f(x: Literal[11], items: list[int]) -> "TypeOf[f(12, [])]": ...
@overload
def f(x: Literal[12], items: list[int]) -> "TypeOf[f(13, [])]": ...
@overload
def f(x: Literal[13], items: list[int]) -> "TypeOf[f(14, [])]": ...
@overload
def f(x: Literal[14], items: list[int]) -> "TypeOf[f(15, [])]": ...
@overload
def f(x: Literal[15], items: list[int]) -> "TypeOf[f(16, [])]": ...
@overload
def f(x: Literal[16], items: list[int]) -> None: ...
def f(x, items, y=None):
    raise RuntimeError

f(1, ["bad"])  # error: [no-matching-overload]
f(0, [])
unreachable: str = 1
```

### Returns in another overload group

```py
from typing import Literal, overload
from ty_extensions._internal import TypeOf

@overload
def f(x: Literal[0]) -> "TypeOf[g(1)]": ...
@overload
def f(x: Literal[3]) -> "TypeOf[f(4)]": ...
@overload
def f(x: Literal[4]) -> "TypeOf[f(5)]": ...
@overload
def f(x: Literal[5]) -> None: ...
def f(x):
    return None

@overload
def g(x: Literal[1]) -> "TypeOf[g(2)]": ...
@overload
def g(x: Literal[2]) -> "TypeOf[f(3)]": ...
def g(x):
    return None

reveal_type(f(0))  # revealed: None
if f(0) is not None:
    bad: str = 1
```

### A chain ending in Never

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

@overload
def f(x: Literal[0]) -> "TypeOf[g(1)]": ...
@overload
def f(x: Literal[3]) -> "TypeOf[f(4)]": ...
@overload
def f(x: Literal[4]) -> Never: ...
def f(x):
    raise RuntimeError

@overload
def g(x: Literal[1]) -> "TypeOf[g(2)]": ...
@overload
def g(x: Literal[2]) -> "TypeOf[f(3)]": ...
def g(x):
    raise RuntimeError

f(0)
unreachable: str = 1
```

### Successive conversions from values to types

```py
from typing import Literal, overload
from typing_extensions import assert_type

class C:
    @overload
    def __getattr__(self, name: Literal["a"]) -> "c.b": ...
    @overload
    def __getattr__(self, name: Literal["b"]) -> "c.c": ...
    @overload
    def __getattr__(self, name: Literal["c"]) -> "c.d": ...
    @overload
    def __getattr__(self, name: Literal["d"]) -> "c.e": ...
    @overload
    def __getattr__(self, name: Literal["e"]) -> None: ...
    def __getattr__(self, name):
        return None

c = C()
assert_type(c.a, None)
if c.a is not None:
    bad: str = 1
```

### A property supplying a class as a return annotation

```py
from typing import Literal, overload
from typing_extensions import assert_type
from ty_extensions._internal import TypeOf

class C:
    @property
    def cls(self) -> "TypeOf[f(1)]":
        return int

c = C()

@overload
def f(n: Literal[0]) -> "c.cls": ...
@overload
def f(n: Literal[1]) -> "TypeOf[f(2)]": ...
@overload
def f(n: Literal[2]) -> "TypeOf[f(3)]": ...
@overload
def f(n: Literal[3]) -> TypeOf[int]: ...
def f(n):
    return int

assert_type(f(0), int)
```

### Feedback through a container and a generic call

Extracting the item and inferring a type argument from a return annotation can both forward an
unresolved reference. Neither establishes that the result is `Never`.

```py
from typing import Callable, TypeVar
from ty_extensions._internal import TypeOf

T = TypeVar("T")

def call(f: Callable[[], T]) -> T:
    return f()

def cell() -> "list[TypeOf[read()]]":
    return [1]

def read() -> "TypeOf[cell()[0]] | TypeOf[call(other)]":
    return 1

def other() -> "TypeOf[read()]":
    return 1

cell()
read()
bad: str = 1  # error: [invalid-assignment]
reveal_type(read)  # revealed: def read() -> Unknown
```

### A supplied alternative reaches a generic caller

The upper bound of the recursive alternative depends on the return type of the same function. An
independent gradual return still has `object` as its upper bound.

```py
from typing import Callable, TypeVar
from typing_extensions import Never, assert_type
from ty_extensions import Top
from ty_extensions._internal import TypeOf, Unknown

T = TypeVar("T")

def call(fn: Callable[[], T]) -> T:
    return fn()

def f() -> "int | Top[TypeOf[call(f)]]":
    return 1

def other() -> Unknown:
    return 1

def g() -> "int | Top[TypeOf[call(other)]]":
    return 1

def stop() -> "Top[TypeOf[call(stop)]] | Never":
    raise RuntimeError

assert_type(f(), int)
assert_type(g(), object)
reveal_type(stop)  # revealed: def stop() -> Never
stop()
unreachable: str = 1
```

### An alias exposes a recursive reference

```toml
[environment]
python-version = "3.12"
```

```py
from typing import assert_type
from ty_extensions._internal import TypeOf, Unknown

type Identity[T] = T

def f() -> "Unknown | Identity[TypeOf[f()]]":
    return 1

assert_type(f(), Unknown)
reveal_type(f)  # revealed: def f() -> Unknown
```

The alias can also forward the requested upper bound of a recursive call. The written alternative
still supplies the return type.

```py
from typing import Callable, Never
from ty_extensions import Top

def call[T](fn: Callable[[], T]) -> T:
    return fn()

def numeric() -> "int | Identity[Top[TypeOf[call(numeric)]]]":
    return 1

def stop() -> "Identity[TypeOf[stop()]] | Never":
    raise RuntimeError

assert_type(numeric(), int)
reveal_type(stop)  # revealed: def stop() -> Never
stop()
unreachable: str = 1
```

### Bounds of different occurrences of the same reference

```py
from ty_extensions import Bottom, Top
from ty_extensions._internal import TypeOf

def f() -> "TypeOf[g()[0][0]]":
    return 1

def g() -> "tuple[list[TypeOf[f()]], list[Bottom[TypeOf[f()]]], list[Top[TypeOf[f()]]]]":
    raise RuntimeError

reveal_type(g())  # revealed: tuple[list[Unknown], list[Never], list[object]]
reveal_type(f())  # revealed: Unknown
bad: str = 1  # error: [invalid-assignment]
```

### An overload can supply the result of a generic call

The decorator keeps the signature. The last call specializes the return of the generic overload
before any preceding overload can use it. A chain of copies doesn't introduce new type arguments.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal, overload, assert_type
from ty_extensions._internal import TypeOf

def keep[T](f: T) -> T:
    return f

@overload
@keep
def f(x: Literal[0]) -> "TypeOf[f(1)]": ...
@overload
@keep
def f(x: Literal[1]) -> "TypeOf[f(2)]": ...
@overload
@keep
def f(x: Literal[2]) -> "TypeOf[f(3, int())]": ...
@overload
@keep
def f[T](x: Literal[3], value: T) -> list[T]: ...
def f(x, *args):
    raise RuntimeError

assert_type(f(0), list[int])
bad: bytes = f(0)  # error: [invalid-assignment]
assert_type(f(3, str()), list[str])
```

### Explicit Never in a constructed type

```py
from typing import Union
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def cell() -> "Union[list[TypeOf[read()]], list[Never]]":
    return []

def read() -> "TypeOf[cell()[0]]":
    raise RuntimeError

reveal_type(cell())  # revealed: list[Never]
read()
unreachable: str = 1
```

### A supplied empty element preceding a reference

Putting the supplied alternative first must give the same answer. Check the calls without requesting
either signature first.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def reversed_cell() -> "list[Never] | list[TypeOf[reversed_read()]]":
    return [1]  # error: [invalid-explicit-return]

def reversed_read() -> "TypeOf[reversed_cell()[0]]":
    raise RuntimeError

reversed_cell()
reversed_read()
unreachable_again: str = 1
```

### A supplied empty element in a group of alternatives

The other alternatives can include both an alias and a different kind of container.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never
from ty_extensions._internal import TypeOf

type Identity[T] = T

def cell() -> "dict[int, Never] | Identity[list[TypeOf[read()]]] | Identity[list[Never]]":
    return [1]  # error: [invalid-explicit-return]

def read() -> "TypeOf[cell()[0]]":
    raise RuntimeError

reveal_type(read)  # revealed: def read() -> Never
read()
unreachable: str = 1
```

### A projected empty alternative and an indirect copy

The second list's element depends on a union. Both dependencies reach the empty element of the first
list.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def cell() -> "list[Never] | list[TypeOf[read()]]":
    return [1]  # error: [invalid-explicit-return]

def read() -> "TypeOf[cell()[0]] | TypeOf[copy()]":
    raise RuntimeError

def copy() -> "TypeOf[read()]":
    raise RuntimeError

cell()
reveal_type(read)  # revealed: def read() -> Never
read()
unreachable: str = 1
```

### A bound of a closed loop of overloads

There is no information about the result of `f("")` or `f(b"")`. Applying a bound to their gradual
fallback still produces a static type.

```py
from typing import overload
from ty_extensions import Bottom, Top
from ty_extensions._internal import TypeOf

@overload
def f(x: int) -> "Top[TypeOf[f('')]]": ...
@overload
def f(x: None) -> "Bottom[TypeOf[f('')]]": ...
@overload
def f(x: str) -> "TypeOf[f(b'')]": ...
@overload
def f(x: bytes) -> "TypeOf[f('')]": ...
def f(x):
    raise RuntimeError

n: int = f(0)  # error: [invalid-assignment]
reveal_type(f(""))  # revealed: Unknown
reveal_type(f(0))  # revealed: object

def lower():
    reveal_type(f(None))  # revealed: Never

f(None)
bad: str = 1
```

### Materializing an intersection of recursive inputs

A static result of the intersection satisfies the `int` restriction. Applying a lower bound to the
result should retain that restriction. Neither function supplies an empty alternative.

```py
from ty_extensions import Bottom, Intersection, Top
from ty_extensions._internal import TypeOf

def a() -> "Bottom[TypeOf[b()]]":
    return 1

def b() -> "Intersection[Top[TypeOf[a()]], int]":
    return "wrong"  # error: [invalid-explicit-return]

a()
wrong: str = 1  # error: [invalid-assignment]
reveal_type(b())  # revealed: int
```

### Verifying an empty alternative through both bounds of a dependency

```py
from typing import overload
from typing_extensions import Never
from ty_extensions import Bottom, Intersection, Not, Top
from ty_extensions._internal import TypeOf

def read() -> "TypeOf[restrict()]":
    return ""  # error: [invalid-explicit-return]

def restrict() -> "Intersection[Not[str], Top[TypeOf[upper()]] | Bottom[TypeOf[upper()]]]":
    raise RuntimeError

@overload
def f(x: int) -> "TypeOf[f('')]": ...
@overload
def f(x: str) -> "Never | TypeOf[restrict()]": ...
def f(x):
    raise RuntimeError

def upper() -> "Top[TypeOf[f(0)]]":
    raise RuntimeError

def inspect():
    reveal_type(read())  # revealed: Never

read()
bad: str = 1
```

### A supplied empty alternative reaches a reader through restrictions

Check the reader before the overloaded functions. The restrictions preserve an empty input. Every
overload that the reader uses reaches the written `Never`.

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions import Intersection
from ty_extensions._internal import TypeOf

def read() -> "TypeOf[f(0)]":
    return b"wrong"  # error: [invalid-explicit-return]

@overload
def f(i: Literal[0]) -> "TypeOf[g(1)]": ...
@overload
def f(i: Literal[2]) -> "Intersection[int, TypeOf[g(3)]]": ...
@overload
def f(i: Literal[4]) -> "Intersection[int, TypeOf[g(5)]]": ...
def f(i):
    raise RuntimeError

@overload
def g(i: Literal[1]) -> "TypeOf[f(2)]": ...
@overload
def g(i: Literal[3]) -> "Intersection[int, TypeOf[f(4)]]": ...
@overload
def g(i: Literal[5]) -> "Never | TypeOf[f(0)]": ...
def g(i):
    raise RuntimeError

def use():
    read()
    bad: str = 1

def inspect():
    reveal_type(read())  # revealed: Never
```

### A different reader starts the cycle

Reentering a provisional signature can briefly hide the supplied element of the list. Every input to
`g` reaches that element even when `g` is the first query to run.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def cell() -> "list[Never] | list[TypeOf[base()]]":
    return [1]  # error: [invalid-explicit-return]

def base() -> "TypeOf[cell()[0]] | TypeOf[f()]":
    raise RuntimeError

def f() -> "TypeOf[f()] | TypeOf[g()] | TypeOf[h()]":
    raise RuntimeError

def g() -> "TypeOf[base()] | TypeOf[h()]":
    raise RuntimeError

def h() -> "TypeOf[base()] | TypeOf[f()]":
    raise RuntimeError

g()
bad: str = 1
```

### Indirect copies of an empty tuple element

The reference from `left` to the second element of `right` connects every cycle in the two tuples to
`Never`.

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def left() -> (
    "tuple[TypeOf[left()[0]] | TypeOf[right()[2]] | TypeOf[both()], TypeOf[left()[2]], TypeOf[right()[1]] | TypeOf[right()[2]]]"
):
    raise RuntimeError

def right() -> "tuple[TypeOf[left()[0]], TypeOf[right()[0]] | Never, TypeOf[left()[0]] | TypeOf[both()] | TypeOf[left()[2]]]":
    raise RuntimeError

def both() -> "TypeOf[right()[2]] | TypeOf[left()[0]]":
    raise RuntimeError

def get() -> "TypeOf[left()[0]]":
    return 1  # error: [invalid-explicit-return]

reveal_type(get)  # revealed: def get() -> Never
get()
bad: str = 1
```

### All positive inputs must have an answer

The empty alternative for `f(a=1)` supplies no information about the independent cycle through the
other two overloads.

```py
from typing import overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

@overload
def f(*, a) -> "Never | TypeOf[f(a=1)] | TypeOf[f(b=1)]": ...
@overload
def f(*, b) -> "TypeOf[f(c=1)]": ...
@overload
def f(*, c) -> "TypeOf[f(b=1)]": ...
def f(**kwargs):
    return 1

def read() -> "TypeOf[f(a=1)]":
    return 1

read()
bad: str = 1  # error: [invalid-assignment]
reveal_type(read())  # revealed: Unknown
```

### An empty alternative shared through a field and two overloads

Here every input can reach the supplied alternative. The call after the definitions must establish
non-return even if no one has asked for the type of either function first.

```py
from typing import overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def cell() -> "tuple[TypeOf[f(a=1)]]":
    raise RuntimeError

@overload
def f(*, a) -> "TypeOf[cell()[0]] | TypeOf[f(b=1)] | Never": ...
@overload
def f(*, b) -> "TypeOf[f(a=1)] | TypeOf[cell()[0]]": ...
def f(**kwargs):
    raise RuntimeError

def read() -> "TypeOf[f(b=1)]":
    return 1  # error: [invalid-explicit-return]

f(a=1)
unreachable: str = 1
```

### An empty list element alongside a late class

The property is used as a type. Its other input can still supply a class even after the first list
becomes available.

```py
from typing import Literal, overload
from typing_extensions import Never
from ty_extensions._internal import TypeOf

class C:
    @property
    def cls(self) -> "TypeOf[f(1)[0]]":
        return int

c = C()

@overload
def f(x: Literal[0]) -> "c.cls | TypeOf[f(0)]": ...
@overload
def f(x: Literal[1]) -> "list[Never] | list[TypeOf[f(2)]]": ...
@overload
def f(x: Literal[2]) -> "TypeOf[int]": ...
def f(x):
    raise RuntimeError

def read() -> "TypeOf[f(0)]":
    return b"bad"  # error: [invalid-explicit-return]

reveal_type(f(0))  # revealed: int
```

### A repeated copy of a field through an alias

```toml
[environment]
python-version = "3.12"
```

```py
from ty_extensions._internal import TypeOf

type Id[T] = T

def read() -> "TypeOf[pair()[0]]":
    return 1  # error: [invalid-explicit-return]

def pair() -> "tuple[TypeOf[pair()[1]] | Id[TypeOf[pair()[1]]], TypeOf[read()] | list[int]]":
    raise RuntimeError
```

### A class type constructed by an alias

When the argument arrives the alias constructs a different type.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import overload
from ty_extensions._internal import TypeOf

type Meta[T] = type[T]

@overload
def f(*, a) -> "Meta[TypeOf[f(b=1)]] | TypeOf[f(a=1)]": ...
@overload
def f(*, b) -> "TypeOf[f(c=1)]": ...
@overload
def f(*, c) -> int: ...
def f(**kwargs):
    raise RuntimeError

def read() -> "TypeOf[f(a=1)]":
    return 1  # error: [invalid-explicit-return]

reveal_type(f(a=1))  # revealed: type[int]
```

### Double negation of a pending field

```py
from ty_extensions import Not
from ty_extensions._internal import TypeOf

def cell() -> "tuple[Not[Not[TypeOf[cell()[0]]]] | int]":
    return ("wrong",)  # error: [invalid-explicit-return]

cell()
```

### An uncalled reader of a supplied field

```py
from typing import overload
from ty_extensions._internal import TypeOf

def pair() -> "tuple[TypeOf[pair()[1]], int | TypeOf[f(y=1)]]":
    raise RuntimeError

@overload
def f(*, x) -> "TypeOf[pair()[0]]": ...
@overload
def f(*, y) -> "TypeOf[f(x=1)]": ...
def f(**kwargs):
    raise RuntimeError

def read() -> "TypeOf[f(y=1)]":
    return b"bad"  # error: [invalid-explicit-return]
```

### Negating an intersection can introduce an inhabited alternative

The first operand of the union at `f(a=1)` includes `str` even if its recursive input is empty. The
written `Never` at a different position must leave that dependency open.

```py
from typing import overload
from typing_extensions import Never
from ty_extensions import Intersection, Not
from ty_extensions._internal import TypeOf

@overload
def f(*, c) -> "TypeOf[f(a=1)] | Never": ...
@overload
def f(*, a) -> "Not[Intersection[Not[TypeOf[g(d=1)]], Not[str]]] | TypeOf[g(b=1)]": ...
def f(**kwargs):
    raise RuntimeError

@overload
def g(*, b) -> "TypeOf[f(c=1)]": ...
@overload
def g(*, d) -> "TypeOf[f(a=1)]": ...
def g(**kwargs):
    raise RuntimeError

def read() -> "TypeOf[f(c=1)]":
    return b"bad"  # error: [invalid-explicit-return]

def use():
    read()
    bad: str = 1  # error: [invalid-assignment]

def see():
    reveal_type(read())  # revealed: str
```

### A negative occurrence and an independent empty field

The first field depends on the whole union, including its unresolved operand. A cycle through that
field cannot establish that its reader never returns. The last field can.

```py
from typing_extensions import Never
from ty_extensions import Not
from ty_extensions._internal import TypeOf as T

def series() -> "tuple[Not[T[series()[2]] | int], T[series()[0]], T[series()[1]], Never]":
    raise RuntimeError

def read() -> "T[series()[0]]":
    raise RuntimeError

def stop() -> "T[series()[3]]":
    raise RuntimeError

read()
reachable: str = 1  # error: [invalid-assignment]
reveal_type(stop)  # revealed: def stop() -> Never
stop()
unreachable: str = 1
```

### An alternative outside a negative occurrence

```py
from typing_extensions import Never
from ty_extensions import Not
from ty_extensions._internal import TypeOf

def fields() -> "tuple[Not[TypeOf[fields()[1]]] | None, TypeOf[fields()[2]], TypeOf[fields()[0]], Never]":
    return 1  # error: [invalid-explicit-return]

fields()

def stop() -> "TypeOf[fields()[3]]":
    return 1  # error: [invalid-explicit-return]

stop()
unreachable: str = 1
```

### A recursive input in a captured receiver

The method captures the list as its receiver. Both copies of the recursive input also occur in the
specialized method signature.

```py
from ty_extensions._internal import TypeOf

def callback() -> "TypeOf[[(callback(), callback())].append] | None":
    return 1  # error: [invalid-explicit-return]

s: str = callback()  # error: [invalid-assignment]
```

### A class method with a recursive type argument

```toml
[environment]
python-version = "3.12"
```

```py
from ty_extensions._internal import TypeOf

class Box[T]:
    def __init__(self, item: T) -> None: ...
    @classmethod
    def echo(cls, item: T) -> T:
        return item

def callback() -> "TypeOf[Box(callback()).echo] | None":
    return 1  # error: [invalid-explicit-return]

s: str = callback()  # error: [invalid-assignment]
```

### A recursive type guard and type form

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeGuard
from typing_extensions import TypeForm
from ty_extensions._internal import TypeOf

type Identity[T] = T

def guard(value: object) -> "TypeGuard[Identity[TypeOf[guard(0)]]]":
    return 1  # error: [invalid-explicit-return]

guard(0)

def form() -> "tuple[TypeForm[TypeOf[form()[1]]], TypeOf[form()[0]]]":
    return 1  # error: [invalid-explicit-return]

form()
```

### A temporary lower bound does not prove a subtype of Never

```py
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def fields() -> "tuple[Never, TypeOf[compare()], TypeOf[fields()[2]]]":
    raise RuntimeError

def compare() -> "TypeOf[fields()[0] == fields()[2]]":
    raise RuntimeError

reveal_type(compare)  # revealed: def compare() -> Never
compare()
unreachable: str = 1
```

### A filtered gradual input reaches a copy of the computed field

Accessing the second declaration first used to make the copy lose its restriction when the cycle
reached the widening limit. Both assignments must fail for the same reason.

```py
from ty_extensions._internal import TypeOf, Unknown

def pair() -> tuple["TypeOf[chain()[0]]", Unknown]:
    raise RuntimeError

def chain() -> tuple[
    "TypeOf[chain()[1] and 1]",
    "TypeOf[chain()[2] and 1]",
    "TypeOf[chain()[3] and 1]",
    "TypeOf[chain()[4] and 1]",
    "TypeOf[chain()[5] and 1]",
    "TypeOf[chain()[6] and 1]",
    "TypeOf[chain()[7] and 1]",
    "TypeOf[chain()[8] and 1]",
    "TypeOf[chain()[9] and 1]",
    "TypeOf[chain()[10] and 1]",
    "TypeOf[chain()[11] and 1]",
    "TypeOf[chain()[12] and 1]",
    "TypeOf[chain()[13] and 1]",
    "TypeOf[chain()[14] and 1]",
    "TypeOf[chain()[15] and 1]",
    "TypeOf[pair()[1] and 1]",
]:
    raise RuntimeError

chain()
x: str = pair()[0]  # error: [invalid-assignment]
y: str = chain()[0]  # error: [invalid-assignment]
reveal_type(pair()[0])  # revealed: (Unknown & ~AlwaysTruthy) | Literal[1]
```

### Testing a late nominal input

The first condition can take either branch. The second must use the truth method of the supplied
instance. It should give the same answer as applying the operations to that instance directly.

```py
from typing import Literal
from ty_extensions._internal import TypeOf

class Flag:
    def __bool__(self) -> Literal[False]:
        return False

def maybe() -> bool:
    return True

def fields() -> tuple[
    "TypeOf[1 if maybe() else fields()[1]]",
    "TypeOf[(fields()[2] and 3) or 2]",
    "TypeOf[fields()[3]]",
    Flag,
]:
    raise RuntimeError

x: str = fields()[0]  # error: [invalid-assignment]
reveal_type(fields()[0])  # revealed: Literal[1, 2]
```

### Finite arithmetic with more results than inputs

The calls can supply different integers. Every sum is positive, so the selected arm never returns.

```py
from typing import Literal
from typing_extensions import Never
from ty_extensions._internal import TypeOf

def fields() -> tuple[
    "TypeOf[fields()[1] + fields()[1]]",
    "TypeOf[fields()[2] + fields()[2]]",
    Literal[1, 2, 3],
]:
    raise RuntimeError

def die() -> Never:
    raise RuntimeError

def reader() -> "TypeOf[die() if fields()[0] else 0]":
    return 0  # error: [invalid-explicit-return]

def first():
    reader()
    unreachable: str = 1

reveal_type(fields()[0])  # revealed: Literal[4, 5, 6, 7, 8, 9, 10, 11, 12]
reveal_type(reader)  # revealed: def reader() -> Never
```

### A finite literal product can reach the ordinary union limit

```py
from typing import Literal
from ty_extensions._internal import TypeOf

def strings() -> tuple[
    "TypeOf[strings()[1] + strings()[1]]",
    "TypeOf[strings()[2] + strings()[2]]",
    "TypeOf[strings()[3] + strings()[3]]",
    Literal["a", "b", "c", "d"],
]:
    raise RuntimeError

reveal_type(strings()[0])  # revealed: str
```

### Repeated negated copies of a compound return

Negation can distribute a recursive union over the exclusions of a single intersection. Shortening
the nested type must preserve the reachability of the caller.

```py
from ty_extensions import Bottom, Not
from ty_extensions._internal import TypeOf

def f() -> "tuple[Not[TypeOf[f()]]] | tuple[Not[TypeOf[f()]], Not[TypeOf[f()]]]":
    raise RuntimeError

def g() -> "tuple[TypeOf[g()], Bottom[Not[TypeOf[g()]]]] | tuple[Bottom[Not[TypeOf[g()]]]]":
    raise RuntimeError

f()
g()
reachable: str = 1  # error: [invalid-assignment]
```

### A condition can use an independent answer before reading its other operand

Here `b` can already supply `int`. The condition can be false without evaluating `a`, and the result
on that path permits both outcomes of the condition on subsequent reads.

```py
from ty_extensions._internal import TypeOf

def a() -> "TypeOf[1 if b() and a() else 2]":
    return "bad"  # error: [invalid-explicit-return]

def b() -> "int | TypeOf[a()]":
    return 1

bad: str = a()  # error: [invalid-assignment]
reveal_type(a())  # revealed: Literal[1, 2]
```

### A materialized operand is still subject to its enclosing restriction

```py
from ty_extensions import Intersection, Top
from ty_extensions._internal import TypeOf

def a() -> "TypeOf[1 if b() else 2] | Intersection[int, Top[TypeOf[a()]]]":
    return "bad"  # error: [invalid-explicit-return]

def b() -> "TypeOf[a() or b()]":
    return 1

good: int = a()
reveal_type(a())  # revealed: int
```

### A positive self-reference adds no alternative to a pending decision

```py
from typing import Literal, overload
from ty_extensions._internal import TypeOf

@overload
def f(x: Literal[0]) -> "int | TypeOf[f(1)]": ...
@overload
def f(x: Literal[1]) -> "TypeOf[f(2)]": ...
@overload
def f(x: Literal[2]) -> "TypeOf[1 if f(1) else 2] | TypeOf[f(2)]": ...
def f(x):
    return 1

bad: str = f(0)  # error: [invalid-assignment]
reveal_type(f(0))  # revealed: int
```

### Chained comparisons on the results of calls with keyword arguments

Each comparison has to wait for the next field. Every path ultimately reads `None`.

```py
from ty_extensions._internal import TypeOf

def fields(
    *, x: int
) -> tuple[
    "TypeOf[None if fields(x=0)[1] is None else 1]",
    "TypeOf[None if fields(x=0)[2] is None else 1]",
    "TypeOf[None if fields(x=0)[3] is None else 1]",
    "TypeOf[None if fields(x=0)[4] is None else 1]",
    "TypeOf[None if fields(x=0)[5] is None else 1]",
    "TypeOf[None if fields(x=0)[6] is None else 1]",
    "TypeOf[None if fields(x=0)[7] is None else 1]",
    "TypeOf[None if fields(x=0)[8] is None else 1]",
    "TypeOf[None if fields(x=0)[9] is None else 1]",
    "TypeOf[None if fields(x=0)[10] is None else 1]",
    "TypeOf[None if fields(x=0)[11] is None else 1]",
    "TypeOf[None if fields(x=0)[12] is None else 1]",
    "TypeOf[None if fields(x=0)[13] is None else 1]",
    "TypeOf[None if fields(x=0)[14] is None else 1]",
    "TypeOf[None if fields(x=0)[15] is None else 1]",
    "TypeOf[None if fields(x=0)[16] is None else 1]",
    "TypeOf[None if fields(x=0)[17] is None else 1]",
    "TypeOf[None if fields(x=0)[18] is None else 1]",
    None,
]:
    raise RuntimeError

good: None = fields(x=0)[0]
if fields(x=0)[0] is not None:
    unreachable: str = 1
reveal_type(fields(x=0)[0])  # revealed: None
```

### A finite calculation can add several values to a recursive result

```py
from typing import Literal
from typing_extensions import assert_type
from ty_extensions._internal import TypeOf

def bits() -> "Literal[1] | TypeOf[bits() ^ 2] | TypeOf[7 if bits() else 6]":
    return "bad"  # error: [invalid-explicit-return]

assert_type(bits(), Literal[1, 3, 5, 7])

def fields() -> tuple["Literal[0] | TypeOf[(fields()[0] + 1) % 7]", "TypeOf[fields()[0]]"]:
    raise RuntimeError

assert_type(fields()[0], Literal[0, 1, 2, 3, 4, 5, 6])
```

### An increasing set of generated integers widens without losing another alternative

```py
from typing import Literal
from ty_extensions._internal import TypeOf, Unknown

def growing() -> "Literal[0, 1] | Unknown | TypeOf[2 * growing()] | TypeOf[2 * growing() + 1]":
    return 1

bad: str = growing()  # error: [invalid-assignment]
reveal_type(growing())  # revealed: int | Unknown
```

### Recursive calculations through a copy of the result

A calculation can read the same return through different functions. Its inferred literal set can
keep growing, even if the first input refers to the other function.

```py
from typing import Literal
from typing_extensions import assert_type
from ty_extensions._internal import TypeOf

def growing() -> "Literal[1, 2] | TypeOf[copy() ^ (growing() + 1)]":
    return 1

def copy() -> "TypeOf[growing()]":
    return 2

bad: str = growing()  # error: [invalid-assignment]
assert_type(growing(), int)
assert_type(copy(), int)

def bounded() -> "Literal[1, 2] | TypeOf[(other() ^ (bounded() + 1)) % 4]":
    return 1

def other() -> "TypeOf[bounded()]":
    return 2

assert_type(bounded(), Literal[0, 1, 2, 3])
assert_type(other(), Literal[0, 1, 2, 3])
```

### Large finite sets passed between two functions

Each function independently supplies one hundred possible integers. Copying the other function's
result introduces no further integers. In particular, both exclude `-1`.

```py
from typing import Literal
from ty_extensions import Intersection, Not
from ty_extensions._internal import TypeOf

def digit() -> Literal[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]:
    return 1

def tens() -> Literal[0, 10, 20, 30, 40, 50, 60, 70, 80, 90]:
    return 10

def first() -> "TypeOf[tens() + digit()] | TypeOf[second()]":
    return -1  # error: [invalid-explicit-return]

def second() -> "TypeOf[100 + tens() + digit()] | TypeOf[first()]":
    return 50

def outside() -> "Intersection[Literal[-1], Not[TypeOf[first()]]]":
    return -1

outside()
bad: str = 1  # error: [invalid-assignment]
```

## Dependencies of a cycle recovery query

### A tuple containing a class defined in the loop

Inspecting the tuple's structure during recovery should not require comparing its elements. Looking
up the metaclass of `C` at that point would introduce a new cycle through its bases.

```py
class C: ...

while (C, input()):  # error: [redundant-condition]
    # error: [invalid-base]
    # error: [not-subscriptable]
    class C("", C[int]):
        pass
```

### A specialized alias depends on the annotated function

The loop reads the alias before the function's return annotation has been resolved. Evaluating the
alias body for the first time during recovery can introduce a new cycle.

```toml
[environment]
python-version = "3.12"
```

```py
type Alias[T] = Result  # error: [cyclic-type-alias-definition]

active = bool()
while active:
    active: Alias[int] = 0

def read() -> Alias[int]:
    raise RuntimeError

Result = read()
```

### A specialized alias inside a constructed return

```toml
[environment]
python-version = "3.12"
```

```py
type Alias[T] = Result  # error: [invalid-type-form]

active = bool()
while active:
    active: Alias[int] = 0

def read() -> list[Alias[int]]:
    raise RuntimeError

Result = read
```
