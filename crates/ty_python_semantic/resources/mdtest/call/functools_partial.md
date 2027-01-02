# `functools.partial`

## Basic reduction and invocation

### Basic positional binding

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, 1)
reveal_type(p)  # revealed: partial[(b: str) -> bool]
```

### Keyword binding

Keyword-bound parameters are kept with a default, but they become keyword-only in the resulting
callable. `partial` allows overriding them at call time, but only by keyword.

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, b="hello")
reveal_type(p)  # revealed: partial[(a: int, *, b: str = "hello") -> bool]
```

### Leading parameter bound by keyword

Binding a positional-or-keyword parameter by keyword makes it defaulted and keyword-only in the
reduced signature, and later positional-or-keyword parameters become keyword-only too:

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, a=1)
reveal_type(p)  # revealed: partial[(*, a: int = 1, b: str) -> bool]
reveal_type(p(b="hello"))  # revealed: bool
# error: [missing-argument]
# error: [too-many-positional-arguments]
p("hello")
```

### Mixed positional and keyword binding

```py
from functools import partial

def f(a: int, b: str, c: float) -> bool:
    return True

p = partial(f, 1, c=3.14)
reveal_type(p)  # revealed: partial[(b: str, *, c: float = ...) -> bool]
```

### All args bound

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, 1, "hello")
reveal_type(p)  # revealed: partial[() -> bool]
```

### No args bound

With no arguments bound, the partial keeps the full signature and refers to the original function.

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f)
reveal_type(p)  # revealed: partial[(a: int, b: str) -> bool]
reveal_type(p.func is f)  # revealed: Literal[True]
```

### Positional-only params

```py
from functools import partial

def f(a: int, b: str, /) -> bool:
    return True

p = partial(f, 1)
reveal_type(p)  # revealed: partial[(b: str, /) -> bool]
```

### Keyword-only params

```py
from functools import partial

def f(a: int, *, b: str) -> bool:
    return True

p = partial(f, 1)
reveal_type(p)  # revealed: partial[(*, b: str) -> bool]
```

### Keyword-only params bound by keyword

```py
from functools import partial

def f(a: int, *, b: str) -> bool:
    return True

p = partial(f, b="hello")
reveal_type(p)  # revealed: partial[(a: int, *, b: str = "hello") -> bool]
```

### Variadic preserved

```py
from functools import partial

def f(a: int, *args: str) -> bool:
    return True

p = partial(f, 1)
reveal_type(p)  # revealed: partial[(*args: str) -> bool]
```

### Variadic partially bound

```py
from functools import partial

def f(a: int, *args: str) -> bool:
    return True

p = partial(f, 1, "hello")
reveal_type(p)  # revealed: partial[(*args: str) -> bool]
```

### Keyword variadic preserved

```py
from functools import partial

def f(a: int, **kwargs: str) -> bool:
    return True

p = partial(f, 1)
reveal_type(p)  # revealed: partial[(**kwargs: str) -> bool]
```

### Specialized generic variadics remain non-gradual

Specializing variadic parameter types to `Any` does not make them gradual when constructing a
`partial`:

```py
from functools import partial
from typing import Any, Callable, Generic, TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

T = TypeVar("T")

class C(Generic[T]):
    def method(self, *args: T, **kwargs: T) -> None: ...

callback = partial(C[Any]().method)
reveal_type(callback)  # revealed: partial[(*args: Any, **kwargs: Any) -> None]
# Unlike a gradual callable, this standard variadic callable is a subtype of a no-argument callable.
static_assert(is_subtype_of(TypeOf[callback], Callable[[], None]))
```

### Expanded ParamSpec variadics preserve non-gradual parameters

When a `partial` expands specialized `P.args` and `P.kwargs`, it preserves the kind of the
parameters inferred for `P`:

```py
from functools import partial
from typing import Any, Callable, Generic, ParamSpec, TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

P = ParamSpec("P")
T = TypeVar("T")

class C(Generic[T]):
    def method(self, *args: T, **kwargs: T) -> None: ...

def invoke(callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> None:
    callback(*args, **kwargs)

callback = partial(invoke, C[Any]().method)
reveal_type(callback)  # revealed: partial[(*args: Any, **kwargs: Any) -> None]
# Unlike a gradual callable, this standard variadic callable is a subtype of a no-argument callable.
static_assert(is_subtype_of(TypeOf[callback], Callable[[], None]))
```

### Defaults preserved

```py
from functools import partial

def f(a: int, b: str = "default") -> bool:
    return True

p = partial(f, 1)
reveal_type(p)  # revealed: partial[(b: str = "default") -> bool]
```

### Lambda

```py
from functools import partial

p = partial(lambda x, y: x + y, 1)
reveal_type(p)  # revealed: partial[(y: Any) -> Any]
```

### Bound method

```py
from functools import partial

class Greeter:
    def greet(self, name: str, greeting: str = "Hello") -> str:
        return f"{greeting}, {name}"

g = Greeter()
p = partial(g.greet, "world")
reveal_type(p)  # revealed: partial[(greeting: str = "Hello") -> str]
reveal_type(p())  # revealed: str
```

### Calling the partial result

```py
from functools import partial

def f(a: int, b: str, c: float) -> bool:
    return True

p = partial(f, 1)
reveal_type(p("hello", 3.14))  # revealed: bool
reveal_type(p(b="hello", c=3.14))  # revealed: bool
```

## Construction-time diagnostics

### Wrong positional arg type

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, "not_an_int")  # error: [invalid-argument-type]
reveal_type(p)  # revealed: partial[(b: str) -> bool]
```

### Wrong keyword arg type

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, b=42)  # error: [invalid-argument-type]
reveal_type(p)  # revealed: partial[(a: int, *, b: str = 42) -> bool]
```

### Unknown keyword argument

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, c=1)  # error: [unknown-argument]
```

### Parameter already assigned

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, 1, a=2)  # error: [parameter-already-assigned]
```

### Parameter already assigned with keyword variadic fallback

```py
from functools import partial

def f(a: int, **kwargs: str) -> bool:
    return True

# error: [invalid-argument-type]
# error: [parameter-already-assigned]
p = partial(f, 1, a="hello")
reveal_type(p)  # revealed: partial[(**kwargs: str) -> bool]
```

### Too-many-positional is reported at partial construction

```py
from functools import partial

def f(a: int, b: int) -> int:
    return a + b

p = partial(f, 1, 2, 3)  # error: [too-many-positional-arguments]
reveal_type(p)  # revealed: partial[() -> int]
p()
p(1)  # error: [too-many-positional-arguments]
```

### Non-callable first argument

`partial(42)` is an error caught by the constructor call; we fall back to the default `partial[T]`
type.

```py
from functools import partial

p = partial(42)  # error: [invalid-argument-type]
reveal_type(p)  # revealed: partial[Unknown]
```

### Keyword binding to positional-only param

Positional-only parameters cannot be bound by keyword in `partial()`. The parameter should be
preserved in the resulting callable, while still reporting a construction-time error:

```py
from functools import partial

def f(x: int, /, y: str) -> bool:
    return True

# `x` is positional-only, so `x=1` does not bind it.
p = partial(f, x=1)  # error: [positional-only-parameter-as-kwarg]
reveal_type(p)  # revealed: partial[(x: int, /, y: str) -> bool]
```

## Generics, overloads, and signature inference

### Generic functions

Type variables are inferred from the bound arguments:

```py
from functools import partial
from typing import TypeVar

T = TypeVar("T")

