# Overloads

Reference: <https://typing.python.org/en/latest/spec/overload.html>

## `typing.overload`

The definition of `typing.overload` in typeshed is an identity function.

```py
from typing import Callable, overload

def foo(x: int) -> int:
    return x

reveal_type(foo)  # revealed: def foo(x: int) -> int
bar = overload(foo)
reveal_type(bar)  # revealed: def foo(x: int) -> int
```

## Functions

```py
from typing import Callable, overload

@overload
def add() -> None: ...
@overload
def add(x: int) -> int: ...
@overload
def add(x: int, y: int) -> int: ...
def add(x: int | None = None, y: int | None = None) -> int | None:
    return (x or 0) + (y or 0)

reveal_type(add)  # revealed: Overload[() -> None, (x: int) -> int, (x: int, y: int) -> int]
reveal_type(add())  # revealed: None
reveal_type(add(1))  # revealed: int
reveal_type(add(1, 2))  # revealed: int
```

## Local functions in a loop

A previous iteration can bind the same local function. An overloaded local function still sees the
overloads defined earlier in the loop body.

```py
from typing import overload

def outer(values: list[int]):
    for value in values:
        def plain() -> int:
            return value

        reveal_type(plain)  # revealed: def plain() -> int

        @overload
        def convert(x: int) -> int: ...
        @overload
        def convert(x: str) -> str: ...
        def convert(x: int | str) -> int | str:
            return x

        reveal_type(convert)  # revealed: Overload[(x: int) -> int, (x: str) -> str]
```

## Overriding

These scenarios are to verify that the overloaded and non-overloaded definitions are correctly
overridden by each other.

An overloaded function is overriding another overloaded function:

```py
from typing import overload

@overload
def foo() -> None: ...
@overload
def foo(x: int) -> int: ...
def foo(x: int | None = None) -> int | None:
    return x

reveal_type(foo)  # revealed: Overload[() -> None, (x: int) -> int]
reveal_type(foo())  # revealed: None
reveal_type(foo(1))  # revealed: int

@overload
def foo() -> None: ...
@overload
def foo(x: str) -> str: ...
def foo(x: str | None = None) -> str | None:
    return x

reveal_type(foo)  # revealed: Overload[() -> None, (x: str) -> str]
reveal_type(foo())  # revealed: None
reveal_type(foo(""))  # revealed: str
```

A non-overloaded function is overriding an overloaded function:

```py
def foo(x: int) -> int:
    return x

reveal_type(foo)  # revealed: def foo(x: int) -> int
```

An overloaded function is overriding a non-overloaded function:

```py
reveal_type(foo)  # revealed: def foo(x: int) -> int

@overload
def foo() -> None: ...
@overload
def foo(x: bytes) -> bytes: ...
def foo(x: bytes | None = None) -> bytes | None:
    return x

reveal_type(foo)  # revealed: Overload[() -> None, (x: bytes) -> bytes]
reveal_type(foo())  # revealed: None
reveal_type(foo(b""))  # revealed: bytes
```

## Methods

```py
from typing_extensions import Self, overload

class Foo1:
    @overload
    def method(self) -> None: ...
    @overload
    def method(self, x: int) -> int: ...
    def method(self, x: int | None = None) -> int | None:
        return x

foo1 = Foo1()
reveal_type(foo1.method)  # revealed: Overload[() -> None, (x: int) -> int]
reveal_type(foo1.method())  # revealed: None
reveal_type(foo1.method(1))  # revealed: int

class Foo2:
    @overload
    def method(self) -> None: ...
    @overload
    def method(self, x: str) -> str: ...
    def method(self, x: str | None = None) -> str | None:
        return x

foo2 = Foo2()
reveal_type(foo2.method)  # revealed: Overload[() -> None, (x: str) -> str]
reveal_type(foo2.method())  # revealed: None
reveal_type(foo2.method(""))  # revealed: str

class Foo3:
    @overload
    def takes_self_or_int(self: Self, x: Self) -> Self: ...
    @overload
    def takes_self_or_int(self: Self, x: int) -> int: ...
    def takes_self_or_int(self: Self, x: Self | int) -> Self | int:
        return x

foo3 = Foo3()
reveal_type(foo3.takes_self_or_int(foo3))  # revealed: Foo3
reveal_type(foo3.takes_self_or_int(1))  # revealed: int
```

## Cached classmethod implementations

An overloaded classmethod can cache its implementation with `lru_cache`. Each call uses the return
type of its matching overload.

```py
from functools import lru_cache
from typing import overload

class Cached:
    @overload
    @classmethod
    def identity(cls, value: int) -> int: ...
    @overload
    @classmethod
    def identity(cls, value: str) -> str: ...
    @classmethod
    @lru_cache
    def identity(cls, value: int | str) -> int | str:
        return value

reveal_type(Cached.identity(1))  # revealed: int
reveal_type(Cached.identity("value"))  # revealed: str
```

## Explicit receiver annotations

Binding a method filters overloads that explicitly annotate `self` with a type that cannot accept
the bound receiver. The `Child`-specific overload is therefore unavailable when accessing the method
through `Base`, but is retained for `Child`.

```py
from typing import overload

class Base:
    @overload
    def narrowed(self: "Base", x: int) -> int: ...
    @overload
    def narrowed(self: "Child", x: str) -> str: ...
    def narrowed(self, x: int | str) -> int | str:
        return x

class Child(Base): ...

reveal_type(Base().narrowed)  # revealed: bound method Base.narrowed(x: int) -> int
reveal_type(Child().narrowed)  # revealed: Overload[(x: int) -> int, (x: str) -> str]
```

## Aliases of methods with explicit receiver annotations

A class-level alias selects the same receiver-specific overload as the original method.

```py
from typing import overload

class Base:
    @overload
    def method(self: "IntReceiver") -> int: ...
    @overload
    def method(self: "StrReceiver") -> str: ...
    def method(self) -> int | str:
        raise NotImplementedError

    alias = method

class IntReceiver(Base): ...
class StrReceiver(Base): ...

reveal_type(IntReceiver().method())  # revealed: int
reveal_type(IntReceiver().alias())  # revealed: int
reveal_type(StrReceiver().method())  # revealed: str
reveal_type(StrReceiver().alias())  # revealed: str

wrong: int = StrReceiver().alias()  # error: [invalid-assignment]
Base().alias()  # error: [no-matching-overload]
```

## Aliases of methods with protocol receiver annotations

Protocol receiver annotations can distinguish synchronous and asynchronous implementations. Calling
an alias on an asynchronous receiver preserves the awaitable return type.

Regression test for <https://github.com/astral-sh/ty/issues/4715>.

```py
from collections.abc import Awaitable
from typing import Any, Literal, Protocol, overload

class SyncClient(Protocol):
    is_async: Literal[False]

class AsyncClient(Protocol):
    is_async: Literal[True]

class Commands:
    @overload
    def method(self: SyncClient) -> int: ...
    @overload
    def method(self: AsyncClient) -> Awaitable[int]: ...
    def method(self: Any) -> int | Awaitable[int]:
        raise NotImplementedError

    alias = method

class SyncCommands(Commands):
    is_async: Literal[False] = False

class AsyncCommands(Commands):
    is_async: Literal[True] = True

reveal_type(SyncCommands().method())  # revealed: int
reveal_type(SyncCommands().alias())  # revealed: int

async def use_async(client: AsyncCommands) -> None:
    reveal_type(client.method())  # revealed: Awaitable[int]
    reveal_type(client.alias())  # revealed: Awaitable[int]
    await client.method()  # ok
    await client.alias()  # ok
```

## Specialized generic receivers

An explicit receiver annotation can also select overloads based on a generic class specialization.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import overload

class Box[T]:
    # Use the class type parameter so specializations remain meaningful.
    x: T

    @overload
    def specialized(self: "Box[str]", x: str) -> str: ...
    @overload
    def specialized(self, x: int) -> int: ...
    def specialized(self, x: str | int) -> str | int:
        return x

reveal_type(Box[int]().specialized)  # revealed: bound method Box[int].specialized(x: int) -> int
reveal_type(Box[str]().specialized)  # revealed: Overload[(x: str) -> str, (x: int) -> int]
```

## Nominal receiver mismatches

`BaseForAny[Any]` has a dynamic type argument, but it is not necessarily an instance of its subclass
`ChildForAny`. Binding `g` must still remove the overload restricted to that subclass.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, Callable, overload

class BaseForAny[T]:
    value: T

    @overload
    def g(self: "ChildForAny") -> bytes: ...
    @overload
    def g(self) -> int: ...
    def g(self) -> bytes | int:
        return 1

class ChildForAny(BaseForAny[int]): ...

def accepts_bytes_callback(cb: Callable[[], bytes]) -> None: ...
def takes_base_any(base: BaseForAny[Any]) -> None:
    reveal_type(base.g)  # revealed: bound method BaseForAny[Any].g() -> int
    reveal_type(base.g())  # revealed: int
    accepts_bytes_callback(base.g)  # error: [invalid-argument-type]
```

