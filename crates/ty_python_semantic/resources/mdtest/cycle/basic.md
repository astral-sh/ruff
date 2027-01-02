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

## Swapping two deeply nested types

Swapping the values adds a second alternative to each variable's type. Neither alternative gets
deeper, so their innermost element types stay distinct.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import assert_type

type Nest[T] = list[list[list[list[list[T] | bytes] | bytes] | bytes] | bytes]

def swap(ints: Nest[int], strs: Nest[str], again: bool):
    x, y = ints, strs
    while again:
        x, y = y, x
    assert_type(x, Nest[int] | Nest[str])
    assert_type(y, Nest[int] | Nest[str])
```

## Unpacking a value with a growing type argument

Each update wraps the boxed item in another callable. The first unpacked value remains a `Box`, and
the second remains a `bool`. If the loop never runs, the box still contains the original integer.

```toml
[environment]
python-version = "3.14"
```

```py
from collections.abc import Callable

class Box[T]:
    item: T
    next: tuple[Box[Callable[[], T]], bool]

def read(more: bool):
    value = Box[int]()
    while more:
        value, more = value.next
        reveal_type(more)  # revealed: bool
    value.missing  # error: [missing-attribute]
    value.item()  # error: [not-callable] "Object of type `int` is not callable"
```

## Repeatedly specializing a type alias object

The alias object retains its type arguments, so each specialization nests the previous one.

```toml
[environment]
python-version = "3.12"
```

```py
type Alias[T] = tuple[T]

def wrap(more: bool):
    value = Alias[int]
    while more:
        value = Alias[value]
    return value
```

## Looking up an inherited method through `super`

Each update wraps the receiver's type argument in a tuple. The `super` object also stores the
specialized class where method lookup starts. Widening preserves the `super` object.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import assert_never

class Base[T]:
    def grow(self) -> "Child[tuple[T]]":
        raise NotImplementedError

class Child[T](Base[T]): ...

def wrap(more: bool):
    value = super(Child, Child[int]())
    while more:
        value = super(Child, value.grow())
    if not isinstance(value, super):
        assert_never(value)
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

## A fixed set of literals in a loop

Whether we assign to `current` depends on its previous value. Each time we analyze the loop, the
assignment contributes the same literals, so we keep them all.

```py
from typing import Literal

Letter = Literal["a", "b", "c", "d", "e", "f", "g", "h"]

def first(items: list[Letter | None]) -> Letter | None:
    current: Letter | None = None
    for item in items:
        empty = current is None
        if empty and item is not None:
            current = item
    reveal_type(current)  # revealed: None | Literal["a", "b", "c", "d", "e", "f", "g", "h"]
    return current
```

If we count missing items until we find a pair of letters, only the set of possible counts grows. We
keep all 64 two-letter codes and widen just the count to `int`, even though the combined union
exceeds the usual width limit. We compare the codes with the type of `a + b` outside the loop.

```py
from typing import assert_type
from ty_extensions._internal import TypeOf

def first_or_count(items: list[tuple[Letter, Letter] | None], a: Letter, b: Letter):
    result = 0
    for item in items:
        if isinstance(result, int):
            result = item[0] + item[1] if item is not None else result + 1
    assert_type(result, int | TypeOf[a + b])
```

## Growing integer literals

Taking the remainder keeps the counter within five possible values, so we can retain them all.

```py
from typing import Literal

def wrap(steps: list[Literal[1, 2]]):
    value = 0
    for step in steps:
        value = (value + step) % 5
    reveal_type(value)  # revealed: Literal[0, 1, 2, 3, 4]
```

Each digit multiplies the number of possible values by ten. We widen to `int` before the union gets
so large that we fall back to `Unknown`.

```py
Digit = Literal[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]

def parse(digits: list[Digit]):
    value = 0
    for digit in digits:
        value = 10 * value + digit
    reveal_type(value)  # revealed: int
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

## Recursive function decorators

When checking whether we can instantiate `C`, ty looks at method decorators to find abstract
methods. This can start an inference cycle in the decorator itself if it refers back to the
decorated method. See <https://github.com/astral-sh/ty/issues/5228>.

### Returning a callable

The default argument refers back to the decorated method. We can still tell that the bound method
takes no arguments.

```py
class C:
    @lambda _: lambda self: lambda y=C.f: y
    def f(self): ...

reveal_type(C().f)  # revealed: () -> Divergent
C().f(1)  # error: [too-many-positional-arguments]
```

### Using a dictionary lookup as a decorator

`main.pyi`:

```pyi
import main

class C:
    @{0: [main.C.f]}.get
    def f(self): ...

reveal_type(C().f)  # revealed: list[Divergent] | None
```

### Widening a growing tuple

```py
class C:
    @lambda _: (*C.f, 1)
    def f(self): ...

reveal_type(C().f)  # revealed: tuple[Divergent, ...]
C.f = ()
```

## Excluding nodes handled by an AST visitor

The base of `DeferredBlock` depends on `Pending`, which itself excludes `DeferredBlock`. During
inference, ty can retain both `~stmt` and `~DeferredBlock`. By the time we check for an expression,
the hierarchy is known and `~stmt` also excludes `DeferredBlock`.

The 16 classes in `Handled` plus `ast.stmt` give us 17 exclusions. With more than 16 exclusions, ty
checks the whole group for classes that inherit from another excluded class.

```py
import ast
from collections.abc import Sequence
from typing import TypeAlias
from ty_extensions import Intersection, Not

class DeferredBlock(ast.stmt, Sequence["Pending"]): ...

Handled: TypeAlias = (
    ast.Name
    | ast.Constant
    | ast.Attribute
    | ast.Subscript
    | ast.List
    | ast.Tuple
    | ast.Set
    | ast.Dict
    | ast.Starred
    | ast.BinOp
    | ast.UnaryOp
    | ast.BoolOp
    | ast.Compare
    | ast.Call
    | ast.IfExp
    | DeferredBlock
)
Pending: TypeAlias = Intersection[ast.AST, Not[Handled], Not[ast.stmt]]

def visit(node: Pending):
    if not isinstance(node, ast.expr):
        reveal_type(node)  # revealed: AST & ~stmt & ~expr
```