def identity(x: T) -> T:
    return x

p = partial(identity, 1)
reveal_type(p)  # revealed: partial[() -> Literal[1]]
```

### Generic functions with remaining params

```py
from functools import partial
from typing import TypeVar

T = TypeVar("T")

def pair(a: T, b: T) -> tuple[T, T]:
    return (a, b)

p = partial(pair, 1)
reveal_type(p)  # revealed: partial[(b: int) -> tuple[int, int]]
reveal_type(p(2))  # revealed: tuple[int, int]
reveal_type(p(2)[1])  # revealed: int
```

### Variadic generic functions with no bound arguments

A partial with no bound arguments preserves its variadic type parameter until the resulting callable
is invoked.

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial

def collect[*Ts](*values: *Ts) -> tuple[*Ts]:
    return values

bound = partial(collect)
reveal_type(bound)  # revealed: partial[[*Ts](*values: *Ts) -> tuple[*Ts]]
reveal_type(bound())  # revealed: tuple[()]
reveal_type(bound("x", 1))  # revealed: tuple[Literal["x"], Literal[1]]
```

### Variadic generic functions with a bound leading parameter

Binding a fixed leading parameter leaves the variadic type parameter available for later arguments.
A completed call with no variadic arguments still infers an empty tuple.

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial

def collect[*Ts](prefix: int, *values: *Ts) -> tuple[*Ts]:
    return values

bound = partial(collect, 1)
reveal_type(bound)  # revealed: partial[[*Ts](*values: *Ts) -> tuple[*Ts]]
reveal_type(bound())  # revealed: tuple[()]
reveal_type(bound("x", 2))  # revealed: tuple[Literal["x"], Literal[2]]
reveal_type(collect(1))  # revealed: tuple[()]
```

### Variadic generic functions with a bound generic leading parameter

A bound ordinary type parameter is specialized while an untouched variadic type parameter remains
generic.

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial

def collect[T, *Ts](prefix: T, *values: *Ts) -> tuple[T, *Ts]:
    return (prefix, *values)

bound = partial(collect, 1)
reveal_type(bound)  # revealed: partial[[*Ts](*values: *Ts) -> tuple[Literal[1], *Ts]]
reveal_type(bound())  # revealed: tuple[Literal[1]]
reveal_type(bound("x", True))  # revealed: tuple[Literal[1], Literal["x"], Literal[True]]
```

### Variadic callback with a bound keyword-only parameter

Binding a callback specializes the variadic parameters to its positional parameter types. A bound
keyword-only parameter keeps its default after that expansion, and can be overridden when calling
the partial.

```toml
[environment]
python-version = "3.12"
```

```py
from collections.abc import Callable
from functools import partial

def run[T, *Ts](proc: Callable[[*Ts], T], *args: *Ts, kw: int = 0) -> T:
    return proc(*args)

def callback(x: int = 0, y: str = "") -> int:
    return x

bound = partial(run, callback, kw=1)
reveal_type(bound)  # revealed: partial[(int, str, /, *, kw: int = 1) -> int]
reveal_type(bound(1, "x"))  # revealed: int
reveal_type(bound(1, "x", kw=2))  # revealed: int
bound(1, "x", kw="invalid")  # error: [invalid-argument-type]
```

Binding one of the callback's positional arguments removes just that parameter. A later partial can
consume the remaining positional argument while preserving the bound keyword.

```py
first_bound = partial(run, callback, 1, kw=1)
reveal_type(first_bound)  # revealed: partial[(str, /, *, kw: int = 1) -> int]
fully_bound = partial(first_bound, "x")
reveal_type(fully_bound())  # revealed: int
```

### Partially bound asyncio executor callback

Binding the executor must not consume the callback's variadic arguments before it is called.

```toml
[environment]
python-version = "3.14"
```

```py
import asyncio
from functools import partial

callback = partial(asyncio.get_running_loop().run_in_executor, None)
asyncio.run(callback(print, ""))
```

### Generic functions preserve defaults for no-longer-inferable type params

```py
from functools import partial
from typing import cast
from typing_extensions import TypeVar

T = TypeVar("T")
U = TypeVar("U", default=T)

def with_default(x: T) -> tuple[T, U]:
    return (x, cast(U, x))

reveal_type(with_default(1))  # revealed: tuple[Literal[1], Literal[1]]

p = partial(with_default, 1)
reveal_type(p)  # revealed: partial[() -> tuple[Literal[1], Literal[1]]]
reveal_type(p())  # revealed: tuple[Literal[1], Literal[1]]
```

### Intersected generic arguments

Partial application does not yet preserve correlated inference paths from intersected arguments.

```py
from functools import partial
from typing import Generic, TypeVar
from ty_extensions import Intersection

T_co = TypeVar("T_co", covariant=True)
T = TypeVar("T")

class Source(Generic[T_co]): ...
class A: ...
class B: ...

def element(x: Source[T]) -> T:
    raise NotImplementedError

def correlated(x: Source[T], value: T) -> T:
    raise NotImplementedError

def _(x: Intersection[Source[A], Source[B]]) -> None:
    element_partial = partial(element, x)
    # TODO: revealed: partial[() -> A & B]
    reveal_type(element_partial)  # revealed: partial[() -> A | B]
    # TODO: revealed: A & B
    reveal_type(element_partial())  # revealed: A | B

    correlated_partial = partial(correlated, x)
    # TODO: revealed: partial[Overload[(value: A) -> A, (value: B) -> B]]
    reveal_type(correlated_partial)  # revealed: partial[(value: A | B) -> A | B]
    # TODO: revealed: B
    reveal_type(correlated_partial(B()))  # revealed: A | B
```

### Generic constructors

```py
from functools import partial
from typing import Generic, TypeVar

T = TypeVar("T")

class Box(Generic[T]):
    def __init__(self, value: T) -> None:
        self.value = value

list_factory = partial(list, [1])
# TODO: should reveal `partial[() -> list[int]]` once constructor partials are modeled.
reveal_type(list_factory)  # revealed: partial[Unknown]
# TODO: should reveal `list[int]` once constructor partials are modeled.
reveal_type(list_factory())  # revealed: Unknown

box_factory = partial(Box, "hi")
# TODO: should reveal `partial[() -> Box[str]]` once constructor partials are modeled.
reveal_type(box_factory)  # revealed: partial[Unknown]
# TODO: should reveal `Box[str]` once constructor partials are modeled.
reveal_type(box_factory())  # revealed: Unknown
```

### Stored partials specialize through generic instances

```py
from functools import partial
from typing import Callable, Generic, TypeVar

T = TypeVar("T")

def identity(x: T) -> T:
    return x

class Box(Generic[T]):
    def __init__(self, value: T) -> None:
        self.callback = partial(identity, value)

box = Box[int](1)
reveal_type(box.callback)  # revealed: partial[() -> int]

target: Callable[[], int] = box.callback
```

### Bound method returning `Self`

```toml
[environment]
python-version = "3.11"
```

```py
from functools import partial
from typing import Self

class Builder:
    def clone_with(self, value: int) -> Self:
        return self

class Fancy(Builder):
    pass

fancy = Fancy()
p = partial(fancy.clone_with, 1)
reveal_type(p)  # revealed: partial[() -> Fancy]
reveal_type(p())  # revealed: Fancy
```

### Overloaded functions

```py
from functools import partial
from typing import overload

@overload
def f(a: int) -> int: ...
@overload
def f(a: str) -> str: ...
def f(a: int | str) -> int | str:
    return a

p = partial(f, 1)
reveal_type(p)  # revealed: partial[() -> int]
```