## Overloads without a positional receiver

An overload without a positional receiver cannot be called as a bound method:

```py
from collections.abc import Callable
from typing import overload

class Mixed:
    @overload
    def method() -> str: ...
    @overload
    def method(self) -> int: ...
    def method(self: object = None) -> int | str:
        return 1

reveal_type(Mixed().method())  # revealed: int

valid: Callable[[], int] = Mixed().method
invalid: Callable[[], str] = Mixed().method  # error: [invalid-assignment]
```

## No matching explicit receiver

When none of the explicitly annotated receivers accept the bound object, no overload is exposed.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, overload

class BaseWithNoMatchingReceiver[T]:
    value: T

    @overload
    def g(self: "BaseWithNoMatchingReceiver[bytes]") -> bytes: ...
    @overload
    def g(self: "BaseWithNoMatchingReceiver[str]") -> str: ...
    def g(self) -> str | bytes:
        return ""

def takes_str_callback(cb: Callable[[], str]) -> None: ...
def no_matching_receiver(y: BaseWithNoMatchingReceiver[int]) -> None:
    reveal_type(y.g)  # revealed: Overload[]
    takes_str_callback(y.g)  # error: [invalid-argument-type]
```

## Union receivers

A receiver specialized with a union is not specifically a `Reader[int]` or a `Reader[str]`, so
neither restricted overload is exposed.

```py
from typing import Generic, TypeVar, overload

T_co = TypeVar("T_co", covariant=True)

class Reader(Generic[T_co]):
    @overload
    def get(self: "Reader[int]", default: int) -> int: ...
    @overload
    def get(self: "Reader[str]", default: str) -> str: ...
    def get(self, default: object) -> object:
        return default

def union_receiver(reader: Reader[int | str]):
    reveal_type(reader.get)  # revealed: Overload[]
```

## Method type variables inferred from `self`

Binding a method whose explicit receiver introduces a method type variable should infer that
variable from the concrete receiver and apply it to the remainder of the signature.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, Callable, overload

class ReceiverGeneric[T]:
    value: T

    @overload
    def method[S](self: "ReceiverGeneric[S]", value: S) -> S: ...
    @overload
    def method(self, value: bytes) -> bytes: ...
    def method(self, value: object) -> object:
        return value

    def single[S, U](self: "ReceiverGeneric[S]", value: U) -> tuple[S, U]:
        return self.value, value

reveal_type(ReceiverGeneric[str]().method)  # revealed: Overload[(value: str) -> str, (value: bytes) -> bytes]

def takes_callable(fn: Callable[..., Any]) -> None: ...
def use_generic_receiver[T](value: ReceiverGeneric[T]) -> None:
    # revealed: Overload[(value: T@use_generic_receiver) -> T@use_generic_receiver, (value: bytes) -> bytes]
    reveal_type(value.method)
    takes_callable(value.method)
```

Non-overloaded methods should also specialize receiver-determined type variables while preserving
other type variables for argument inference.

```py
# revealed: bound method ReceiverGeneric[str].single[U](value: U) -> tuple[str, U]
reveal_type(ReceiverGeneric[str]().single)
reveal_type(ReceiverGeneric[str]().single(1))  # revealed: tuple[str, Literal[1]]
```

Type aliases in the receiver, return type, or another parameter must not conceal a method type
variable determined by the receiver.

```py
type ReceiverAlias[T] = ReceiverGeneric[T]
type ValueAlias[T] = T

class AliasedReceiver[T](ReceiverGeneric[T]):
    def aliased_return[S](self: ReceiverAlias[S]) -> tuple[ValueAlias[S]]:
        return (self.value,)

    def aliased_argument[S](self: ReceiverGeneric[S], value: ValueAlias[S]) -> None: ...

value = AliasedReceiver[str]()

# revealed: bound method AliasedReceiver[str].aliased_return() -> tuple[ValueAlias[str]]
reveal_type(value.aliased_return)

# revealed: bound method AliasedReceiver[str].aliased_argument(value: ValueAlias[str]) -> None
reveal_type(value.aliased_argument)
# error: [invalid-argument-type] "Expected `ValueAlias[str]`, found `Literal[1]`"
value.aliased_argument(1)
```

## Method type variables used only in the receiver

A method type variable that appears only in the receiver does not affect argument inference or the
return type, so binding the method does not need to specialize it.

```toml
[environment]
python-version = "3.12"
```

```py
class Factory:
    @classmethod
    def describe[Receiver](cls: type[Receiver], value: int) -> str:
        return str(value)

# revealed: bound method <class 'Factory'>.describe[Receiver](value: int) -> str
reveal_type(Factory.describe)
reveal_type(Factory.describe(1))  # revealed: str
```

## Constrained method type variables inferred from `self`

Matching a receiver against a value-constrained method type variable must reject values outside that
variable's constraints. A subclass of an allowed value must be promoted to the declared constraint
rather than appearing as the specialized return type.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, Generic, TypeVar, overload

BoxT = TypeVar("BoxT", covariant=True)
Constrained = TypeVar("Constrained", str, bytes)

class ConstrainedReceiverBox(Generic[BoxT]):
    @overload
    def method(self: "ConstrainedReceiverBox[Constrained]", value: Constrained) -> Constrained: ...
    @overload
    def method(self: "ConstrainedReceiverBox[Constrained]", value: Constrained, repeat: int = ...) -> Constrained: ...
    def method(self, value: str | bytes, repeat: int = 1) -> str | bytes:
        return value

invalid_receiver = ConstrainedReceiverBox[int]()
invalid_method = invalid_receiver.method
reveal_type(invalid_method)  # revealed: Overload[]

# error: [no-matching-overload]
reveal_type(invalid_method(1))  # revealed: Unknown

# error: [invalid-assignment]
invalid_callback: Callable[[int], int] = invalid_method

class SubStr(str): ...

subclass_receiver = ConstrainedReceiverBox[SubStr]()
reveal_type(subclass_receiver.method(SubStr()))  # revealed: str
promoted_callback: Callable[[SubStr], str] = subclass_receiver.method
```

## Disjunctive generic receivers

A receiver may satisfy both sides of a union without constraining both sides' type variables on the
same path. In particular, matching `Left[int]` leaves the `Right` type variable available to
specialize from the method arguments.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, overload

class Left[T]:
    left: T

class Right[T]:
    right: T

class BaseWithDisjunctiveReceiver:
    @overload
    def method[S, U](self: "Left[S] | Right[U]", first: S, second: U) -> tuple[S, U]: ...
    @overload
    def method(self, first: bytes, second: bytes) -> tuple[bytes, bytes]: ...
    def method(self, first: object, second: object) -> tuple[object, object]:
        return first, second

class Both(BaseWithDisjunctiveReceiver, Left[int], Right[str]): ...

receiver = Both()
receiver.method(1, b"value")
valid_callback: Callable[[int, bytes], tuple[int, bytes]] = receiver.method
```

## Receiver type variables alongside variadic type parameters

A method's `ParamSpec` or `TypeVarTuple` must not prevent an ordinary type variable from being
specialized by its receiver. The variadic parameters remain available for argument inference;
neither method can be converted into a callback with a return type incompatible with the receiver.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, overload

class VariadicReceiverBox[T]:
    value: T

    @overload
    def with_paramspec[**P, S](self: "VariadicReceiverBox[S]", callback: Callable[P, object]) -> S: ...
    @overload
    def with_paramspec(self, callback: bytes) -> bytes: ...
    def with_paramspec(self, callback: object) -> object:
        return callback

    @overload
    def with_typevartuple[*Ts, S](self: "VariadicReceiverBox[S]", first: int, *values: *Ts) -> S: ...
    @overload
    def with_typevartuple(self, first: bytes) -> bytes: ...
    def with_typevartuple(self, first: object, *values: object) -> object:
        return first

def accepts_int(value: int) -> object:
    return value

receiver = VariadicReceiverBox[str]()

# revealed: Overload[[**P](callback: (**P) -> object) -> str, (callback: bytes) -> bytes]
reveal_type(receiver.with_paramspec)
reveal_type(receiver.with_paramspec(accepts_int))  # revealed: str

# error: [invalid-assignment]
bad_paramspec_callback: Callable[[Callable[[int], object]], int] = receiver.with_paramspec