### Union of callables preserves union of partials

```py
from functools import partial
from typing import Callable

def zero_arg(x: int) -> int:
    return x

def one_arg(x: int, y: str) -> int:
    return x + len(y)

def test_union_partial(flag: bool) -> None:
    f = zero_arg if flag else one_arg
    p = partial(f, 1)
    reveal_type(p)  # revealed: partial[() -> int] | partial[(y: str) -> int]

    bad: Callable[[bytes, bytes], int] = p  # error: [invalid-assignment]
```

### Union of partials with different wrapped functions

The boolean-returning `partial` instance in the below example can be selected when `flag` is true.
Its call signature is a subtype of the integer-returning `partial`'s signature, but each wraps a
different function. Discarding `bool_partial` from the union would incorrectly make
`selected is bool_partial` appear impossible:

```py
from functools import partial

def integer() -> int:
    return 1

def boolean() -> bool:
    return True

int_partial = partial(integer)
bool_partial = partial(boolean)

def choose(flag: bool) -> None:
    selected = bool_partial if flag else int_partial
    reveal_type(selected)  # revealed: partial[() -> bool] | partial[() -> int]
    reveal_type(selected.func)  # revealed: (def boolean() -> bool) | (def integer() -> int)
    reveal_type(selected is bool_partial)  # revealed: bool
```

### Keyword-bound overload filtering

```py
from functools import partial
from typing import overload

@overload
def g(path: bytes, start: bytes | None = b".") -> bytes: ...
@overload
def g(path: str, start: str | None = ".") -> str: ...
def g(path: bytes | str, start: bytes | str | None = None) -> bytes | str:
    return path

p = partial(g, start=".")
paths: list[str] = ["x"]
# revealed: partial[Overload[(path: bytes, *, start: bytes | None) -> bytes, (path: str, *, start: str | None = ".") -> str]]
reveal_type(p)
reveal_type(list(map(p, paths)))  # revealed: list[str]
```

### Overriding a stored keyword can select another overload

A stored keyword controls overload selection when omitted. Supplying that keyword at call time
replaces the stored value and can select a different overload.

```py
from functools import partial
from typing import Literal, assert_type, overload

@overload
def fetch(*, stream: Literal[True]) -> str: ...
@overload
def fetch(*, stream: Literal[False]) -> int: ...
def fetch(*, stream: bool) -> str | int:
    return "stream" if stream else 0

fetch_stream = partial(fetch, stream=True)
assert_type(fetch_stream(), str)
assert_type(fetch_stream(stream=True), str)
assert_type(fetch_stream(stream=False), int)

# error: [no-matching-overload]
fetch_stream(stream="invalid")
```

The same override works when ty has to expand a different stored keyword to select an overload.
Either value of `mode` uses the stored `stream=True` by default, and both accept `stream=False`.
Only mode `"a"` accepts `stream=None`, so that call also requires an explicit mode override.

```py
@overload
def choose(*, mode: Literal["a"], stream: Literal[True]) -> str: ...
@overload
def choose(*, mode: Literal["b"], stream: Literal[True]) -> str: ...
@overload
def choose(*, mode: Literal["a", "b"], stream: Literal[False]) -> int: ...
@overload
def choose(*, mode: Literal["a"], stream: None) -> bytes: ...
def choose(*, mode: str, stream: bool | None) -> str | int | bytes:
    if stream is None:
        return b""
    return mode if stream else 1

def check(mode: Literal["a", "b"]):
    p = partial(choose, mode=mode, stream=True)
    assert_type(p(), str)
    assert_type(p(mode="b"), str)
    assert_type(p(stream=False), int)
    assert_type(p(mode="a", stream=None), bytes)
    p(stream=None)  # error: [no-matching-overload]
```

### Binding a union to an overloaded keyword

Each union member can match different overloads. Both `str` and `None` allow one positional
argument, and the return type depends on the stored value unless the caller overrides `option`. A
second positional argument is only valid when the caller overrides `option` with `None`.

```py
from functools import partial
from typing import Callable, overload

@overload
def f(value: int, /, *, option: str) -> str: ...
@overload
def f(value: int, extra: int, /, *, option: None) -> int: ...
@overload
def f(value: int, /, *, option: None) -> int: ...
def f(value: int, extra: int = 0, /, *, option: str | None) -> str | int:
    return option if option is not None else value + extra

def check(option: str | None):
    p = partial(f, option=option)
    reveal_type(p(1))  # revealed: str | int
    reveal_type(p(1, option="text"))  # revealed: str
    reveal_type(p(1, option=None))  # revealed: int
    p(1, 2)  # error: [no-matching-overload]
    reveal_type(p(1, 2, option=None))  # revealed: int

    # TODO: Report a shared error only once when both possible partials reject the call.
    # error: [no-matching-overload]
    # error: [no-matching-overload]
    p()
    # error: [invalid-argument-type]
    # error: [invalid-argument-type]
    p("text")

    unary: Callable[[int], object] = p  # ok
    binary: Callable[[int, int], object] = p  # error: [invalid-assignment]
```

Binding the keyword fails if any member of the union is incompatible with every overload.

```py
def invalid(option: str | bytes):
    partial(f, option=option)  # error: [invalid-argument-type]
```

### Overlapping parameter types after binding a union

Without a keyword override, a positional argument must be valid for every possible value of the
bound `option`. A `str` satisfies both overloads here.

```py
from functools import partial
from typing import overload

@overload
def f(value: int | str, /, *, option: str) -> None: ...
@overload
def f(value: str | bytes, /, *, option: None) -> None: ...
def f(value: int | str | bytes, /, *, option: str | None) -> None: ...
def check(option: str | None):
    p = partial(f, option=option)
    p("value")  # ok
    p(1)  # error: [invalid-argument-type]
    p(1, option="text")  # ok
```

### ParamSpec callable bound with `partial`

```py
from functools import partial
from typing import Any, Callable, TypeVar
from typing_extensions import ParamSpec

P = ParamSpec("P")
R = TypeVar("R")

def invoke(func: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
    return func(*args, **kwargs)

def pre(cfg: Any) -> Any:
    return cfg

bound = partial(invoke, pre)
reveal_type(bound)  # revealed: partial[(cfg: Any) -> Any]
reveal_type(bound({}))  # revealed: Any
```

### Partially applied ParamSpec decorator

Binding `attempts` with `partial` leaves `retry` generic in `P`. When the resulting decorator is
applied to `greet`, ty infers `(name: str)` for `P` and preserves `greet`'s signature.

```py
from functools import partial
from typing import Callable
from typing_extensions import ParamSpec

P = ParamSpec("P")

def retry(func: Callable[P, str], *, attempts: int) -> Callable[P, str]:
    return func

@partial(retry, attempts=3)
def greet(name: str) -> str:
    return name

reveal_type(greet)  # revealed: (name: str) -> str
greet(42)  # error: [invalid-argument-type]
```

### Truthiness-narrowed gradual ParamSpec callable bound with `partial`

Narrowing an optional callable by truthiness preserves its gradual parameter list when inferring a
`ParamSpec`. The resulting callable remains compatible with any fixed parameter list:

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial
from typing import Any, Callable, ParamSpec

P = ParamSpec("P")

def legacy_wrapper(
    original: Callable[P, dict[str, Any]],
    state: str,
    *args: P.args,
    **kwargs: P.kwargs,
) -> dict[str, Any]:
    return original(*args, **kwargs)