reveal_type(receiver.with_typevartuple(1, b"value"))  # revealed: str
typevartuple_callback: Callable[[int, bytes], str] = receiver.with_typevartuple

# error: [invalid-assignment]
bad_typevartuple_callback: Callable[[int, bytes], int] = receiver.with_typevartuple
```

## Structural protocol receivers

Checking a generic protocol receiver requires solving all uses of its type variable together. Here
`get()` would require `int` to be assignable to `T`, while `put()` would require `T` to be
assignable to `str`, so no `T` can satisfy `ProtocolSelf[T]`.

```py
from typing import Callable, Protocol, TypeVar, overload

ProtocolSelfT = TypeVar("ProtocolSelfT")

class ProtocolSelf(Protocol[ProtocolSelfT]):
    def get(self) -> ProtocolSelfT: ...
    def put(self, x: ProtocolSelfT) -> None: ...

class BaseWithProtocolSelf:
    @overload
    def method(self: ProtocolSelf[ProtocolSelfT]) -> ProtocolSelfT: ...
    @overload
    def method(self) -> bytes: ...
    def method(self) -> object:
        return b""

class ProtocolSelfImplementation(BaseWithProtocolSelf):
    def get(self) -> int:
        return 1

    def put(self, x: str) -> None: ...

reveal_type(ProtocolSelfImplementation().method)  # revealed: bound method ProtocolSelfImplementation.method() -> bytes

good_protocol_receiver: Callable[[], bytes] = ProtocolSelfImplementation().method
bad_protocol_receiver: Callable[[], int] = ProtocolSelfImplementation().method  # error: [invalid-assignment]
```

## One-sided constraints from protocol receivers

An explicit protocol receiver can constrain a method type variable without determining an exact
specialization. Keep that type variable generic so that compatible callbacks remain valid while the
receiver constraint rejects incompatible ones.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, Protocol, overload

class Producer[T](Protocol):
    def get(self) -> T: ...

class BaseWithProducer:
    @overload
    def method[S](self: Producer[S], value: S) -> S: ...
    @overload
    def method(self, value: bytes) -> bytes: ...
    def method(self, value: object) -> object:
        return value

class ProducerImplementation(BaseWithProducer):
    def get(self) -> str:
        return ""

# `Producer` is covariant, so binding records `str <: S` without specializing `S` to `str`.
reveal_type(ProducerImplementation().method)  # revealed: Overload[[S](value: S) -> S, (value: bytes) -> bytes]
# `S = object` satisfies the receiver constraint.
producer_callback: Callable[[object], object] = ProducerImplementation().method
# `S = int` violates the receiver constraint, and the `bytes` overload is also incompatible.
bad_producer_callback: Callable[[int], int] = ProducerImplementation().method  # error: [invalid-assignment]
# The argument adds `Literal[1] <: S`, so the combined lower bound is `str | Literal[1]`.
reveal_type(ProducerImplementation().method(1))  # revealed: str | Literal[1]
```

## Constructor

```py
from typing import overload

class Foo:
    @overload
    def __init__(self) -> None: ...
    @overload
    def __init__(self, x: int) -> None: ...
    def __init__(self, x: int | None = None) -> None:
        self.x = x

foo = Foo()
reveal_type(foo)  # revealed: Foo
reveal_type(foo.x)  # revealed: int | None

foo1 = Foo(1)
reveal_type(foo1)  # revealed: Foo
reveal_type(foo1.x)  # revealed: int | None
```

## Version specific

Function definitions can vary between multiple Python versions.

### Overload and non-overload (3.9)

Here, the same function is overloaded in one version and not in another.

```toml
[environment]
python-version = "3.9"
```

```py
from __future__ import annotations

import sys
from typing import overload

if sys.version_info < (3, 10):
    def func(x: int) -> int:
        return x

elif sys.version_info <= (3, 12):
    @overload
    def func() -> None: ...
    @overload
    def func(x: int) -> int: ...
    def func(x: int | None = None) -> int | None:
        return x

reveal_type(func)  # revealed: def func(x: int) -> int
func()  # error: [missing-argument]
```

### Overload and non-overload (3.10)

```toml
[environment]
python-version = "3.10"
```

```py
import sys
from typing import overload

if sys.version_info < (3, 10):
    def func(x: int) -> int:
        return x

elif sys.version_info <= (3, 12):
    @overload
    def func() -> None: ...
    @overload
    def func(x: int) -> int: ...
    def func(x: int | None = None) -> int | None:
        return x

reveal_type(func)  # revealed: Overload[() -> None, (x: int) -> int]
reveal_type(func())  # revealed: None
reveal_type(func(1))  # revealed: int
```

### Some overloads are version specific (3.9)

```toml
[environment]
python-version = "3.9"
```

`overloaded.pyi`:

```pyi
import sys
from typing import overload

if sys.version_info >= (3, 10):
    @overload
    def func() -> None: ...

@overload
def func(x: int) -> int: ...
@overload
def func(x: str) -> str: ...
```

`main.py`:

```py
from overloaded import func

reveal_type(func)  # revealed: Overload[(x: int) -> int, (x: str) -> str]
func()  # error: [no-matching-overload]
reveal_type(func(1))  # revealed: int
reveal_type(func(""))  # revealed: str
```

### Some overloads are version specific (3.10)

```toml
[environment]
python-version = "3.10"
```

`overloaded.pyi`:

```pyi
import sys
from typing import overload

@overload
def func() -> None: ...

if sys.version_info >= (3, 10):
    @overload
    def func(x: int) -> int: ...

@overload
def func(x: str) -> str: ...
```

`main.py`:

```py
from overloaded import func

reveal_type(func)  # revealed: Overload[() -> None, (x: int) -> int, (x: str) -> str]
reveal_type(func())  # revealed: None
reveal_type(func(1))  # revealed: int
reveal_type(func(""))  # revealed: str
```

## Generic

```toml
[environment]
python-version = "3.12"
```

For an overloaded generic function, it's not necessary for all overloads to be generic.

```py
from typing import overload

@overload
def func() -> None: ...
@overload
def func[T](x: T) -> T: ...
def func[T](x: T | None = None) -> T | None:
    return x

reveal_type(func)  # revealed: Overload[() -> None, [T](x: T) -> T]
reveal_type(func())  # revealed: None
reveal_type(func(1))  # revealed: Literal[1]
reveal_type(func(""))  # revealed: Literal[""]
```

## Invalid

### At least two overloads

At least two `@overload`-decorated definitions must be present.

```py
from typing import overload

@overload
# snapshot: single-overload
def func(x: int) -> int: ...
def func(x: int | str) -> int | str:
    return x
```

```snapshot
warning[single-overload]: Overloaded function `func` requires at least two overloads
 --> src/mdtest_snippet.py:5:5
  |
3 | @overload
  | ---------
4 | # snapshot: single-overload
5 | def func(x: int) -> int: ...
  |     ^^^^ Only one overload defined here
```

```pyi
from typing import overload

@overload
# snapshot: single-overload
def func(x: int) -> int: ...
```

```snapshot
warning[single-overload]: Overloaded function `func` requires at least two overloads
 --> src/mdtest_snippet.pyi:5:5
  |
3 | @overload
  | ---------
4 | # snapshot: single-overload
5 | def func(x: int) -> int: ...
  |     ^^^^ Only one overload defined here
```

### Overload without an implementation

#### Regular modules

In regular modules, a series of `@overload`-decorated definitions must be followed by exactly one
non-`@overload`-decorated definition (for the same function/method).

```py
from typing import overload

@overload
# snapshot: missing-overload-implementation
def func(x: int) -> int: ...
@overload
def func(x: str) -> str: ...

class Foo:
    @overload
    # snapshot: missing-overload-implementation
    def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...
```

```snapshot
error[missing-overload-implementation]: Overloads for function `func` must be followed by a non-`@overload`-decorated implementation function
 --> src/mdtest_snippet.py:5:5
  |
5 | def func(x: int) -> int: ...
  |     ^^^^
info: Attempting to call `func` will raise `NotImplementedError` at runtime
info: Overloaded functions without implementations are only permitted:
info:  - in stub files
info:  - in `if TYPE_CHECKING` blocks
info:  - as methods on protocol classes
info:  - or as `@abstractmethod`-decorated methods on abstract classes
info: See https://docs.python.org/3/library/typing.html#typing.overload for more details


error[missing-overload-implementation]: Overloads for function `method` must be followed by a non-`@overload`-decorated implementation function
  --> src/mdtest_snippet.py:12:9
   |
12 |     def method(self, x: int) -> int: ...
   |         ^^^^^^
info: Attempting to call `method` will raise `NotImplementedError` at runtime
info: Overloaded functions without implementations are only permitted:
info:  - in stub files
info:  - in `if TYPE_CHECKING` blocks
info:  - as methods on protocol classes
info:  - or as `@abstractmethod`-decorated methods on abstract classes
info: See https://docs.python.org/3/library/typing.html#typing.overload for more details
```