def pep695_wrapper[**P](
    original: Callable[P, dict[str, Any]],
    state: str,
    *args: P.args,
    **kwargs: P.kwargs,
) -> dict[str, Any]:
    return original(*args, **kwargs)

def patch(original: Callable[..., Any] | None) -> None:
    if original:
        reveal_type(original)  # revealed: ((...) -> Any) & ~AlwaysFalsy
        legacy = partial(legacy_wrapper, original, "state")
        reveal_type(legacy)  # revealed: partial[(...) -> dict[str, Any]]
        callback: Callable[[str], dict[str, Any]] = legacy
        pep695 = partial(pep695_wrapper, original, "state")
        reveal_type(pep695)  # revealed: partial[(...) -> dict[str, Any]]
        callback = pep695
```

Adding an unrelated intersection member does not change which arguments the callable accepts:

```py
from ty_extensions import Intersection

class Marker: ...

def intersected(original: Intersection[Callable[..., Any], Marker]) -> None:
    legacy = partial(legacy_wrapper, original, "state")
    reveal_type(legacy)  # revealed: partial[(...) -> dict[str, Any]]
    callback: Callable[[str], dict[str, Any]] = legacy
    pep695 = partial(pep695_wrapper, original, "state")
    reveal_type(pep695)  # revealed: partial[(...) -> dict[str, Any]]
    callback = pep695
```

### ParamSpec callable with keyword-bound wrapper parameters

```py
from functools import partial
from typing import Callable, TypeVar
from typing_extensions import ParamSpec

P = ParamSpec("P")
R = TypeVar("R")