#### Stub files

Overload definitions within stub files are exempt from this check.

```pyi
from typing import overload

@overload
def func(x: int) -> int: ...
@overload
def func(x: str) -> str: ...
```

#### Protocols

Overload definitions within protocols are exempt from this check.

```py
from typing import Protocol, overload

class Foo(Protocol):
    @overload
    def f(self, x: int) -> int: ...
    @overload
    def f(self, x: str) -> str: ...
```

#### Abstract methods

Overload definitions within abstract base classes are exempt from this check.

```py
from abc import ABC, abstractmethod
from typing import overload

class AbstractFoo(ABC):
    @overload
    @abstractmethod
    def f(self, x: int) -> int: ...
    @overload
    @abstractmethod
    def f(self, x: str) -> str: ...
```

Using the `@abstractmethod` decorator requires that the class's metaclass is `ABCMeta` or is derived
from it.

```py
from abc import ABCMeta

class CustomAbstractMetaclass(ABCMeta): ...

class Fine(metaclass=CustomAbstractMetaclass):
    @overload
    @abstractmethod
    def f(self, x: int) -> int: ...
    @overload
    @abstractmethod
    def f(self, x: str) -> str: ...

class Foo:
    @overload
    @abstractmethod
    # error: [missing-overload-implementation]
    def f(self, x: int) -> int: ...
    @overload
    @abstractmethod
    def f(self, x: str) -> str: ...
```

And, the `@abstractmethod` decorator must be present on all the `@overload`-ed methods.

```py
class PartialFoo1(ABC):
    @overload
    @abstractmethod
    # error: [missing-overload-implementation]
    def f(self, x: int) -> int: ...
    @overload
    def f(self, x: str) -> str: ...

class PartialFoo(ABC):
    @overload
    # error: [missing-overload-implementation]
    def f(self, x: int) -> int: ...
    @overload
    @abstractmethod
    def f(self, x: str) -> str: ...
```

#### `TYPE_CHECKING` blocks

As in other areas of ty, we treat `TYPE_CHECKING` blocks the same as "inline stub files", so we
permit overloaded functions to exist without an implementation if all overloads are defined inside
an `if TYPE_CHECKING` block:

```py
from typing import overload, TYPE_CHECKING

if TYPE_CHECKING:
    @overload
    def a() -> str: ...
    @overload
    def a(x: int) -> int: ...

    class F:
        @overload
        def method(self) -> None: ...
        @overload
        def method(self, x: int) -> int: ...

class G:
    if TYPE_CHECKING:
        @overload
        def method(self) -> None: ...
        @overload
        def method(self, x: int) -> int: ...

if TYPE_CHECKING:
    @overload
    def b() -> str: ...

if TYPE_CHECKING:
    @overload
    def b(x: int) -> int: ...

if TYPE_CHECKING:
    import sys

    if sys.platform == "win32":
        pass
    else:
        @overload
        def d() -> bytes: ...
        @overload
        def d(x: int) -> int: ...

if TYPE_CHECKING:
    @overload
    # not all overloads are in a `TYPE_CHECKING` block, so this is an error
    def c() -> None: ...  # error: [missing-overload-implementation]

@overload
def c(x: int) -> int: ...
```

### `@overload`-decorated functions with non-stub bodies

If an `@overload`-decorated function has a non-trivial body, it likely indicates a misunderstanding
on the part of the user. We emit a warning-level diagnostic to alert them of this.

`...`, `pass` and docstrings are all fine:

```py
from typing import overload

@overload
def x(y: int) -> int: ...
@overload
def x(y: str) -> str:
    """Docstring"""

@overload
def x(y: bytes) -> bytes:
    pass

@overload
def x(y: memoryview) -> memoryview:
    """More docs"""
    pass
    ...

def x(y):
    return y
```

Anything else, however, will trigger the lint:

```py
@overload
def foo(x: int) -> int:
    return x  # snapshot: useless-overload-body

@overload
def foo(x: str) -> None:
    """Docstring"""
    pass
    print("oh no, a string")  # snapshot: useless-overload-body

def foo(x):
    return x
```

```snapshot
warning[useless-overload-body]: Useless body for `@overload`-decorated function `foo`
  --> src/mdtest_snippet.py:23:5
   |
23 |     return x  # snapshot: useless-overload-body
   |     ^^^^^^^^ This statement will never be executed
info: `@overload`-decorated functions are solely for type checkers and must be overwritten at runtime by a non-`@overload`-decorated implementation
help: Consider replacing this function body with `...` or `pass`


warning[useless-overload-body]: Useless body for `@overload`-decorated function `foo`
  --> src/mdtest_snippet.py:29:5
   |
29 |     print("oh no, a string")  # snapshot: useless-overload-body
   |     ^^^^^^^^^^^^^^^^^^^^^^^^ This statement will never be executed
info: `@overload`-decorated functions are solely for type checkers and must be overwritten at runtime by a non-`@overload`-decorated implementation
help: Consider replacing this function body with `...` or `pass`
```

### Implementation consistency

The implementation must accept every argument accepted by each overload, and each overload return
type must be assignable to the implementation return type. This check covers non-generic signatures
and instance methods on generic classes whose only method type variable is an implicit `Self` used
solely for the receiver.

```py
from typing import overload

@overload
def return_type(x: int) -> int: ...
@overload
# error: [inconsistent-overload-implementation] "Overload return type is not assignable to implementation return type"
def return_type(x: str) -> str: ...
def return_type(x: int | str) -> int:
    return 1

@overload
def parameter_type(x: int) -> int: ...
@overload
# error: [inconsistent-overload-implementation] "Implementation does not accept all arguments of this overload"
def parameter_type(x: str) -> str: ...
def parameter_type(x: int) -> int | str:
    return 1
```

An inconsistent implementation does not disable a consistently applied method decorator. Calls still
use the overload signatures.

```py
class StaticMethod:
    @overload
    @staticmethod
    # error: [inconsistent-overload-implementation] "Implementation does not accept all arguments of this overload"
    def method(x: int) -> int: ...
    @overload
    @staticmethod
    def method(x: str) -> int: ...
    @staticmethod
    def method(x: str) -> int:
        return 0

reveal_type(StaticMethod().method(1))  # revealed: int
```

Generic overloads are left to the full implementation-consistency check.

```py
from typing import TypeVar, overload

T = TypeVar("T")

@overload
def generic_parameter_type(x: T) -> T: ...
@overload
def generic_parameter_type(x: str) -> str: ...
def generic_parameter_type(x: int) -> int | str:
    return x
```

A method that refers to a type variable from its enclosing class is not itself generic. In
particular, overload consistency must still account for keyword names that may be included in an
enclosing `ParamSpec`:

```py
from typing import Generic, ParamSpec, overload

P = ParamSpec("P")

class Task(Generic[P]):
    @overload
    # error: [inconsistent-overload-implementation] "Implementation does not accept all arguments of this overload"
    def submit(self: "Task[P]", *args: P.args, **kwargs: P.kwargs) -> int: ...
    @overload
    def submit(self: "Task[P]", value: int) -> int: ...
    def submit(
        self: "Task[P]",
        *args: object,
        return_state: bool = False,
        **kwargs: object,
    ) -> int:
        return 1
```

### Implementation consistency with an enclosing bounded type variable

An overload can refer to a type variable declared by its enclosing function. The implementation must
accept every specialization allowed by that variable's bound.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import overload

def outer[T: int](value: T) -> None:
    @overload
    def inner(value: T) -> None: ...
    @overload
    def inner(value: str) -> None: ...
    def inner(value: int | str) -> None: ...
```

The same applies to legacy type variables:

```py
from typing import TypeVar, overload

T = TypeVar("T", bound=int)

def outer_legacy(value: T) -> None:
    @overload
    def inner(value: T) -> None: ...
    @overload
    def inner(value: str) -> None: ...
    def inner(value: int | str) -> None: ...
```

### Decorated implementation consistency

Decorators on an overload implementation apply only to the implementation signature. The decorated
signature is checked against the overloads, while callers continue to see only the overloads.

```py
from typing import Callable, overload

def widen_return(func: Callable[[int | str], int]) -> Callable[[int | str], int | str]:
    raise NotImplementedError

@overload
def widened(x: int, /) -> int: ...
@overload
def widened(x: str, /) -> str: ...
@widen_return
def widened(x: int | str) -> int:
    return 1

reveal_type(widened)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
reveal_type(widened(1))  # revealed: int
reveal_type(widened("one"))  # revealed: str

def narrow_parameter(func: Callable[[int | str], int | str]) -> Callable[[int], int | str]:
    raise NotImplementedError

@overload
def narrowed(x: int, /) -> int: ...
@overload
# error: [inconsistent-overload-implementation] "Implementation does not accept all arguments of this overload"
def narrowed(x: str, /) -> str: ...
@narrow_parameter
def narrowed(x: int | str) -> int | str:
    return x

reveal_type(narrowed)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
reveal_type(narrowed(1))  # revealed: int
reveal_type(narrowed("one"))  # revealed: str
```

### Decorated overload consistency

Decorators on individual overloads transform those overload signatures before implementation
consistency is checked. The transformed signatures remain visible to callers.

```py
from typing import Callable, overload

def decorate_overload(func: Callable[..., object]) -> Callable[[int], int]:
    raise NotImplementedError

def decorate_implementation(func: Callable[..., object]) -> Callable[[int | str], int | str]:
    raise NotImplementedError

@overload
@decorate_overload
def decorated() -> None: ...
@overload
def decorated(x: str, /) -> str: ...
@decorate_implementation
def decorated(y: bytes, z: bytes) -> bytes:
    raise NotImplementedError

reveal_type(decorated)  # revealed: Overload[(int, /) -> int, (x: str, /) -> str]
reveal_type(decorated(1))  # revealed: int
reveal_type(decorated("one"))  # revealed: str
```

### Untyped decorators on individual overloads

An untyped decorator in the middle of a chain of overloads obscures only the decorated signature.

```py
from typing import overload

def untyped(func):
    return func

@overload
def f(x: int) -> int: ...
@overload
@untyped  # error: [dynamic-function-decorator-return]
def f(x: str) -> str: ...
@overload
def f(x: bytes) -> bytes: ...
def f(x: object) -> object:
    return x

reveal_type(f)  # revealed: Overload[(x: int) -> int, (...) -> Unknown, (x: bytes) -> bytes]
```

Note that according to the
[overload resolution protocol](https://typing.python.org/en/latest/spec/overload.html#step-5), this
means that later overloads will be "shadowed" by that gradual "catch-all" overload, so `f(b"")` also
results in `Unknown`, even though the `bytes` overload is preserved in the chain (see above).

```py
reveal_type(f(1))  # revealed: int
reveal_type(f("one"))  # revealed: Unknown
reveal_type(f(b""))  # revealed: Unknown
f(extra=True)  # ok
```

We currently implement the same behavior when the inferred type of the decorated overload is a union
of `Unknown` and the original function type. In the future, we might want to infer a union of two
overload sets instead.

```py
from typing import TypeVar

T = TypeVar("T")

def typed(func: T) -> T:
    return func

def flag() -> bool:
    return True

if flag():
    decorate = typed
else:
    decorate = untyped

@overload
def g(x: int) -> int: ...
@overload
@decorate
def g(x: str) -> str: ...
@overload
def g(x: bytes) -> bytes: ...
def g(x: object) -> object:
    return x

reveal_type(g)  # revealed: Overload[(x: int) -> int, (...) -> Unknown, (x: bytes) -> bytes]
```

### Decorated overloads with `Concatenate`

Each decorated overload applies its decorator to its own signature, without including any preceding
overloads in the decorator call.

```py
from collections.abc import Callable
from typing import Any, Concatenate, ParamSpec, TypeVar, overload

P = ParamSpec("P")
A = TypeVar("A")
R = TypeVar("R")

def curry1(func: Callable[Concatenate[A, P], R]) -> Callable[[A], Callable[P, R]]:
    raise NotImplementedError

@curry1
@overload
def starmap(mapper: Callable[[int, int], int], parser: int) -> int: ...
@curry1
@overload
def starmap(mapper: Callable[[str, str, str], str], parser: str) -> str: ...
@curry1
def starmap(mapper: Callable[..., Any], parser: Any) -> Any:
    raise NotImplementedError

def add(x: int, y: int) -> int:
    return x + y

# revealed: Overload[((int, int, /) -> int, /) -> ((parser: int) -> int), ((str, str, str, /) -> str, /) -> ((parser: str) -> str)]
reveal_type(starmap)
reveal_type(starmap(add))  # revealed: (parser: int) -> int
```

### Decorated implementation replaced by a function

A decorator can replace an overload implementation with another function. The overload set remains
visible to callers, the replacement signature is checked for consistency, and an outer `@deprecated`
decorator still applies to the overload set.

```py
from collections.abc import Callable
from typing import Any, TypeVar, overload
from typing_extensions import deprecated

R = TypeVar("R")

def replacement(x: int, /) -> int:
    return x

def replace_with(value: R) -> Callable[[Callable[..., Any]], R]:
    def decorator(_function: Callable[..., Any]) -> R:
        return value
    return decorator

@overload
def replaced(x: int, /) -> int: ...
@overload
# error: [inconsistent-overload-implementation] "Overload signature is not consistent with implementation"
def replaced(x: str, /) -> str: ...
@deprecated("use replacement directly")
@replace_with(replacement)
def replaced(x: int | str) -> int | str:
    return x

# error: [deprecated] "use replacement directly"
reveal_type(replaced)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
# error: [deprecated] "use replacement directly"
reveal_type(replaced("one"))  # revealed: str
```

### Decorated implementation with multiple callable signatures

An overloaded callback protocol can provide one implementation signature for each overload. Every
callable in a union must support every overload. A decorator that returns a non-callable cannot
implement any overload.

```py
from typing import Callable, Protocol, overload

class ValidCallback(Protocol):
    @overload
    def __call__(self, x: int, /) -> int: ...
    @overload
    def __call__(self, x: str, /) -> str: ...

class NarrowCallback(Protocol):
    @overload
    def __call__(self, x: int, /) -> int: ...
    @overload
    def __call__(self, x: bytes, /) -> bytes: ...

def valid_callback(func: Callable[[int | str], int | str]) -> ValidCallback:
    raise NotImplementedError

def narrow_callback(func: Callable[[int | str], int | str]) -> NarrowCallback:
    raise NotImplementedError

def valid_union(
    func: Callable[[int | str], int | str],
) -> Callable[[int | str], int | str] | Callable[[object], object]:
    raise NotImplementedError

def narrow_union(
    func: Callable[[int | str], int | str],
) -> Callable[[int | str], int | str] | Callable[[int], int]:
    raise NotImplementedError

def noncallable(func: Callable[[int | str], int | str]) -> int:
    raise NotImplementedError

@overload
def callback_valid(x: int, /) -> int: ...
@overload
def callback_valid(x: str, /) -> str: ...
@valid_callback
def callback_valid(x: int | str) -> int | str:
    return x

@overload
def callback_narrowed(x: int, /) -> int: ...
@overload
# error: [inconsistent-overload-implementation] "Overload signature is not consistent with implementation"
def callback_narrowed(x: str, /) -> str: ...
@narrow_callback
def callback_narrowed(x: int | str) -> int | str:
    return x

@overload
def union_valid(x: int, /) -> int: ...
@overload
def union_valid(x: str, /) -> str: ...
@valid_union
def union_valid(x: int | str) -> int | str:
    return x

@overload
def union_narrowed(x: int, /) -> int: ...
@overload
# error: [inconsistent-overload-implementation] "Overload signature is not consistent with implementation"
def union_narrowed(x: str, /) -> str: ...
@narrow_union
def union_narrowed(x: int | str) -> int | str:
    return x

@overload
def not_callable(x: int, /) -> int: ...
@overload
def not_callable(x: str, /) -> str: ...
@noncallable
# error: [inconsistent-overload-implementation] "Overload implementation is not callable after applying decorators"
def not_callable(x: int | str) -> int | str:
    return x

reveal_type(callback_valid)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
reveal_type(callback_narrowed)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
reveal_type(union_valid)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
reveal_type(union_narrowed)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
reveal_type(not_callable)  # revealed: Overload[(x: int, /) -> int, (x: str, /) -> str]
```

### Classmethod implementations returning unions of wrappers

A decorator can replace an overloaded classmethod's implementation with one of several callable
objects. Each alternative is checked before binding the class argument.

```py
from typing import TypeAlias, overload

class A:
    def __call__(self, cls: type, value: int | str) -> int | str:
        return value

class B:
    def __call__(self, cls: type, value: int | str) -> int | str:
        return value

Choice: TypeAlias = A | B

def wrap(function: object) -> Choice:
    return A()

class C:
    @overload
    @classmethod
    def identity(cls, value: int) -> int: ...
    @overload
    @classmethod
    def identity(cls, value: str) -> str: ...
    @classmethod
    @wrap
    def identity(cls, value: int | str) -> int | str:
        return value