def invoke(flag: int, func: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
    return func(*args, **kwargs)

def pre(*, cfg: str) -> int:
    return 1

bound = partial(invoke, flag=1, func=pre)
reveal_type(bound(cfg="x"))  # revealed: int
```

### Overloaded stdlib callable narrowed by bound args

`partial(reduce, mul)` should keep the narrowed return type from the bound reducer:

```py
from functools import partial, reduce

def mul(x: int, y: int, /) -> int:
    return x * y

prod = partial(reduce, mul)
shape: list[int] = [1, 2, 3]

# revealed: partial[Overload[(iterable: Iterable[int], initial: int, /) -> int, (iterable: Iterable[int], /) -> int]]
reveal_type(prod)
reveal_type(prod(shape))  # revealed: int
```

### Overloaded stdlib callable with keyword-only binding

`partial(zip, strict=True)` should accept the keyword-only argument and preserve the element types
of the resulting iterator:

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial
import builtins

zips = partial(builtins.zip, strict=True)

xs = [1]
ys = ["a"]
pairs = list(zips(xs, ys))

# TODO: should reveal `list[tuple[int, str]]` once keyword-only constructor bindings are preserved.
reveal_type(pairs)  # revealed: list[Unknown]
```

### Keyword argument with literal sequence annotation

`partial(...)` should accept keyword arguments whose literal container types are inferred without
context at the call site:

```py
from functools import partial
from typing import Literal, Sequence

Distribution = Literal["sdist", "wheel", "editable"]

def build(distributions: Sequence[Distribution]) -> None:
    pass

p = partial(build, distributions=["wheel"])  # error: [invalid-argument-type]
# TODO: should accept this keyword literal without a construction-time error.
reveal_type(p)  # revealed: partial[(*, distributions: Sequence[Literal["sdist", "wheel", "editable"]] = ...) -> None]
reveal_type(p())  # revealed: None
```

### Keyword argument with empty literal sequence annotation

`partial(...)` should still re-run argument refinement even when the initial constructor binding
already succeeds, so empty literals keep the parameter's contextual element type:

```py
from functools import partial
from typing import Literal, Sequence

Distribution = Literal["sdist", "wheel", "editable"]

def build(distributions: Sequence[Distribution]) -> None:
    pass

p = partial(build, distributions=[])
reveal_type(p)  # revealed: partial[(*, distributions: Sequence[Literal["sdist", "wheel", "editable"]] = ...) -> None]
reveal_type(p())  # revealed: None
```

### Overloaded functions with remaining params

```py
from functools import partial
from typing import overload

@overload
def g(a: int, b: str) -> int: ...
@overload
def g(a: str, b: str) -> str: ...
def g(a: int | str, b: str) -> int | str:
    return a

p = partial(g, 1)
reveal_type(p)  # revealed: partial[(b: str) -> int]
```

## Argument unpacking and nested partials

### Starred args with fixed-length tuple

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

args: tuple[int] = (1,)
p = partial(f, *args)
reveal_type(p)  # revealed: partial[(b: str) -> bool]
```

### Starred args with an immediate list

Unpacking an immediate list binds each element to its corresponding positional parameter, leaving
only unbound parameters in the partial signature.

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, *[1])
reveal_type(p)  # revealed: partial[(b: str) -> bool]
reveal_type(p("hello"))  # revealed: bool

p = partial(f, *[1, "hello"])
reveal_type(p)  # revealed: partial[() -> bool]

partial(f, *["wrong"])  # error: [invalid-argument-type]
```

### Starred args with multiple elements

```py
from functools import partial

def f(a: int, b: str, c: float) -> bool:
    return True

args: tuple[int, str] = (1, "hello")
p = partial(f, *args)
reveal_type(p)  # revealed: partial[(c: float) -> bool]
```

### Mixed positional and starred args

```py
from functools import partial

def f(a: int, b: str, c: float) -> bool:
    return True

args: tuple[str] = ("hello",)
p = partial(f, 1, *args)
reveal_type(p)  # revealed: partial[(c: float) -> bool]
```

### Fallback for starred args with variable-length tuple

We intentionally fall back here instead of enumerating possible tuple lengths; this matches the
existing treatment of variable-length tuple splats in ordinary calls.

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

def get_args() -> tuple[int, ...]:
    return (1,)

p = partial(f, *get_args())
reveal_type(p)  # revealed: partial[bool]
```

### Kwargs splat with an immediate dictionary

Unpacking an immediate dictionary binds its entries as keyword arguments. These arguments can still
be overridden by keyword.

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, **{"a": 1})
reveal_type(p)  # revealed: partial[(*, a: int = 1, b: str) -> bool]
reveal_type(p(a=2, b="hello"))  # revealed: bool

p = partial(f, **{"b": "hello", "a": 1})
reveal_type(p)  # revealed: partial[(*, a: int = 1, b: str = "hello") -> bool]

p = partial(f, **{"a": "wrong", "a": 1})
reveal_type(p)  # revealed: partial[(*, a: int = 1, b: str) -> bool]

partial(f, **{"a": "wrong"})  # error: [invalid-argument-type]
```

If an overload accepts the unpacked keywords through `**kwargs`, the caller can override an
individual entry to select that overload.

```py
from typing import overload

@overload
def choose(x: int, /, **options: int | bytes) -> int: ...
@overload
def choose(x: str, /, **options: str | bytes) -> str: ...
def choose(x: int | str, /, **options: int | str | bytes) -> int | str:
    return x

def check(flag: int | str):
    p = partial(choose, **{"common": b"", "flag": flag})
    reveal_type(p(1, flag=2))  # revealed: int
    reveal_type(p("a", flag="b"))  # revealed: str
```

### Kwargs splat with TypedDict

An open `TypedDict` may contain hidden extra items, so it cannot be normalized to a precise partial
signature.

```py
from functools import partial
from typing import TypedDict

class MyKwargs(TypedDict):
    b: str

def f(a: int, b: str) -> bool:
    return True

kwargs: MyKwargs = {"b": "hello"}
p = partial(f, **kwargs)
reveal_type(p)  # revealed: partial[bool]
```

Known items are still checked against their corresponding parameters, even when the partial
signature cannot be represented precisely.

```py
from functools import partial
from typing import TypedDict

class MyKwargs(TypedDict):
    b: int

def f(*, b: str) -> bool:
    return True

kwargs: MyKwargs = {"b": 1}
# error: [invalid-argument-type] "Argument to class `partial` is incorrect: Expected `str`, found `int`"
p = partial(f, **kwargs)
reveal_type(p)  # revealed: partial[bool]
```

### Kwargs splat with closed TypedDict

A closed `TypedDict` has no hidden extra items, so we should still be able to normalize it to a
precise partial signature.

```py
from functools import partial
from typing_extensions import TypedDict

class MyKwargs(TypedDict, closed=True):
    b: str

def f(a: int, b: str) -> bool:
    return True

kwargs: MyKwargs = {"b": "hello"}
p = partial(f, **kwargs)
# TODO: should be `partial[(a: int, *, b: str = ...) -> bool]`
reveal_type(p)  # revealed: partial[bool]
```

### Kwargs splat with union of TypedDicts

```py
from functools import partial
from typing import TypedDict

class KwargsA(TypedDict):
    b: str

class KwargsB(TypedDict):
    b: str

def f(*, b: str) -> bool:
    return True

def make(kwargs: KwargsA | KwargsB) -> None:
    p = partial(f, **kwargs)
    reveal_type(p)  # revealed: partial[bool]
```

### Kwargs splat with union of closed TypedDicts

```py
from functools import partial
from typing_extensions import TypedDict

class KwargsA(TypedDict, closed=True):
    b: str

class KwargsB(TypedDict, closed=True):
    b: str

def f(*, b: str) -> bool:
    return True

def make(kwargs: KwargsA | KwargsB) -> None:
    p = partial(f, **kwargs)
    # TODO: should be `partial[(*, b: str = ...) -> bool]`
    reveal_type(p)  # revealed: partial[bool]
```

### Mixed keywords and kwargs splat

```py
from functools import partial
from typing import TypedDict

class MyKwargs(TypedDict):
    c: float

def f(a: int, b: str, c: float) -> bool:
    return True

kwargs: MyKwargs = {"c": 3.14}
p = partial(f, b="hello", **kwargs)
reveal_type(p)  # revealed: partial[bool]
```

### Mixed keywords and closed TypedDict splat

```py
from functools import partial
from typing_extensions import TypedDict

class MyKwargs(TypedDict, closed=True):
    c: float

def f(a: int, b: str, c: float) -> bool:
    return True

kwargs: MyKwargs = {"c": 3.14}
p = partial(f, b="hello", **kwargs)
# TODO: should be `partial[(a: int, *, b: str = "hello", c: int | float = ...) -> bool]`
reveal_type(p)  # revealed: partial[bool]
```

### Fallback for kwargs splat with dict

A dictionary stored in a variable may change before unpacking, so its contents do not determine a
precise partial signature. In particular, we don't know whether a required parameter like `b` will
be supplied by the mapping, so we can't safely choose between a reduced signature where `b` remains
required and one where `b` becomes a defaulted keyword-only parameter.

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

kwargs = {"a": 1}
p = partial(f, **kwargs)
reveal_type(p)  # revealed: partial[bool]
```

### Fallback for kwargs splat with optional TypedDict keys

Optional `TypedDict` keys have the same ambiguity: a key like `b` may or may not be present at
runtime, so we can't safely decide whether the reduced signature should keep `b` required or mark it
as already bound with a default.

```py
from functools import partial
from typing import TypedDict

class MaybeKwargs(TypedDict, total=False):
    b: str

def f(a: int, *, b: str) -> None:
    pass

def make(kwargs: MaybeKwargs) -> None:
    p = partial(f, **kwargs)
    reveal_type(p)  # revealed: partial[None]
```

### Nested partial

```py
from functools import partial

def f(a: int, b: str, c: float) -> bool:
    return True

p1 = partial(f, 1)
reveal_type(p1)  # revealed: partial[(b: str, c: float) -> bool]

p2 = partial(p1, "hello")
reveal_type(p2)  # revealed: partial[(c: float) -> bool]
```

### Repeated partial application in a function

A loop can repeatedly wrap a callable in `partial`. Inference converges without retaining an
unbounded chain of wrapped callables.

```py
import functools

def chain(depth):
    def count(*args):
        return len(args)

    cur = count
    for _ in range(depth):
        cur = functools.partial(cur)
    reveal_type(cur())  # revealed: Unknown | Divergent
    return cur
```

### Repeated partial application to a union of callables

The configured factories share earlier partials. When the loop wraps them again, cycle recovery
preserves each factory's return type.

```py
from collections.abc import Callable
from functools import partial

Factory = Callable[..., bytes] | Callable[..., str] | Callable[..., bytearray] | Callable[..., int]

def configure(factory: Factory, layers: list[int]):
    build = partial(factory, width=32)
    build = partial(build, height=32)
    build = partial(build, channels=3)
    build = partial(build, stride=2)
    build = partial(build, padding=1)
    build = partial(build, bias=False)
    for units in layers:
        build = partial(build, units=units)
    reveal_type(build())  # revealed: bytes | str | bytearray | int | Divergent
```

### Repeated partial application at module scope

The same cycle at module scope retains the known return type alongside the recursive alternative.

```py
from functools import partial

def count(*args: int) -> int:
    return len(args)

cur = count
for _ in range(10):
    cur = partial(cur, 1)
reveal_type(cur())  # revealed: int | Divergent
```

### Repeated partial application through `func`

Rewrapping a partial's `func` attribute preserves the original callable. Calls through `func` still
check argument types and retain the known return type.

```py
from functools import partial

def f(value: int) -> int:
    return value

cur = partial(f)
for _ in range(10):
    cur = partial(cur.func)
    cur.func("bad")  # error: [invalid-argument-type]
    result: str = cur.func(1)  # error: [invalid-assignment]
```

### Repeated partial application through a class attribute

The wrapped callable can also flow through a class attribute before being rebound in the loop.

```py
from functools import partial

def chain(depth: int):
    def count(*args: int) -> int:
        return len(args)

    cur = count
    for _ in range(depth):
        class Holder:
            bound = partial(cur)

        cur = Holder().bound
    reveal_type(cur())  # revealed: int | Divergent
```

### Repeated partial application through `__call__`

A partial's bound `__call__` method retains the same wrapped callable, so inference also converges
when the loop rebinds that method.

```py
from functools import partial

def chain(depth: int):
    def count(*args: int) -> int:
        return len(args)

    cur = count
    for _ in range(depth):
        cur = partial(cur).__call__
    reveal_type(cur())  # revealed: int | Divergent
```

## Constructors and advanced signatures

### Class constructor

```py
from functools import partial

class MyClass:
    def __init__(self, x: int, y: str) -> None:
        pass

p = partial(MyClass, 1)
# TODO: should reveal `partial[(y: str) -> MyClass]` once constructor partials are modeled.
reveal_type(p)  # revealed: partial[Unknown]
```

### Class constructor with both `__new__` and `__init__`

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, x: int) -> None: ...

p = partial(MyClass, 1)
reveal_type(p)  # revealed: partial[Unknown]
p()
# TODO: should reveal `partial[() -> MyClass]` once constructor signatures are merged.
# TODO: should error: [too-many-positional-arguments] once constructor signatures are merged.
p("extra")
```

### Class constructor partial preserves one-sided bound `__new__` positional params

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int) -> "MyClass":
        return super().__new__(cls)
    def __init__(self) -> None: ...

p = partial(MyClass, 1)
# TODO: should reveal `partial[(x: Never) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should error: [missing-argument] once constructor signatures are merged.
p()
# TODO: should error: [invalid-argument-type] once constructor signatures are merged.
p(1)
```

### Class constructor partial preserves one-sided bound `__new__` keyword params

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int) -> "MyClass":
        return super().__new__(cls)
    def __init__(self) -> None: ...

p = partial(MyClass, x=1)
# TODO: should reveal `partial[(*, x: Never) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should error: [missing-argument] once constructor signatures are merged.
p()
# TODO: should error: [invalid-argument-type] once constructor signatures are merged.
p(x=1)
```

### Class constructor preserves downstream params after partial binding

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, x: int, y: str) -> None: ...

p = partial(MyClass, 1)
# TODO: should reveal `partial[(y: Never) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should error: [missing-argument] once constructor signatures are merged.
p()
# TODO: should error: [invalid-argument-type] once constructor signatures are merged.
p("extra")
```

### Class constructor partial preserves one-sided `__init__` params

```py
from functools import partial

class MyClass:
    def __new__(cls) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, x: int) -> None: ...

p = partial(MyClass)
# TODO: should reveal `partial[(x: Never) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should error: [missing-argument] once constructor signatures are merged.
p()
# TODO: should error: [invalid-argument-type] once constructor signatures are merged.
p(1)
```

### Class constructor partial preserves downstream keyword-only params

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, *, y: str) -> None: ...

p = partial(MyClass, 1)
# TODO: should reveal `partial[(x: Never, *, y: Never) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should error: [missing-argument] once constructor signatures are merged.
p()
# TODO: should error: [missing-argument] and [invalid-argument-type] once constructor signatures are merged.
p(y="extra")
```

### Class constructor partial keeps the narrower subtype-compatible signature

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, x: object) -> None: ...

p = partial(MyClass)
# TODO: should reveal `partial[(x: int) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should reveal `MyClass` once constructor signatures are merged.
reveal_type(p(1))  # revealed: Unknown
# TODO: should error: [invalid-argument-type] once constructor signatures are merged.
p("s")
```

### Class constructor partial matches reordered params by name

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int, *, y: str) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, *, y: str, x: int) -> None: ...

p = partial(MyClass)
# TODO: should reveal `partial[(*, x: int, y: str) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should reveal `MyClass` once constructor signatures are merged.
reveal_type(p(x=1, y="s"))  # revealed: Unknown
# TODO: should error: [missing-argument] once constructor signatures are merged.
p(y="s")
```

### Class constructor partial keeps reordered positional params keyword-only

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int, y: str) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, y: str, x: int) -> None: ...

p = partial(MyClass)
# TODO: should reveal `partial[(*, x: int, y: str) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should reveal `MyClass` once constructor signatures are merged.
reveal_type(p(x=1, y="s"))  # revealed: Unknown
# TODO: should error: [missing-argument] and [too-many-positional-arguments] once constructor signatures are merged.
p(1, "s")
```

### Class constructor partial preserves both `__new__` and `__init__`

```py
from functools import partial

class MyClass:
    def __new__(cls, x: int | str) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, x: int) -> None: ...

p = partial(MyClass)
# TODO: should reveal `partial[(x: int) -> MyClass]` once constructor signatures are merged.
reveal_type(p)  # revealed: partial[Unknown]
p(1)
# TODO: should error: [invalid-argument-type] once constructor signatures are merged.
p("s")
```

### Class constructor partial preserves per-overload correlations

```py
from functools import partial
from typing import TypeVar

T = TypeVar("T")

class MyClass:
    def __new__(cls, x: T, y: T) -> "MyClass":
        return super().__new__(cls)
    def __init__(self, x: int, y: str) -> None: ...

p = partial(MyClass)
# TODO: should error twice with [invalid-argument-type] once constructor signatures are merged.
p(1, "s")
```

### Class constructor partial keeps non-instance `__new__` overloads

```py
from __future__ import annotations

from functools import partial
from typing import overload

class MyClass:
    @overload
    def __new__(cls, x: int) -> "MyClass": ...
    @overload
    def __new__(cls, x: str) -> str: ...
    def __new__(cls, x: int | str) -> "MyClass" | str:
        if isinstance(x, str):
            return x
        return super().__new__(cls)

    def __init__(self, x: int) -> None: ...

p = partial(MyClass)
# TODO: should preserve the non-instance `__new__` overload in the reduced partial signature.
reveal_type(p)  # revealed: partial[Unknown]
# TODO: should reveal `MyClass` once constructor signatures are merged.
reveal_type(p(1))  # revealed: Unknown
# TODO: should reveal `str` once constructor signatures are merged.
reveal_type(p("s"))  # revealed: Unknown
```

## Additional signature-shaping cases

### Binding a default parameter

Binding a parameter that has a default value removes it from the signature.

```py
from functools import partial

def f(a: int, b: str = "default", c: float = 0.0) -> bool:
    return True

p = partial(f, 1, "hello")
reveal_type(p)  # revealed: partial[(c: float = ...) -> bool]
```

### Multiple keyword bindings

```py
from functools import partial

def f(a: int, b: str, c: float, d: bool) -> int:
    return 0

p = partial(f, b="hello", d=True)
reveal_type(p)  # revealed: partial[(a: int, *, b: str = "hello", c: float, d: bool = True) -> int]
```

### Mixed positional-only, regular, and keyword-only

```py
from functools import partial

def f(a: int, /, b: str, *, c: float) -> bool:
    return True

# Bind the positional-only param
p1 = partial(f, 1)
reveal_type(p1)  # revealed: partial[(b: str, *, c: float) -> bool]

# Bind a keyword-only param by keyword
p2 = partial(f, c=3.14)
reveal_type(p2)  # revealed: partial[(a: int, /, b: str, *, c: float = ...) -> bool]

# Bind both positional-only and keyword-only
p3 = partial(f, 1, c=3.14)
reveal_type(p3)  # revealed: partial[(b: str, *, c: float = ...) -> bool]
```

### Starred args combined with keyword args

```py
from functools import partial

def f(a: int, b: str, c: float) -> bool:
    return True

args: tuple[int] = (1,)
p = partial(f, *args, c=3.14)
reveal_type(p)  # revealed: partial[(b: str, *, c: float = ...) -> bool]
```

### Starred args with empty tuple

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

args: tuple[()] = ()
p = partial(f, *args)
reveal_type(p)  # revealed: partial[(a: int, b: str) -> bool]
```

### Generic function with multiple type variables

Unresolved type variables remain generic in the resulting partial signature.

```py
from functools import partial
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")

def combine(a: T, b: U) -> tuple[T, U]:
    return (a, b)

p = partial(combine, 1)
reveal_type(p)  # revealed: partial[[U](b: U) -> tuple[Literal[1], U]]
```

### Callable object (class with `__call__`)

```py
from functools import partial

class Adder:
    def __call__(self, a: int, b: int) -> int:
        return a + b

adder = Adder()
p = partial(adder, 1)
reveal_type(p)  # revealed: partial[(b: int) -> int]
```

### Staticmethod

```py
from functools import partial

class MyClass:
    @staticmethod
    def f(a: int, b: str) -> bool:
        return True

p = partial(MyClass.f, 1)
reveal_type(p)  # revealed: partial[(b: str) -> bool]
```

### Overloaded function with later matching overload

When the bound argument matches a later overload but not the first, no error should be emitted:

```py
from functools import partial
from typing import overload

@overload
def f(a: int) -> int: ...
@overload
def f(a: str) -> str: ...
def f(a: int | str) -> int | str:
    return a

# "hello" matches the second overload (str -> str), so no error.
p = partial(f, "hello")
reveal_type(p)  # revealed: partial[() -> str]
```

### Overriding keyword-bound args at call time

`partial` allows keyword arguments to be overridden when calling the result:

```py
from functools import partial

def f(a: int, b: str, c: float) -> bool:
    return True

p = partial(f, b="hello")
reveal_type(p)  # revealed: partial[(a: int, *, b: str = "hello", c: float) -> bool]

# Override b at call time
reveal_type(p(1, b="world", c=3.14))  # revealed: bool
```

### Overriding keyword-bound generic args at call time

TODO: preserve the override branch when a keyword-bound generic is rebound at call time. Currently,
bound keyword arguments specialize the stored partial signature.

```py
from functools import partial
from typing import TypeVar

T = TypeVar("T")

def pair(a: T, b: T) -> tuple[T, T]:
    return (a, b)

p = partial(pair, b=1)
reveal_type(p)  # revealed: partial[(a: int, *, b: int = 1) -> tuple[int, int]]
p("x")  # error: [invalid-argument-type]
p(1, b="y")  # error: [invalid-argument-type]
```

## Assignability and partial object behavior

### Assignability to callable

A `partial` result is assignable to a `Callable` with the matching signature:

```py
from functools import partial
from typing import Callable

def f(a: int, b: str) -> bool:
    return True

p = partial(f, 1)
reveal_type(p)  # revealed: partial[(b: str) -> bool]

def takes_callable(fn: Callable[[str], bool]) -> None:
    pass

takes_callable(p)  # OK -- partial[(b: str) -> bool] is callable with (str) -> bool

def takes_wrong_callable(fn: Callable[[int], bool]) -> None:
    pass

takes_wrong_callable(p)  # error: [invalid-argument-type]

def returns_partial() -> partial[bool]:
    return p  # OK -- partial[(b: str) -> bool] is assignable to partial[bool]
```

### Assignability with a keyword-bound middle parameter

```py
from functools import partial
from typing import Any, Protocol

class Conv(Protocol):
    def __call__(self, __x: Any, *, _target_: str = "set", CBuildsFn: type[Any]) -> Any: ...

def build(
    _args_: tuple[Any, ...],
    _target_: str,
    CBuildsFn: type[Any],
) -> None:
    pass

p = partial(build, _target_="set")
reveal_type(p)  # revealed: partial[(_args_: tuple[Any, ...], *, _target_: str = "set", CBuildsFn: type[Any]) -> None]

conversion: dict[type, Conv] = {}
conversion[set] = p
```

### Assignability to a stub-style function alias

```py
from functools import partial
from typing import TYPE_CHECKING

def f(a: int, b: str | None, c: dict[str, int]) -> dict[str, int]:
    return c

if TYPE_CHECKING:
    def g(a: int, b: str | None) -> dict[str, int]: ...

g = partial(f, c={})
```

### Ambiguous binding preserves overload

```py
from functools import partial
from typing import overload

@overload
def f(a: int) -> int: ...
@overload
def f(a: str) -> str: ...
def f(a: int | str) -> int | str:
    return a

def make_partial(x: int | str):
    p = partial(f, x)
    reveal_type(p)  # revealed: partial[Overload[() -> int, () -> str]]
    return p

p = make_partial(1)
```

### Invalid overloaded binding falls back to default partial type

```py
from functools import partial
from typing import overload

@overload
def f(a: int) -> int: ...
@overload
def f(a: str) -> str: ...
def f(a):
    return a

p = partial(f, 1.0)  # error: [invalid-argument-type]
reveal_type(p)  # revealed: partial[Unknown]
```

### Partial of bound classmethod is assignable to zero-arg callable

```py
from functools import partial
from typing import Callable
from typing_extensions import Self

class C:
    @classmethod
    def make(cls, *, x: int = 0) -> Self:
        raise RuntimeError

factory: Callable[[], C] = partial(C.make, x=0)
```

### Partials of nested local functions with same signature

Two `partial(...)` values from distinct nested local functions should still be assignable when their
remaining callable signatures match:

```py
from functools import partial

def outer(x, y):
    def left(a, b):
        return a, x

    def right(a, b):
        return a, y

    branches = [partial(left, 1)]
    branches.append(partial(right, 2))
```

### Keyword-bound predicate remains unary for filter

Binding a predicate parameter via keyword should still produce a unary predicate acceptable to
`filter(...)`:

```py
from functools import partial

def has_same_ip_version(addr_or_net: str, is_ipv6: bool) -> bool:
    return is_ipv6

values = ["127.0.0.1", "::1"]
predicate = partial(has_same_ip_version, is_ipv6=False)
reveal_type(predicate)  # revealed: partial[(addr_or_net: str, *, is_ipv6: bool = False) -> bool]
reveal_type(list(filter(predicate, values)))  # revealed: list[str]
```

### Overloaded partial reports type mismatch, not unknown keyword

```py
from functools import partial
from typing import Callable, Literal, Optional, cast, overload

@overload
def task(__fn: Callable[[], int]) -> int: ...
@overload
def task(
    __fn: Literal[None] = None,
    *,
    retries: int = 0,
) -> Callable[[Callable[[], int]], int]: ...
@overload
def task(
    *,
    retries: int = 0,
) -> Callable[[Callable[[], int]], int]: ...
def task(
    __fn: Optional[Callable[[], int]] = None,
    *,
    retries: Optional[int] = None,
):
    if __fn is None:
        return 1
    return cast(
        Callable[[Callable[[], int]], int],
        partial(task, retries=retries),  # error: [invalid-argument-type]
    )
```

### Bound classmethod callback with weakref

Binding the first explicit parameter of a bound classmethod callback should preserve assignability
for `ReferenceType[Self]` arguments:

```py
from functools import partial
from typing import Any, Generic, TypeVar
from weakref import ReferenceType, ref

T = TypeVar("T")

class CallbackHost(Generic[T]):
    @classmethod
    def callback(cls, wself: ReferenceType["CallbackHost[Any]"], x: int) -> None: ...
    def __init__(self) -> None:
        p = partial(self.callback, ref(self))  # error: [invalid-argument-type]
        # TODO: should accept `ReferenceType[Self]` here and preserve the reduced signature.
        reveal_type(p)  # revealed: partial[(x: int) -> None]
```

### Assignability to protocol

A `partial` result is assignable to a `Protocol` with a matching `__call__` signature. Required
keyword-only parameters can be bound away, and extra keyword-only parameters with defaults in the
resulting `partial` are allowed, since they don't need to be provided by the caller:

```py
from functools import partial
from typing import Protocol

class Request: ...
class Response: ...
class Context: ...

class Handler(Protocol):
    def __call__(
        self,
        request: Request,
        *,
        header: str | None = None,
    ) -> Response: ...

def handle(
    request: Request,
    *,
    header: str | None = None,
    verbose: bool = False,
    context: Context,
) -> Response:
    return Response()

handler: Handler = partial(handle, context=Context())
```

A `partial` result is also assignable to a protocol that models `__call__` as a callable attribute.

```py
from functools import partial
from typing import Any, Callable, Protocol, TypeVar

T = TypeVar("T")

class PartialLike(Protocol[T]):
    __call__: Callable[..., T]

    @property
    def func(self) -> Callable[..., T]: ...
    @property
    def args(self) -> tuple[Any, ...]: ...
    @property
    def keywords(self) -> dict[str, Any]: ...

def f(x: int) -> int:
    return x

partial_like: PartialLike[int] = partial(f)
partial_like_bad: PartialLike[str] = partial(f)  # error: [invalid-assignment]
```

### Accessing `__call__` directly

`__call__` on a `partial` result should reflect the refined callable signature, not the broad
`(*args: Any, **kwargs: Any) -> T` from the `partial` class stub.

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, 1)
reveal_type(p.__call__)  # revealed: (b: str) -> bool

reveal_type(p.__call__("hello"))  # revealed: bool
```

### Attribute access on partial results

Standard `partial` attributes like `.func`, `.args`, and `.keywords` should be accessible. As with
other intersection types, runtime protocol narrowing preserves the full receiver while looking up
attributes provided by `partial`.

```py
from functools import partial
from typing import Protocol, runtime_checkable

def f(a: int, b: str) -> bool:
    return True

p = partial(f, 1)
reveal_type(p.func)  # revealed: def f(a: int, b: str) -> bool
reveal_type(p.func(2, "hello"))  # revealed: bool
reveal_type(p.args)  # revealed: tuple[Any, ...]
reveal_type(p.keywords)  # revealed: dict[str, Any]

@runtime_checkable
class PartialMarker(Protocol):
    def __call__(self, value: str) -> bool: ...

if isinstance(p, PartialMarker):
    reveal_type(p)  # revealed: partial[(b: str) -> bool] & PartialMarker
    # revealed: bound method (partial[(b: str) -> bool] & PartialMarker).__str__() -> str
    reveal_type(p.__str__)
    reveal_type(p.args)  # revealed: tuple[Any, ...]
    reveal_type(p.keywords)  # revealed: dict[str, Any]
```

### `partial.func` keeps the original callable type

The `func` attribute refers to the original function object, including when some arguments are
bound. The original function remains generic independently of those bound arguments.

```py
from functools import partial
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")

def combine(a: T, b: U) -> tuple[T, U]:
    return (a, b)

p = partial(combine, 1)
reveal_type(partial(combine).func is combine)  # revealed: Literal[True]
reveal_type(p.func is combine)  # revealed: Literal[True]
reveal_type(p.func is not combine)  # revealed: Literal[False]
reveal_type(p.func(2, "x"))  # revealed: tuple[Literal[2], Literal["x"]]
```

### Attribute assignment on partial results

Attribute assignment should go through the standard nominal instance path:

```py
from functools import partial

def f(a: int, b: str) -> bool:
    return True

p = partial(f, 1)
p.func = f  # error: [invalid-assignment]
```

### Unknown attribute assignment on partial results

We intentionally reject ad-hoc attributes on `functools.partial` results. This matches `pyright` and
`mypy`, even though these assignments work at runtime.

```py
from functools import partial

def f() -> None:
    pass

p = partial(f)
# error: [missing-attribute]
p.__name__ = "renamed"
```

## Partial application with expanded positional arguments

### Keyword overrides must work for every positional union member

```py
from functools import partial
from typing import overload

@overload
def f(x: int, y: int) -> None: ...
@overload
def f(x: str, y: int) -> None: ...
@overload
def f(x: int, y: None) -> None: ...
def f(x, y): ...
def check(a: int | str, b: str | int):
    partial(f, a, y=0)()
    partial(f, 1, y=0)(y=None)
    partial(f, a, y=0)(y=None)  # error: [invalid-argument-type]
    partial(f, b, y=0)(y=None)  # error: [invalid-argument-type]
```

### A rejected overload cannot force a ParamSpec fallback

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial
from typing import Callable, overload, reveal_type

type Consumer[**P] = Callable[[Callable[P, None]], None]

@overload
def f[**P](x: int, cb: Consumer[P], /, *args: P.args, **kwargs: P.kwargs) -> int: ...
@overload
def f(x: str, cb: object, /) -> str: ...
def f(x, cb, /, *args, **kwargs):
    return x

def check(cb: Consumer[[int]] | Consumer[[str]]):
    p = partial(f, "", cb)
    reveal_type(p)  # revealed: partial[() -> str]
    p(None)  # error: [too-many-positional-arguments]
```

### Keyword overrides preserve each positional union member's return type

The generic overload returns the type of the stored positional argument when the caller overrides
`enabled`. The order of the union members does not affect the inferred return type.

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial
from typing import Literal, assert_type, overload

@overload
def keep(x: int, *, enabled: Literal[False]) -> None: ...
@overload
def keep(x: str, *, enabled: Literal[False]) -> None: ...
@overload
def keep[T](x: T, *, enabled: Literal[True]) -> T: ...
def keep(x, *, enabled):
    return x if enabled else None

def check(x: int | str, y: str | int):
    assert_type(partial(keep, x, enabled=False)(enabled=True), int | str)
    assert_type(partial(keep, y, enabled=False)(enabled=True), int | str)
```

## Keyword overrides with generic overloads

### Unpacked keyword defaults are checked independently

The string overload requires overrides for both stored integers, including when they come from the
same dictionary.

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial
from typing import overload, reveal_type

@overload
def at_least[T: str](*, value: T, minimum: str) -> T: ...
@overload
def at_least(*, value: int, minimum: int) -> int: ...
def at_least(*, value, minimum):
    if value < minimum:
        raise ValueError
    return value

direct = partial(at_least, value=2, minimum=1)
unpacked = partial(at_least, **{"value": 2, "minimum": 1})
direct(value="b")  # error: [invalid-argument-type]
unpacked(value="b")  # error: [invalid-argument-type]
reveal_type(direct(value="b", minimum="a"))  # revealed: Literal["b"]
reveal_type(unpacked(value="b", minimum="a"))  # revealed: Literal["b"]
```

### An override captured by variadic keywords retains its type variable

The caller's override still participates in inference for the generic overload.

```toml
[environment]
python-version = "3.12"
```

```py
from functools import partial
from typing import overload, reveal_type

@overload
def lookup[T: str](**items: list[T]) -> list[T]: ...
@overload
def lookup(*, k: int) -> int: ...
def lookup(**items):
    return items.get("k", [])

p = partial(lookup, k=1)
reveal_type(p(k=["s"]))  # revealed: list[str]
p(k=[1])  # error: [no-matching-overload]
```

### Keyword overrides cannot recover an overload from repeated keywords

An override supplies a new value for a single stored keyword. It cannot repair multiple values
supplied for the same keyword when constructing the partial.

```py
from functools import partial
from typing import assert_type, overload

@overload
def lookup(*, k: str) -> str: ...
@overload
def lookup(**items: int) -> int: ...
def lookup(**items):
    return items.get("k", 0)

direct = partial(lookup, k=1, **{"k": 2})
unpacked = partial(lookup, **{"k": 1}, **{"k": 2})
direct(k="s")  # error: [invalid-argument-type]
unpacked(k="s")  # error: [invalid-argument-type]

# A single dictionary has only one value for each key.
last_value = partial(lookup, **{"k": "old", "k": 2})
assert_type(last_value(), int)
assert_type(last_value(k="s"), str)
```