reveal_type(C.identity(1))  # revealed: int
reveal_type(C.identity("x"))  # revealed: str
```

Every possible wrapper must support every overload. An alternative that only accepts `int` cannot
implement the `str` overload, even when another alternative accepts both.

```py
class Narrow:
    def __call__(self, cls: type, value: int) -> int:
        return value

def narrow_wrap(function: object) -> A | Narrow:
    return Narrow()

class Invalid:
    @overload
    @classmethod
    def identity(cls, value: int) -> int: ...
    @overload
    @classmethod
    # error: [inconsistent-overload-implementation] "Overload signature is not consistent with implementation"
    def identity(cls, value: str) -> str: ...
    @classmethod
    @narrow_wrap
    def identity(cls, value: int | str) -> int | str:
        return value
```

### Implementation consistency parameter mismatch diagnostics

Non-generic implementation checks require parameter names and positional-only forms to line up with
each overload signature.

```toml
[environment]
python-version = "3.12"
```

```py
from collections.abc import Iterable
from typing import overload

class ColumnSelector:
    @overload
    def _extract(self, row_key: int) -> object: ...
    @overload
    # snapshot: inconsistent-overload-implementation
    def _extract(self, column_key: int) -> object: ...
    def _extract(self, row_key: int | None = None, column_key: int | None = None) -> object:
        return object()

class PositionalOnlyWithKwargs:
    @overload
    def update(self, params: Iterable[tuple[str, str | Iterable[str]]], /, **kwds: str) -> None: ...
    @overload
    # snapshot: inconsistent-overload-implementation
    def update(self, **kwds: str | Iterable[str]) -> None: ...
    def update(self, params=(), /, **kwds) -> None:
        pass
```

```snapshot
error[inconsistent-overload-implementation]: Implementation does not accept all arguments of this overload
  --> src/mdtest_snippet.py:9:9
   |
 9 |     def _extract(self, column_key: int) -> object: ...
   |         ^^^^^^^^
10 |     def _extract(self, row_key: int | None = None, column_key: int | None = None) -> object:
   |         -------- Implementation defined here
info: Implementation signature `(self, row_key: int | None = None, column_key: int | None = None) -> object` is not assignable to overload signature `(self, column_key: int) -> object`
info: the parameter named `row_key` does not match `column_key` (and can be used as a keyword parameter)


error[inconsistent-overload-implementation]: Implementation does not accept all arguments of this overload
  --> src/mdtest_snippet.py:18:9
   |
18 |     def update(self, **kwds: str | Iterable[str]) -> None: ...
   |         ^^^^^^
19 |     def update(self, params=(), /, **kwds) -> None:
   |         ------ Implementation defined here
info: Implementation signature `(self, params=..., /, **kwds) -> None` is not assignable to overload signature `(self, **kwds: Iterable[str]) -> None`
info: parameter `self` is positional-only but must also accept keyword arguments
```

### Implementation consistency return type diagnostics

Non-generic implementation checks show why an overload return type is not assignable to the
implementation return type.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import overload

@overload
# snapshot: inconsistent-overload-implementation
def return_tuple(x: int) -> tuple[str]: ...
@overload
def return_tuple(x: str) -> tuple[int]: ...
def return_tuple(x: int | str) -> tuple[int]:
    return (1,)
```

```snapshot
error[inconsistent-overload-implementation]: Overload return type is not assignable to implementation return type
 --> src/mdtest_snippet.py:5:5
  |
5 | def return_tuple(x: int) -> tuple[str]: ...
  |     ^^^^^^^^^^^^
6 | @overload
7 | def return_tuple(x: str) -> tuple[int]: ...
8 | def return_tuple(x: int | str) -> tuple[int]:
  |     ------------ Implementation defined here
info: Overload returns `tuple[str]`, which is not assignable to implementation return type `tuple[int]`
info: the first tuple element is not compatible: `str` is not assignable to `int`
```

### Inconsistent decorators

#### `@staticmethod`

If one overload signature is decorated with `@staticmethod`, all overload signatures must be
similarly decorated. The implementation, if present, must also have a consistent decorator.

```py
from __future__ import annotations

from typing import Callable, overload

class CheckStaticMethod:
    @overload
    def method1(self, x: int) -> int: ...
    @overload
    def method1(self, x: str) -> str: ...
    @staticmethod
    # error: [inconsistent-overload-decorator] "Overloaded function `method1` does not use the `@staticmethod` decorator consistently"
    def method1(self, x: int | str) -> int | str:
        return x

    @overload
    def method2(self, x: int) -> int: ...
    @overload
    @staticmethod
    def method2(self, x: str) -> str: ...
    @staticmethod
    # error: [inconsistent-overload-decorator]
    def method2(self, x: int | str) -> int | str:
        return x

    @overload
    @staticmethod
    def method3(self, x: int) -> int: ...
    @overload
    @staticmethod
    def method3(self, x: str) -> str: ...
    # error: [inconsistent-overload-decorator]
    def method3(self, x: int | str) -> int | str:
        return x

    @overload
    @staticmethod
    def method4(x: int) -> int: ...
    @overload
    @staticmethod
    def method4(x: str) -> str: ...
    @staticmethod
    def method4(x: int | str) -> int | str:
        return x
```

An inconsistently applied `@staticmethod` decorator has no effect on method binding, including when
it decorates the implementation. The consistent overload set remains a static method.

```py
instance = CheckStaticMethod()
reveal_type(instance.method1(1))  # revealed: int
reveal_type(instance.method2("a"))  # revealed: str
reveal_type(instance.method3(1))  # revealed: int
reveal_type(instance.method4("a"))  # revealed: str

reveal_type(CheckStaticMethod.method1(instance, 1))  # revealed: int
CheckStaticMethod.method1(1)  # error: [no-matching-overload]
```

#### Inconsistent `@staticmethod` decorators in stubs

When a stub mixes static and instance overloads, calls bind the instance as the first argument.
Overloads whose first parameter cannot accept that instance are filtered out. The order of the
overloads does not affect this recovery.

`widget.pyi`:

```pyi
from typing import overload

class Widget:
    @overload
    @staticmethod
    def method(source: str, index: int) -> int: ...
    @overload
    # error: [inconsistent-overload-decorator] "Overloaded function `method` does not use the `@staticmethod` decorator consistently"
    def method(self, index: int) -> str: ...
    @overload
    def reversed(self, index: int) -> str: ...
    @overload
    @staticmethod
    # error: [inconsistent-overload-decorator]
    def reversed(source: str, index: int) -> int: ...
```

Accessing the method on the class leaves the receiver unbound, so its first parameter must be passed
explicitly.

`main.py`:

```py
from widget import Widget

widget = Widget()
reveal_type(widget.method(5))  # revealed: str
reveal_type(widget.reversed(5))  # revealed: str
reveal_type(Widget.method(widget, 5))  # revealed: str
reveal_type(Widget.method("a", 5))  # revealed: int
```

#### `@classmethod`

The same rules apply for `@classmethod` as for [`@staticmethod`](#staticmethod).

```py
from __future__ import annotations

from typing import Callable, overload

class CheckClassMethod:
    def __init__(self, x: int) -> None:
        self.x = x

    @overload
    @classmethod
    def try_from1(cls, x: int) -> CheckClassMethod: ...
    @overload
    def try_from1(cls, x: str) -> None: ...
    @classmethod
    # snapshot: inconsistent-overload-decorator
    def try_from1(cls, x: int | str) -> CheckClassMethod | None:
        if isinstance(x, int):
            return cls(x)
        return None

    @overload
    def try_from2(cls, x: int) -> CheckClassMethod: ...
    @overload
    @classmethod
    def try_from2(cls, x: str) -> None: ...
    @classmethod
    # snapshot: inconsistent-overload-decorator
    def try_from2(cls, x: int | str) -> CheckClassMethod | None:
        if isinstance(x, int):
            return cls(x)
        return None

    @overload
    @classmethod
    def try_from3(cls, x: int) -> CheckClassMethod: ...
    @overload
    @classmethod
    def try_from3(cls, x: str) -> None: ...
    # snapshot: inconsistent-overload-decorator
    def try_from3(cls, x: int | str) -> CheckClassMethod | None:
        if isinstance(x, int):
            # snapshot: not-callable
            return cls(x)
        return None

    @overload
    @classmethod
    def try_from4(cls, x: int) -> CheckClassMethod: ...
    @overload
    @classmethod
    def try_from4(cls, x: str) -> None: ...
    @classmethod
    def try_from4(cls, x: int | str) -> CheckClassMethod | None:
        if isinstance(x, int):
            return cls(x)
        return None
```

```snapshot
error[inconsistent-overload-decorator]: Overloaded function `try_from1` does not use the `@classmethod` decorator consistently
  --> src/mdtest_snippet.py:16:9
   |
12 |     @overload
   |     ---------
13 |     def try_from1(cls, x: str) -> None: ...
   |         --------- Missing here
14 |     @classmethod
15 |     # snapshot: inconsistent-overload-decorator
16 |     def try_from1(cls, x: int | str) -> CheckClassMethod | None:
   |         ^^^^^^^^^


error[inconsistent-overload-decorator]: Overloaded function `try_from2` does not use the `@classmethod` decorator consistently
  --> src/mdtest_snippet.py:28:9
   |
28 |     def try_from2(cls, x: int | str) -> CheckClassMethod | None:
   |         ^^^^^^^^^
   |
  ::: src/mdtest_snippet.py:21:5
   |
21 |     @overload
   |     ---------
22 |     def try_from2(cls, x: int) -> CheckClassMethod: ...
   |         --------- Missing here


error[inconsistent-overload-decorator]: Overloaded function `try_from3` does not use the `@classmethod` decorator consistently
  --> src/mdtest_snippet.py:40:9
   |
40 |     def try_from3(cls, x: int | str) -> CheckClassMethod | None:
   |         ^^^^^^^^^
   |         |
   |         Missing here


error[not-callable]: Object of type `CheckClassMethod` is not callable
  --> src/mdtest_snippet.py:43:20
   |
43 |             return cls(x)
   |                    ^^^^^^
```

Inconsistent `@classmethod` decorators likewise do not bind the class. Calls on an instance bind
that instance, and calls on the class require an explicit receiver.

```py
instance = CheckClassMethod(1)
reveal_type(instance.try_from1("a"))  # revealed: None
reveal_type(instance.try_from2(1))  # revealed: CheckClassMethod
reveal_type(CheckClassMethod.try_from3(CheckClassMethod, 1))  # revealed: CheckClassMethod
reveal_type(CheckClassMethod.try_from1(instance, "a"))  # revealed: None
CheckClassMethod.try_from1(1)  # snapshot: no-matching-overload

reveal_type(CheckClassMethod.try_from4(1))  # revealed: CheckClassMethod
```

```snapshot
error[no-matching-overload]: No overload of function `CheckClassMethod.try_from1` matches arguments
  --> src/mdtest_snippet.py:62:1
   |
62 | CheckClassMethod.try_from1(1)  # snapshot: no-matching-overload
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: First overload defined here
  --> src/mdtest_snippet.py:9:5
   |
 9 | /     @overload
10 | |     @classmethod
11 | |     def try_from1(cls, x: int) -> CheckClassMethod: ...
   | |_______________________________________________________^ First overload defined here
info: Possible overloads for function `try_from1`:
info:   (cls, x: int) -> CheckClassMethod
info:   (cls, x: str) -> None
info: Overload implementation defined here
  --> src/mdtest_snippet.py:16:9
   |
16 |     def try_from1(cls, x: int | str) -> CheckClassMethod | None:
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Consistent classmethod overloads can restrict which subclasses accept each overload by annotating
the receiver.

```py
class Base:
    @overload
    @classmethod
    def from_value(cls: type[Base], x: int) -> int: ...
    @overload
    @classmethod
    def from_value(cls: type[Child], x: str) -> str: ...
    @classmethod
    def from_value(cls, x: int | str) -> int | str:
        return x

class Child(Base): ...

reveal_type(Base.from_value)  # revealed: bound method <class 'Base'>.from_value(x: int) -> int
reveal_type(Child.from_value)  # revealed: Overload[(x: int) -> int, (x: str) -> str]

good: Callable[[int], int] = Base.from_value
# snapshot: invalid-assignment
bad: Callable[[str], str] = Base.from_value
```

```snapshot
error[invalid-assignment]: Object of type `bound method <class 'Base'>.from_value(x: int) -> int` is not assignable to `(str, /) -> str`
  --> src/mdtest_snippet.py:83:29
   |
83 | bad: Callable[[str], str] = Base.from_value
   |      --------------------   ^^^^^^^^^^^^^^^ Incompatible value of type `bound method <class 'Base'>.from_value(x: int) -> int`
   |      |
   |      Declared type
info: incompatible return types: `int` is not assignable to `str`
```

#### Inconsistent `@classmethod` decorators in stubs

An explicit class receiver annotation cannot accept an instance. Ignoring an inconsistent
`@classmethod` decorator therefore filters out that overload when the method binds an instance,
regardless of overload order.

`factory.pyi`:

```pyi
from typing import overload

class Factory:
    @overload
    @classmethod
    def method(cls: type[Factory], value: int) -> int: ...
    @overload
    # error: [inconsistent-overload-decorator] "Overloaded function `method` does not use the `@classmethod` decorator consistently"
    def method(self, value: int) -> str: ...
    @overload
    def reversed(self, value: int) -> str: ...
    @overload
    @classmethod
    # error: [inconsistent-overload-decorator]
    def reversed(cls: type[Factory], value: int) -> int: ...
```

`main.py`:

```py
from factory import Factory

factory = Factory()
reveal_type(factory.method(1))  # revealed: str
reveal_type(factory.reversed(1))  # revealed: str
reveal_type(Factory.method(factory, 1))  # revealed: str
```

#### `@final`

If a `@final` decorator is supplied for a function with overloads, the decorator should be applied
only to the overload implementation if it is present.

```py
from typing_extensions import final, overload

class Foo:
    @overload
    def method1(self, x: int) -> int: ...
    @overload
    def method1(self, x: str) -> str: ...
    @final
    def method1(self, x: int | str) -> int | str:
        return x

    @overload
    @final
    # snapshot: misplaced-overload-decorator
    def method2(self, x: int) -> int: ...
    @overload
    def method2(self, x: str) -> str: ...
    def method2(self, x: int | str) -> int | str:
        return x

    @overload
    def method3(self, x: int) -> int: ...
    @overload
    @final
    # snapshot: misplaced-overload-decorator
    def method3(self, x: str) -> str: ...
    def method3(self, x: int | str) -> int | str:
        return x
```

```snapshot
error[misplaced-overload-decorator]: `@final` decorator should be applied only to the overload implementation
  --> src/mdtest_snippet.py:15:9
   |
12 |     @overload
   |     ---------
13 |     @final
   |     ------
14 |     # snapshot: misplaced-overload-decorator
15 |     def method2(self, x: int) -> int: ...
   |         ^^^^^^^
16 |     @overload
17 |     def method2(self, x: str) -> str: ...
18 |     def method2(self, x: int | str) -> int | str:
   |         ------- Implementation defined here


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the overload implementation
  --> src/mdtest_snippet.py:26:9
   |
23 |     @overload
   |     ---------
24 |     @final
   |     ------
25 |     # snapshot: misplaced-overload-decorator
26 |     def method3(self, x: str) -> str: ...
   |         ^^^^^^^
27 |     def method3(self, x: int | str) -> int | str:
   |         ------- Implementation defined here
```

If an overload implementation isn't present (for example, in a stub file), the `@final` decorator
should be applied only to the first overload.

```pyi
from typing_extensions import final, overload

class Foo:
    @overload
    @final
    def method1(self, x: int) -> int: ...
    @overload
    def method1(self, x: str) -> str: ...
    @overload
    def method2(self, x: int) -> int: ...
    @final
    @overload
    # snapshot: misplaced-overload-decorator
    def method2(self, x: str) -> str: ...
    @overload
    def method3(self, x: int) -> int: ...
    @final
    @overload
    def method3(self, x: str) -> int: ...  # snapshot: misplaced-overload-decorator
    @overload
    @final
    def method3(self, x: bytes) -> bytes: ...  # snapshot: misplaced-overload-decorator
    @overload
    def method3(self, x: bytearray) -> bytearray: ...
```

```snapshot
error[misplaced-overload-decorator]: `@final` decorator should be applied only to the first overload
  --> src/mdtest_snippet.pyi:14:9
   |
 9 | /     @overload
10 | |     def method2(self, x: int) -> int: ...
   | |_________________________________________- First overload defined here
11 |       @final
   |       ------
12 |       @overload
13 |       # snapshot: misplaced-overload-decorator
14 |       def method2(self, x: str) -> str: ...
   |           ^^^^^^^


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the first overload
  --> src/mdtest_snippet.pyi:19:9
   |
15 | /     @overload
16 | |     def method3(self, x: int) -> int: ...
   | |_________________________________________- First overload defined here
17 |       @final
   |       ------
18 |       @overload
19 |       def method3(self, x: str) -> int: ...  # snapshot: misplaced-overload-decorator
   |           ^^^^^^^


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the first overload
  --> src/mdtest_snippet.pyi:22:9
   |
15 | /     @overload
16 | |     def method3(self, x: int) -> int: ...
   | |_________________________________________- First overload defined here
17 |       @final
18 |       @overload
19 |       def method3(self, x: str) -> int: ...  # snapshot: misplaced-overload-decorator
20 |       @overload
21 |       @final
   |       ------
22 |       def method3(self, x: bytes) -> bytes: ...  # snapshot: misplaced-overload-decorator
   |           ^^^^^^^
```

#### `@override`

The same rules apply for `@override` as for [`@final`](#final).

```py
from typing_extensions import overload, override

class Base:
    @overload
    def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...
    def method(self, x: int | str) -> int | str:
        return x

class Sub1(Base):
    @overload
    def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...
    @override
    def method(self, x: int | str) -> int | str:
        return x

class Sub2(Base):
    @overload
    def method(self, x: int) -> int: ...
    @overload
    @override
    # snapshot: misplaced-overload-decorator
    def method(self, x: str) -> str: ...
    def method(self, x: int | str) -> int | str:
        return x

class Sub3(Base):
    @overload
    @override
    # snapshot: misplaced-overload-decorator
    def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...
    def method(self, x: int | str) -> int | str:
        return x
```

```snapshot
error[misplaced-overload-decorator]: `@override` decorator should be applied only to the overload implementation
  --> src/mdtest_snippet.py:26:9
   |
23 |     @overload
   |     ---------
24 |     @override
   |     ---------
25 |     # snapshot: misplaced-overload-decorator
26 |     def method(self, x: str) -> str: ...
   |         ^^^^^^
27 |     def method(self, x: int | str) -> int | str:
   |         ------ Implementation defined here


error[misplaced-overload-decorator]: `@override` decorator should be applied only to the overload implementation
  --> src/mdtest_snippet.py:34:9
   |
31 |     @overload
   |     ---------
32 |     @override
   |     ---------
33 |     # snapshot: misplaced-overload-decorator
34 |     def method(self, x: int) -> int: ...
   |         ^^^^^^
35 |     @overload
36 |     def method(self, x: str) -> str: ...
37 |     def method(self, x: int | str) -> int | str:
   |         ------ Implementation defined here
```

And, similarly, in stub files:

```pyi
from typing_extensions import overload, override

class Base:
    @overload
    def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...

class Sub1(Base):
    @overload
    @override
    def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...

class Sub2(Base):
    @overload
    def method(self, x: int) -> int: ...
    @overload
    @override
    # snapshot: misplaced-overload-decorator
    def method(self, x: str) -> str: ...
```

```snapshot
error[misplaced-overload-decorator]: `@override` decorator should be applied only to the first overload
  --> src/mdtest_snippet.pyi:22:9
   |
17 | /     @overload
18 | |     def method(self, x: int) -> int: ...
   | |________________________________________- First overload defined here
19 |       @overload
20 |       @override
   |       ---------
21 |       # snapshot: misplaced-overload-decorator
22 |       def method(self, x: str) -> str: ...
   |           ^^^^^^
```

### Regression: `def` statement shadows a non-`def` symbol with the same name

We used to panic on snippets like these (see <https://github.com/astral-sh/ty/issues/1867>), because
"iterating over the overloads" for the `def` statement would incorrectly list the overloads of the
imported function.

`module.pyi`:

```pyi
from typing import overload

@overload
def f() -> int: ...
@overload
def f(x) -> str: ...
@overload
def g() -> int: ...
@overload
def g(x) -> str: ...
```

`main.py`:

```py
import module

foo = module.f

# revealed: Overload[() -> int, (x) -> str]
reveal_type(foo)

def foo(): ...

# revealed: def foo() -> Unknown
reveal_type(foo)

bar = module.g

# revealed: Overload[() -> int, (x) -> str]
reveal_type(bar)

@staticmethod
def bar(): ...

# revealed: def bar() -> Unknown
reveal_type(bar)
```

### Regression: local overload shadowed by an imported overloaded function in another branch

We used to panic on snippets like this, because the post-inference overload checks for the local `a`
definition would resolve the end-of-scope public binding to the imported `f` overload set, then try
to render the `f` definitions using the current file's AST.

`module.pyi`:

```pyi
from typing import overload

@overload
def f(x: int) -> int: ...
@overload
def f(x: str) -> str: ...
```

`main.py`:

```py
from typing import overload
from module import f

def flag() -> bool:
    return True

if flag():
    @overload
    def a(): ...

else:
    a = f

reveal_type(a)  # revealed: (def a() -> Unknown) | (Overload[(x: int) -> int, (x: str) -> str])
```

### Conditional overloaded value and fallback implementation

`module.pyi`:

```pyi
from typing import overload

@overload
def f(x: int) -> int: ...
@overload
def f(x: str) -> str: ...
```

`main.py`:

```py
from module import f

def flag() -> bool:
    return True

if flag():
    g = f
else:
    def g(x: bytes) -> bytes:
        return x

reveal_type(g)  # revealed: (Overload[(x: int) -> int, (x: str) -> str]) | (def g(x: bytes) -> bytes)
```

### Later overload set after shadowed overload set

```py
from typing import overload

def flag() -> bool:
    return True

if flag():
    @overload
    def a(x: int) -> int: ...
    @overload
    def a(x: str) -> str: ...

@overload
# error: [missing-overload-implementation] "Overloads for function `a` must be followed by a non-`@overload`-decorated implementation function"
def a(x: bytes) -> bytes: ...
@overload
def a(x: bool) -> bool: ...
```

### Regression: `def` statement shadows a non-`def` symbol with the same name, defined in the same scope

This is an even more pathological version of the above test. This version used to fail in the same
way as the above snippet, but would only fail in a stub file, or in a `.py` file that had an
overloaded function without an implementation. (Note that this is not always invalid even in `.py`
files: we allow overloaded functions to omit the implementation function if they are decorated with
`@abstractmethod` or they are defined in `if TYPE_CHECKING` blocks.)

```pyi
from typing import overload

@overload
def h() -> int: ...
@overload
def h(x) -> str: ...

baz = h

# revealed: Overload[() -> int, (x) -> str]
reveal_type(baz)

# This function is distinct from `h`, despite `h` originating
# from the same scope and being aliased to the same name
# in the same scope!
@overload
def baz(x, y) -> bytes: ...
@overload
def baz(x, y, z) -> list[str]: ...
def baz(x, y, z=None) -> bytes | list[str]:
    return b""

# revealed: Overload[(x, y) -> bytes, (x, y, z) -> list[str]]
reveal_type(baz)
```

## Generic overloaded protocol members preserve receiver relationships

An overloaded method used to satisfy a protocol receiver can relate a method-scoped type variable to
a concrete generic receiver. Binding that member must retain the scalar return type.

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing import Any, Generic, Protocol, TypeVar, assert_type, overload, reveal_type

class ScalarBase: ...
class Scalar(ScalarBase): ...

ScalarCo = TypeVar("ScalarCo", bound=ScalarBase, covariant=True, default=ScalarBase)
ShapeCo = TypeVar("ShapeCo", bound=tuple[int, ...], covariant=True, default=tuple[Any, ...])

class HasPhantom[T](Protocol):
    def phantom(self) -> T: ...

class Phantom(Generic[ShapeCo, ScalarCo]):
    # An empty shape selects the scalar overload and relates its return type to the receiver.
    @overload
    def phantom[T: ScalarBase](self: "Phantom[tuple[()], T]") -> T: ...
    # A non-empty shape selects the list-valued overload instead.
    @overload
    def phantom[Shape: tuple[int, *tuple[int, ...]], T: ScalarBase](
        self: "Phantom[Shape, T]",
    ) -> list[T]: ...

class Normal(Phantom[ShapeCo, ScalarCo], Generic[ShapeCo, ScalarCo]):
    # Matching this protocol receiver requires binding the inherited `phantom` overloads.
    @property
    def value[T](self: "HasPhantom[T]") -> T: ...

# The empty shape selects `phantom() -> Scalar`, so the protocol and property type is `Scalar`.
normal: Normal[tuple[()], Scalar]
assert_type(normal.value, Scalar)

# A non-empty shape selects `phantom() -> list[Scalar]`, so the property type is `list[Scalar]`.
shaped: Normal[tuple[int], Scalar]
assert_type(shaped.phantom(), list[Scalar])
# TODO: The receiver constraint `Scalar <: T` should propagate through invariant `list[T]`.
reveal_type(shaped.value)  # revealed: Unknown
```
