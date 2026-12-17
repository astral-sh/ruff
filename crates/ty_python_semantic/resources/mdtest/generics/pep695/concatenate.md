# `typing.Concatenate`

```toml
[environment]
python-version = "3.12"
```

## Basic usage in `Callable`

`Concatenate` is valid as the first argument to `Callable`, with a `ParamSpec` or `...` as its final
element.

### With `ParamSpec`

```py
from typing import Callable, Concatenate

def foo[**P, R](func: Callable[Concatenate[int, P], R]) -> Callable[Concatenate[int, P], R]:
    reveal_type(func)  # revealed: (int, /, *args: P@foo.args, **kwargs: P@foo.kwargs) -> R@foo
    return func

def f(x: int, y: str) -> bool:
    return True

result = foo(f)
reveal_type(result)  # revealed: (int, /, y: str) -> bool
```

### With ellipsis

```py
from typing import Callable, Concatenate

class Foo[**P]:
    attr: Callable[P, None]

def _(c: Callable[Concatenate[int, str, ...], bool]):
    reveal_type(c)  # revealed: (int, str, /, *args: Any, **kwargs: Any) -> bool

# revealed: (int, str, /, *args: Any, **kwargs: Any) -> None
reveal_type(Foo[Concatenate[int, str, ...]]().attr)
```

### Complex types inside `Concatenate`

```py
from typing import Callable, Concatenate

class Foo[**P]:
    attr: Callable[P, None]

def _(c: Callable[Concatenate[int | str, list[int], type[str], ...], None]):
    reveal_type(c)  # revealed: (int | str, list[int], type[str], /, *args: Any, **kwargs: Any) -> None

# revealed: (int | str, list[int], type[str], /, *args: Any, **kwargs: Any) -> None
reveal_type(Foo[Concatenate[int | str, list[int], type[str], ...]]().attr)
```

### Nested

```py
from typing import Callable, Concatenate

class Foo[**P]:
    attr: Callable[P, None]

def _(c: Callable[Concatenate[int, Callable[Concatenate[str, ...], None], ...], None]):
    reveal_type(c)  # revealed: (int, (str, /, *args: Any, **kwargs: Any) -> None, /, *args: Any, **kwargs: Any) -> None

# revealed: (int, (str, /, *args: Any, **kwargs: Any) -> None, /, *args: Any, **kwargs: Any) -> None
reveal_type(Foo[Concatenate[int, Callable[Concatenate[str, ...], None], ...]]().attr)
```

### Both `*args` and `**kwargs` are required

```py
from typing import Callable, Concatenate

def decorator[**P](func: Callable[Concatenate[int, P], None]) -> Callable[P, None]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> None:
        func(1)  # TODO: error: [missing-argument]
        func(1, *args)  # TODO: error: [missing-argument]
        func(1, **kwargs)  # TODO: error: [missing-argument]
    return wrapper
```

### Imported `ParamSpec` type variable

`module.py`:

```py
from typing import ParamSpec

P = ParamSpec("P")
```

```py
from typing import Concatenate, Callable

import module

def foo(f: Callable[Concatenate[int, module.P], None]):
    reveal_type(f)  # revealed: (int, /, *args: P@foo.args, **kwargs: P@foo.kwargs) -> None
```

## Decorator patterns

### Adding a parameter

A decorator that adds a parameter to the beginning of the callable's signature.

```py
from typing import Callable, Concatenate

def add_param[**P, R](func: Callable[P, R]) -> Callable[Concatenate[int, P], R]:
    def wrapper(param: int, *args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)
    return wrapper

@add_param
def f(x: str, y: bytes) -> int:
    return 1

reveal_type(f)  # revealed: (int, /, x: str, y: bytes) -> int

reveal_type(f(1, "", b""))  # revealed: int

# error: [missing-argument] "No argument provided for required parameter 1"
# error: [unknown-argument] "Argument `param` does not match any known parameter"
reveal_type(f(param=1, x="", y=b""))  # revealed: int
```

### Removing a parameter

A decorator that removes the first parameter from the callable's signature.

```py
from typing import Callable, Concatenate

def remove_param[**P, R](func: Callable[Concatenate[int, P], R]) -> Callable[P, R]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        return func(0, *args, **kwargs)
    return wrapper

@remove_param
def f(x: int, y: str, z: bytes) -> int:
    return 1

reveal_type(f)  # revealed: (y: str, z: bytes) -> int

reveal_type(f("", b""))  # revealed: int
reveal_type(f(y="", z=b""))  # revealed: int

# error: [unknown-argument] "Argument `x` does not match any known parameter"
reveal_type(f(x=1, y="", z=b""))  # revealed: int
```

### Transforming a parameter

A decorator that transforms the first parameter type.

```py
from typing import Callable, Concatenate

def transform[**P, R](func: Callable[Concatenate[int, P], R]) -> Callable[Concatenate[str, P], R]:
    def wrapper(param: str, *args: P.args, **kwargs: P.kwargs) -> R:
        return func(int(param), *args, **kwargs)
    return wrapper

@transform
def f(x: int, y: int) -> int:
    return 1

reveal_type(f)  # revealed: (str, /, y: int) -> int

reveal_type(f("", 1))  # revealed: int
reveal_type(f("", y=1))  # revealed: int

# error: [missing-argument] "No argument provided for required parameter 1"
# error: [unknown-argument] "Argument `param` does not match any known parameter"
reveal_type(f(param="", y=1))  # revealed: int
```

### Prepending multiple parameters

```py
from typing import Callable, Concatenate

def multi[**P, R](func: Callable[P, R]) -> Callable[Concatenate[int, str, P], R]:
    def wrapper(a: int, b: str, *args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)
    return wrapper

@multi
def f(x: int) -> int:
    return 1

reveal_type(f)  # revealed: (int, str, /, x: int) -> int

reveal_type(f(1, "", 2))  # revealed: int
reveal_type(f(1, "", x=2))  # revealed: int

# error: [missing-argument] "No arguments provided for required parameters 1, 2"
# error: [unknown-argument] "Argument `a` does not match any known parameter"
# error: [unknown-argument] "Argument `b` does not match any known parameter"
reveal_type(f(a=1, b="", x=2))  # revealed: int
```

### Registering a wrapper that forwards to its callback

The first argument of `invoke` is a callback. Its remaining parameters and its return type match
that callback. A decorator requiring this relationship accepts `invoke`.

```py
from typing import Callable, Concatenate

def register[**P, R](wrapper: Callable[Concatenate[Callable[P, R], P], R]) -> Callable[P, R]:
    raise NotImplementedError

def invoke[**P, R](fn: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return fn(*args, **kwargs)

register(invoke)  # ok
```

Passing `parse` to `wrap` fixes `P` to the parameter `s: str` and `R` to `int`. With that
specialization, `invoke` accepts a callback of type `(s: str) -> int` followed by the argument `s`
to forward.

```py
def wrap[**P, R](fn: Callable[P, R], wrapper: Callable[Concatenate[Callable[P, R], P], R]) -> Callable[P, R]:
    raise NotImplementedError

def parse(s: str) -> int:
    return int(s)

# TODO: No error. Specialize `invoke`'s `P` and `R` when checking its first parameter.
# We currently compare the signature of `parse` against the still-generic `Callable[P, R]`.
wrap(parse, invoke)  # error: [invalid-argument-type]
```

## Invalid uses of `Concatenate`

### Standalone annotation (not inside `Callable`)

`Concatenate` is only valid as the first argument to `Callable` or in the context of a `ParamSpec`
type argument.

```py
from typing import Callable, Concatenate, ParamSpec

class Foo[T]: ...

# snapshot: invalid-type-form
def invalid0(x: Concatenate): ...

# snapshot: invalid-type-form
def invalid1(x: Concatenate[int]): ...
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:6:17
  |
6 | def invalid0(x: Concatenate): ...
  |                 ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:9:17
  |
9 | def invalid1(x: Concatenate[int]): ...
  |                 ^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

```py
# snapshot: invalid-type-form
def invalid2(x: Concatenate[int, ...]) -> None: ...

# snapshot: invalid-type-form
def invalid3() -> Concatenate[int, ...]: ...

# snapshot: invalid-type-form
def invalid4() -> Concatenate[()]: ...
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a parameter annotation
  --> src/mdtest_snippet.py:11:17
   |
11 | def invalid2(x: Concatenate[int, ...]) -> None: ...
   |                 ^^^^^^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a return type annotation
  --> src/mdtest_snippet.py:14:19
   |
14 | def invalid3() -> Concatenate[int, ...]: ...
   |                   ^^^^^^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a return type annotation
  --> src/mdtest_snippet.py:17:19
   |
17 | def invalid4() -> Concatenate[()]: ...
   |                   ^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

```py
# snapshot: invalid-type-form
a: Concatenate

class Foo[**P]:
    # snapshot: invalid-type-form
    b: Concatenate[int, P]

# snapshot: invalid-type-form
def invalid5[**P](x: Foo[Concatenate[P, ...]]) -> None: ...
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:19:4
   |
19 | a: Concatenate
   |    ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:23:8
   |
23 |     b: Concatenate[int, P]
   |        ^^^^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:26:38
   |
26 | def invalid5[**P](x: Foo[Concatenate[P, ...]]) -> None: ...
   |                                      ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class
```

### Too few arguments

```py
from typing import Callable, Concatenate

class Foo[**P]:
    attr: Callable[P, None]

def _(
    # snapshot: invalid-type-form
    a: Callable[Concatenate[()], int],
    # snapshot: invalid-type-form
    b: Callable[Concatenate[int], int],
    # snapshot: invalid-type-form
    c: Callable[Concatenate[(int,)], int],
    # snapshot: invalid-type-form
    d: Callable[Concatenate, int],
):
    reveal_type(a)  # revealed: (...) -> int
    reveal_type(b)  # revealed: (...) -> int
    reveal_type(c)  # revealed: (...) -> int
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` requires at least 2 arguments when used in a type expression (got 0)
 --> src/mdtest_snippet.py:8:17
  |
8 |     a: Callable[Concatenate[()], int],
  |                 ^^^^^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` requires at least 2 arguments when used in a type expression (got 1)
  --> src/mdtest_snippet.py:10:17
   |
10 |     b: Callable[Concatenate[int], int],
   |                 ^^^^^^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` requires at least 2 arguments when used in a type expression (got 1)
  --> src/mdtest_snippet.py:12:17
   |
12 |     c: Callable[Concatenate[(int,)], int],
   |                 ^^^^^^^^^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` requires at least two arguments when used in a parameter annotation
  --> src/mdtest_snippet.py:14:17
   |
14 |     d: Callable[Concatenate, int],
   |                 ^^^^^^^^^^^
```

```py
# snapshot: invalid-type-form
reveal_type(Foo[Concatenate[()]]().attr)  # revealed: (...) -> None
# snapshot: invalid-type-form
reveal_type(Foo[Concatenate[int]]().attr)  # revealed: (...) -> None
# snapshot: invalid-type-form
reveal_type(Foo[Concatenate[(int,)]]().attr)  # revealed: (...) -> None
# snapshot: invalid-type-form
reveal_type(Foo[Concatenate]().attr)  # revealed: (...) -> None
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` requires at least 2 arguments when used in a type expression (got 0)
  --> src/mdtest_snippet.py:20:17
   |
20 | reveal_type(Foo[Concatenate[()]]().attr)  # revealed: (...) -> None
   |                 ^^^^^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` requires at least 2 arguments when used in a type expression (got 1)
  --> src/mdtest_snippet.py:22:17
   |
22 | reveal_type(Foo[Concatenate[int]]().attr)  # revealed: (...) -> None
   |                 ^^^^^^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` requires at least 2 arguments when used in a type expression (got 1)
  --> src/mdtest_snippet.py:24:17
   |
24 | reveal_type(Foo[Concatenate[(int,)]]().attr)  # revealed: (...) -> None
   |                 ^^^^^^^^^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` requires at least two arguments when used in a type expression
  --> src/mdtest_snippet.py:26:17
   |
26 | reveal_type(Foo[Concatenate]().attr)  # revealed: (...) -> None
   |                 ^^^^^^^^^^^
```

```py
# snapshot: invalid-type-form
reveal_type(Foo[[Concatenate]]().attr)  # revealed: (Unknown, /) -> None
# snapshot: invalid-type-form
reveal_type(Foo[[Concatenate, int]]().attr)  # revealed: (Unknown, int, /) -> None
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:28:18
   |
28 | reveal_type(Foo[[Concatenate]]().attr)  # revealed: (Unknown, /) -> None
   |                  ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:30:18
   |
30 | reveal_type(Foo[[Concatenate, int]]().attr)  # revealed: (Unknown, int, /) -> None
   |                  ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

```py
# snapshot: invalid-type-form
reveal_type(Foo[[Concatenate[int], str]]().attr)  # revealed: (Unknown, str, /) -> None
# snapshot: invalid-type-form
reveal_type(Foo[[Concatenate[int, str], str]]().attr)  # revealed: (Unknown, str, /) -> None
# snapshot: invalid-type-form
reveal_type(Foo[[Concatenate[()], str]]().attr)  # revealed: (Unknown, str, /) -> None
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:32:18
   |
32 | reveal_type(Foo[[Concatenate[int], str]]().attr)  # revealed: (Unknown, str, /) -> None
   |                  ^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:34:18
   |
34 | reveal_type(Foo[[Concatenate[int, str], str]]().attr)  # revealed: (Unknown, str, /) -> None
   |                  ^^^^^^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:36:18
   |
36 | reveal_type(Foo[[Concatenate[()], str]]().attr)  # revealed: (Unknown, str, /) -> None
   |                  ^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

```py
# Subscripting a class that does not have "exactly one paramspec" takes a different code path;
# these tests exercise that code path
class Bar[**P1, **P2]:
    a: Callable[P1, int]
    b: Callable[P2, int]

# snapshot: invalid-type-form
# snapshot: invalid-type-form
reveal_type(Bar[Concatenate, Concatenate]().a)  # revealed: (...) -> int
# snapshot: invalid-type-form
# snapshot: invalid-type-form
reveal_type(Bar[[Concatenate], [Concatenate]]().a)  # revealed: (Unknown, /) -> int
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` requires at least two arguments when used in a type expression
  --> src/mdtest_snippet.py:45:17
   |
45 | reveal_type(Bar[Concatenate, Concatenate]().a)  # revealed: (...) -> int
   |                 ^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` requires at least two arguments when used in a type expression
  --> src/mdtest_snippet.py:45:30
   |
45 | reveal_type(Bar[Concatenate, Concatenate]().a)  # revealed: (...) -> int
   |                              ^^^^^^^^^^^


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:48:18
   |
48 | reveal_type(Bar[[Concatenate], [Concatenate]]().a)  # revealed: (Unknown, /) -> int
   |                  ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:48:33
   |
48 | reveal_type(Bar[[Concatenate], [Concatenate]]().a)  # revealed: (Unknown, /) -> int
   |                                 ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

### Last argument must be `ParamSpec` or `...`

The final argument to `Concatenate` must be a `ParamSpec` or `...`.

```py
from typing import Callable, Concatenate

class Foo[**P]:
    attr: Callable[P, None]

# snapshot: invalid-type-arguments
def _(c: Callable[Concatenate[int, str], bool]): ...
```

```snapshot
error[invalid-type-arguments]: The last argument to `typing.Concatenate` must be either `...` or a `ParamSpec` type variable
 --> src/mdtest_snippet.py:7:36
  |
7 | def _(c: Callable[Concatenate[int, str], bool]): ...
  |                                    ^^^ Got `str`
```

```py
# snapshot: invalid-type-arguments
reveal_type(Foo[Concatenate[int, str]]().attr)  # revealed: (...) -> None

# snapshot: invalid-type-form
reveal_type(Foo[Concatenate[int, Concatenate]]().attr)  # revealed: (...) -> None
```

```snapshot
error[invalid-type-arguments]: The last argument to `typing.Concatenate` must be either `...` or a `ParamSpec` type variable
 --> src/mdtest_snippet.py:9:34
  |
9 | reveal_type(Foo[Concatenate[int, str]]().attr)  # revealed: (...) -> None
  |                                  ^^^ Got `str`


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:12:34
   |
12 | reveal_type(Foo[Concatenate[int, Concatenate]]().attr)  # revealed: (...) -> None
   |                                  ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

```py
# snapshot: invalid-type-form
reveal_type(Foo[Concatenate[int, Concatenate[()]]]().attr)  # revealed: (...) -> None

# snapshot: invalid-type-form
reveal_type(Foo[Concatenate[int, Concatenate[int]]]().attr)  # revealed: (...) -> None

# snapshot: invalid-type-form
reveal_type(Foo[Concatenate[int, Concatenate[int, str]]]().attr)  # revealed: (...) -> None
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:14:34
   |
14 | reveal_type(Foo[Concatenate[int, Concatenate[()]]]().attr)  # revealed: (...) -> None
   |                                  ^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:17:34
   |
17 | reveal_type(Foo[Concatenate[int, Concatenate[int]]]().attr)  # revealed: (...) -> None
   |                                  ^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a type expression
  --> src/mdtest_snippet.py:20:34
   |
20 | reveal_type(Foo[Concatenate[int, Concatenate[int, str]]]().attr)  # revealed: (...) -> None
   |                                  ^^^^^^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

### `ParamSpec` must be last

If a `ParamSpec` appears in `Concatenate`, it must be the last element.

```py
from typing import Callable, Concatenate

class Foo[**P1]:
    attr: Callable[P1, None]

# error: [invalid-type-form] "Bare ParamSpec `P2` is not valid in this context"
# error: [invalid-type-arguments] "The last argument to `typing.Concatenate` must be either `...` or a `ParamSpec` type variable: Got `int`"
def invalid1[**P2](c: Callable[Concatenate[P2, int], bool]):
    reveal_type(c)  # revealed: (...) -> bool
    # error: [invalid-type-form] "Bare ParamSpec `P2` is not valid in this context"
    # error: [invalid-type-arguments] "The last argument to `typing.Concatenate` must be either `...` or a `ParamSpec` type variable: Got `int`"
    reveal_type(Foo[Concatenate[P2, int]]().attr)  # revealed: (...) -> None

# error: [invalid-type-form] "Bare ParamSpec `P2` is not valid in this context"
def invalid2[**P2](c: Callable[Concatenate[P2, ...], bool]):
    # The bare `P2` falls back to `Unknown` as a prefix parameter, while `...` is a valid
    # gradual tail, resulting in `(Unknown, /, *args: Any, **kwargs: Any) -> bool`.
    reveal_type(c)  # revealed: (Unknown, /, *args: Any, **kwargs: Any) -> bool

    # error: [invalid-type-form] "Bare ParamSpec `P2` is not valid in this context"
    # revealed: (Unknown, /, *args: Any, **kwargs: Any) -> None
    reveal_type(Foo[Concatenate[P2, ...]]().attr)

def valid[**P2](c: Callable[Concatenate[int, P2], bool]):
    reveal_type(c)  # revealed: (int, /, *args: P2@valid.args, **kwargs: P2@valid.kwargs) -> bool

    # revealed: (int, /, *args: P2@valid.args, **kwargs: P2@valid.kwargs) -> None
    reveal_type(Foo[Concatenate[int, P2]]().attr)

type Alias[**P1] = int

def invalid3[**P2, **P3](
    # error: [invalid-type-form] "Bare ParamSpec `P2` is not valid in this context"
    x: Foo[Concatenate[P2, P3]],
    # error: [invalid-type-form] "Bare ParamSpec `P2` is not valid in this context"
    y: Alias[Concatenate[P2, P3]],
):
    pass
```

### Nested `Concatenate`

```py
from typing import Callable, Concatenate

def invalid[**P](
    # snapshot: invalid-type-form
    c: Callable[Concatenate[Concatenate[int, ...], P], None],
    # snapshot: invalid-type-form
    d: Callable[Concatenate[Concatenate, P], int],
    # snapshot: invalid-type-form
    e: Callable[Concatenate[int, Concatenate[int, ...]], None],
):
    pass
```

```snapshot
error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:5:29
  |
5 |     c: Callable[Concatenate[Concatenate[int, ...], P], None],
  |                             ^^^^^^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:7:29
  |
7 |     d: Callable[Concatenate[Concatenate, P], int],
  |                             ^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter


error[invalid-type-form]: `typing.Concatenate` is not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:9:34
  |
9 |     e: Callable[Concatenate[int, Concatenate[int, ...]], None],
  |                                  ^^^^^^^^^^^^^^^^^^^^^
info: `typing.Concatenate` is only valid:
info:  - as the first argument to `Callable`
info:  - as a type argument for a `ParamSpec` parameter
```

## Specialization with concrete types

When a `Callable[Concatenate[X, P], R]` is specialized with concrete arguments, `P` should be
inferred from the remaining parameters.

```py
from typing import Callable, Concatenate

def decorator[**P](func: Callable[Concatenate[int, P], bool]) -> Callable[P, bool]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> bool:
        return func(0, *args, **kwargs)
    return wrapper

# error: [invalid-argument-type] "Argument to function `decorator` is incorrect: Expected `(int, /, *args: Unknown, **kwargs: Unknown) -> bool`, found `def f0() -> bool`"
@decorator
def f0() -> bool:
    return True

@decorator
def f1(a: int) -> bool:
    return True

@decorator
def f2(a: int, b: str) -> bool:
    return True

# error: [invalid-argument-type] "Argument to function `decorator` is incorrect: Expected `(int, /, *args: Unknown, **kwargs: Unknown) -> bool`, found `def f3(a: str, b: int) -> bool`"
@decorator
def f3(a: str, b: int) -> bool:
    return True

reveal_type(f1)  # revealed: () -> bool
reveal_type(f2)  # revealed: (b: str) -> bool
```

## Generic classes

### In class attributes

```py
from typing import Callable, Concatenate

class Middleware[**P, R]:
    handler: Callable[Concatenate[str, P], R]

    def __init__(self, handler: Callable[Concatenate[str, P], R]) -> None:
        self.handler = handler

def my_handler(env: str, x: int, y: float) -> bool:
    return True

m = Middleware(my_handler)
reveal_type(m)  # revealed: Middleware[(x: int, y: float), bool]
```

### Specializing `ParamSpec` with `Concatenate`

When explicitly specializing a generic class that takes a `ParamSpec`, a `Concatenate` form can be
provided as a type argument.

```py
from typing import Callable, Concatenate

class Foo[**P1]:
    attr: Callable[P1, None]

def with_paramspec[**P2](f: Foo[Concatenate[int, P2]]) -> None:
    reveal_type(f.attr)  # revealed: (int, /, *args: P2@with_paramspec.args, **kwargs: P2@with_paramspec.kwargs) -> None
```

`Concatenate` with a gradual tail is not equivalent to a bare gradual `ParamSpec` value because the
fixed prefix still needs to be checked.

```py
from typing import Callable, Concatenate

class Box[**P]:
    attr: Callable[P, None]

def f[**P](x: Box[Concatenate[int, ...]]) -> None:
    y: Box[P] = x  # error: [invalid-assignment]
```

## `Concatenate` in type aliases

### Using `type` statement (PEP 695)

```py
from typing import Callable, Concatenate

type Foo[**P, R] = Callable[Concatenate[int, P], R]

def _(f: Foo[[str], bool]) -> None:
    reveal_type(f)  # revealed: (int, str, /) -> bool
```

### Using `TypeAlias`

```py
from typing import Callable, Concatenate, ParamSpec, TypeVar
from typing import TypeAlias

P = ParamSpec("P")
R = TypeVar("R")

Foo: TypeAlias = Callable[Concatenate[int, P], R]

def _(f: Foo[[str], bool]) -> None:
    reveal_type(f)  # revealed: (int, str, /) -> bool
```

## `Concatenate` with different parameter kinds

### Function with keyword-only parameters after `Concatenate` prefix

```py
from typing import Callable, Concatenate

def decorator[**P](func: Callable[Concatenate[int, P], None]) -> Callable[P, None]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> None:
        func(0, *args, **kwargs)
    return wrapper

@decorator
def kwonly(x: int, *, key: str) -> None: ...

reveal_type(kwonly)  # revealed: (*, key: str) -> None
```

### Function with default values

```py
from typing import Callable, Concatenate

def decorator[**P](func: Callable[Concatenate[int, P], None]) -> Callable[P, None]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> None:
        func(0, *args, **kwargs)
    return wrapper

@decorator
def defaults(x: int, y: str = "default", z: int = 0) -> None: ...

reveal_type(defaults)  # revealed: (y: str = "default", z: int = 0) -> None
```

### Function with `*args` and `**kwargs`

```py
from typing import Callable, Concatenate

def decorator[**P](func: Callable[Concatenate[int, P], None]) -> Callable[P, None]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> None:
        func(0, *args, **kwargs)
    return wrapper

@decorator
def variadic(x: int, *args: str, **kwargs: int) -> None: ...

reveal_type(variadic)  # revealed: (*args: str, **kwargs: int) -> None

# error: [invalid-argument-type] "Argument to function `decorator` is incorrect: Expected `(int, /, *args: Unknown, **kwargs: Unknown) -> None`, found `def only_variadic(*args: str, **kwargs: int) -> None`"
@decorator
def only_variadic(*args: str, **kwargs: int) -> None: ...

reveal_type(only_variadic)  # revealed: (...) -> None

@decorator
def unpack_variadic(*args: *tuple[int, *tuple[str, ...]], **kwargs: int) -> None: ...

reveal_type(unpack_variadic)  # revealed: (*args: str, **kwargs: int) -> None
```

### Function with a named prefix and required unpacked suffix

`Concatenate` can remove a named positional prefix without discarding the required suffix of an
unpacked variadic parameter.

```py
from typing import Callable, Concatenate

def remove_first[**P](callback: Callable[Concatenate[int, P], None]) -> Callable[P, None]:
    raise NotImplementedError

def named_prefix_and_suffix(name: int, *args: *tuple[*tuple[int, ...], int]) -> None: ...

# TODO: Preserve the unpacked tuple instead of exposing synthetic comparison parameters.
# Should reveal `(*args: *tuple[*tuple[int, ...], int]) -> None`.
reveal_type(remove_first(named_prefix_and_suffix))  # revealed: (*args: int, int, /) -> None
```

## `Concatenate` with `ParamSpec` in generic function calls

### Basic call with inferred `ParamSpec`

```py
from typing import Callable, Concatenate

def foo[**P, R](func: Callable[Concatenate[int, P], R], *args: P.args, **kwargs: P.kwargs) -> R:
    return func(0, *args, **kwargs)

def valid(x: int, y: str) -> bool:
    return True

def invalid(x: str, y: str) -> bool:
    return True

reveal_type(foo(valid, ""))  # revealed: bool
reveal_type(foo(valid, y=""))  # revealed: bool

# error: [invalid-argument-type] "Argument to function `foo` is incorrect: Expected `str`, found `Literal[1]`"
# error: [too-many-positional-arguments] "Too many positional arguments to function `foo`: expected 1, got 2"
reveal_type(foo(valid, 1, ""))  # revealed: bool

# TODO: These should reveal `bool`
# error: [invalid-argument-type] "Argument to function `foo` is incorrect: Expected `(int, /, *args: Unknown, **kwargs: Unknown) -> Unknown`, found `def invalid(x: str, y: str) -> bool`"
reveal_type(foo(invalid, ""))  # revealed: Unknown
# error: [invalid-argument-type] "Argument to function `foo` is incorrect: Expected `(int, /, *args: Unknown, **kwargs: Unknown) -> Unknown`, found `def invalid(x: str, y: str) -> bool`"
reveal_type(foo(invalid, 1, ""))  # revealed: Unknown
```

### Prepended type variable

```py
from typing import Callable, Concatenate

def decorator[T, R, **P](func: Callable[Concatenate[T, P], R], *args: P.args, **kwargs: P.kwargs) -> Callable[[T], R]:
    def wrapper(arg: T, /) -> R:
        return func(arg, *args, **kwargs)
    return wrapper

def test1(x: int, y: str) -> bool:
    return True

# error: [missing-argument] "No argument provided for required parameter `y` of function `decorator`"
reveal_type(decorator(test1))  # revealed: (int, /) -> bool
reveal_type(decorator(test1, ""))  # revealed: (int, /) -> bool

decorated_test1 = decorator(test1, y="")

reveal_type(decorated_test1(1))  # revealed: bool
# error: [too-many-positional-arguments] "Too many positional arguments: expected 1, got 2"
reveal_type(decorated_test1(1, ""))  # revealed: bool

# error: [invalid-argument-type] "Argument to function `decorator` is incorrect: Expected `(Unknown, /, *args: Unknown, **kwargs: Unknown) -> Unknown`, found `def test2(*, x: int) -> bool`"
@decorator
def test2(*, x: int) -> bool:
    return True

# TODO: This could reveal `(T, /, x: int) -> bool` using partial specialization
reveal_type(test2)  # revealed: (Unknown, /) -> Unknown
```

## `Concatenate` with overloaded functions

A function that accepts an overloaded callable via `Callable[Concatenate[int, P], R]` should be able
to strip the first parameter and infer `P` from the remaining overload signatures.

```py
from typing import Callable, Concatenate, overload

def remove_param[**P, R](func: Callable[Concatenate[int, P], R]) -> Callable[P, R]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        return func(0, *args, **kwargs)
    return wrapper

@overload
def f1(x: int, y: str) -> str: ...
@overload
def f1(x: int, y: int) -> int: ...
def f1(x: int, y: str | int) -> str | int:
    return y

# TODO: Should reveal `Overloaded[(y: str) -> str, (y: int) -> int]`
reveal_type(remove_param(f1))  # revealed: (y: str) -> str | int
```

But, it's not possible to _add_ a parameter to an overloaded function using `Concatenate` because
the overload signatures don't have the extra parameter.

```py
def add_param[**P, R](func: Callable[P, R]) -> Callable[Concatenate[int, P], R]:
    def wrapper(param: int, *args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)
    return wrapper

@overload
# error: [inconsistent-overload-implementation] "Implementation does not accept all arguments of this overload"
def f2(y: str) -> str: ...
@overload
# error: [inconsistent-overload-implementation] "Implementation does not accept all arguments of this overload"
def f2(y: int) -> int: ...
@add_param
def f2(y: str | int) -> str | int:
    return y

reveal_type(f2)  # revealed: Overload[(y: str) -> str, (y: int) -> int]
```

But, it's possible to add the additional parameter just to the overload signatures and not the
implementation:

```py
@overload
def f3(x: int, /, y: str) -> str: ...
@overload
def f3(x: int, /, y: int) -> int: ...
@add_param
def f3(y: str | int) -> str | int:
    return y

reveal_type(f3)  # revealed: Overload[(x: int, /, y: str) -> str, (x: int, /, y: int) -> int]
```

## Choosing an overload from a callback's leading parameters

The two overloads of `command` accept callbacks with one or two parameters before `P`. When the
callback is a union of those two signatures, ty resolves the call separately for each signature.

```py
from typing import Callable, Concatenate, overload

@overload
def command[O, C, **P, R](f: Callable[Concatenate[O, C, P], R]) -> tuple[O, R]: ...
@overload
def command[C, **P, R](f: Callable[Concatenate[C, P], R]) -> tuple[None, R]: ...
def command(f):
    raise NotImplementedError

def check[O, C, **P, R](
    callback: Callable[Concatenate[O, C, P], R] | Callable[Concatenate[C, P], R],
    standalone: Callable[Concatenate[C, P], R],
):
    reveal_type(command(callback))  # revealed: tuple[O@check, R@check] | tuple[None, R@check]
    reveal_type(command(standalone))  # revealed: tuple[None, R@check]
    owned: tuple[O, R] = command(standalone)  # error: [invalid-assignment]
```

## Forwarding a positional argument to a generic callable

`pipe` passes its first argument to the callback. That argument can determine the callback's return
type even when there are no remaining arguments in `P`.

```py
from typing import Callable, Concatenate

def pipe[A, **P, R](value: A, f: Callable[Concatenate[A, P], R], *args: P.args, **kwargs: P.kwargs) -> R:
    return f(value, *args, **kwargs)

def identity[T](value: T, /) -> T:
    return value

reveal_type(pipe(1, identity))  # revealed: Literal[1]
```

The leading argument contributes `Literal[1]` to the inferred type of `T` even when `P` captures
another parameter of type `T`.

```py
def first[T](x: T, y: T, /) -> T:
    return x

reveal_type(pipe(1, first, 1))  # revealed: Literal[1]
```

Matching the `int` prefix determines the result even when the signature only mentions `P` in the
callback.

```py
def result_of[**P, R](f: Callable[Concatenate[int, P], R]) -> R:
    raise NotImplementedError

reveal_type(result_of(first))  # revealed: int
```

An invariant return type can require a wider specialization of `T` that accommodates both arguments.

```py
def both[T](x: T, y: T, /) -> list[T]:
    return [x, y]

# TODO: Infer `list[int | str]` from both arguments, as in the direct call `both(1, "a")`.
reveal_type(pipe(1, both, "a"))  # revealed: Unknown
values: list[int | str] = pipe(1, both, "a")  # ok
```

## `Concatenate` with protocol classes

A protocol with `ParamSpec` in its `__call__` can be used where `Callable[Concatenate[...], ...]` is
expected.

```py
from typing import Protocol, Concatenate, Callable

class Handler[**P, R](Protocol):
    def __call__(self, value: int, *args: P.args, **kwargs: P.kwargs) -> R: ...

def process[**P, R](handler: Handler[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
    return handler(0, *args, **kwargs)

class MyHandler:
    def __call__(self, value: int, name: str) -> bool:
        return True

reveal_type(process(MyHandler(), "hello"))  # revealed: bool
reveal_type(process(MyHandler(), name="hello"))  # revealed: bool

def use_callable[**P, R](func: Callable[Concatenate[int, P], R], handler: Handler[P, R]) -> None: ...
```

## Importing from `typing_extensions`

`Concatenate` should work the same whether imported from `typing` or `typing_extensions`.

```py
from typing_extensions import Callable, Concatenate

def _(c: Callable[Concatenate[int, str, ...], bool]):
    reveal_type(c)  # revealed: (int, str, /, *args: Any, **kwargs: Any) -> bool
```

## Assignability

### Implicit concatenate to non-concatenated callable

As per the [spec](https://typing.python.org/en/latest/spec/generics.html#id5):

> A function declared as `def inner(a: A, b: B, *args: P.args, **kwargs: P.kwargs) -> R` has type
> `Callable[Concatenate[A, B, P], R]`.

```py
from typing import Callable, Concatenate

def decorator[**P1](func: Callable[P1, None]) -> Callable[P1, None]:
    def wrapper(*args: P1.args, **kwargs: P1.kwargs) -> None:
        func(*args, **kwargs)

    return wrapper

@decorator
def f1[**P2](fn: Callable[P2, None], x: int, *args: P2.args, **kwargs: P2.kwargs) -> None:
    pass

reveal_type(f1)  # revealed: [**P2](fn: (**P2) -> None, x: int, *args: P2.args, **kwargs: P2.kwargs) -> None

def test(a: str) -> None: ...

reveal_type(f1(test, 1, ""))  # revealed: None

# error: [missing-argument] "No argument provided for required parameter `x`"
# error: [missing-argument] "No argument provided for required parameter `a`"
reveal_type(f1(test))  # revealed: None

# TODO: Currently, this is allowed but should probably raise a diagnostic given that
# `x` is now a positional-only parameter because of the Concatenate form but it might
# be too strict.
reveal_type(f1(fn=test, x=1, a=""))  # revealed: None
```

### Non-concatenated to concatenated callable

```py
from typing import Callable, Concatenate

def decorator[**P1](func: Callable[Concatenate[int, P1], None]) -> Callable[P1, None]:
    def wrapper(*args: P1.args, **kwargs: P1.kwargs) -> None:
        pass
    return wrapper

def foo[**P2](f: Callable[P2, None]) -> None:
    reveal_type(f)  # revealed: (**P2@foo) -> None
    # error: [invalid-argument-type]
    reveal_type(decorator(f))  # revealed: (...) -> None
```

### Concatenate `ParamSpec` to concatenate `...`

```py
from typing import Callable, Concatenate

def gradual_generic[T](func: Callable[..., T]) -> T:
    return func()

def concat_paramspec[**P, T](fn: Callable[Concatenate[int, P], T]):
    reveal_type(gradual_generic(fn))  # revealed: T@concat_paramspec
```

If the target requires an initial `int`, the callback must accept it before `P`. The caller can
specialize `P` to an empty parameter list.

```py
def takes_int(callback: Callable[Concatenate[int, ...], None]) -> None: ...
def check[**P](
    bare: Callable[P, None],
    accepts_int: Callable[Concatenate[int, P], None],
    accepts_str: Callable[Concatenate[str, P], None],
) -> None:
    takes_int(bare)  # error: [invalid-argument-type]
    takes_int(accepts_int)  # ok
    takes_int(accepts_str)  # error: [invalid-argument-type]
```

### Concatenate `...` to concatenate `ParamSpec`

```py
from typing import Callable, Concatenate

def concat_paramspec[**P, T](fn: Callable[Concatenate[int, P], T]) -> Callable[Concatenate[int, P], T]:
    return fn

def gradual_generic[T](func: Callable[..., T]):
    # revealed: (int, /, *args: Any, **kwargs: Any) -> T@gradual_generic
    reveal_type(concat_paramspec(func))
```

### Type alias callable

```py
from collections.abc import Callable
from typing import Concatenate

type ConsumerType[**P1] = Callable[Concatenate[Callable[P1, None], P1], None]

def consumer[**P2](x: Callable[P2, None], /, *args: P2.args, **kwargs: P2.kwargs) -> None: ...
def assign[**P3](x: Callable[P3, None], /, *args: P3.args, **kwargs: P3.kwargs) -> None:
    # TODO: This shouldn't be an error
    # error: [invalid-assignment] "Object of type `def consumer[**P2](x: (**P2) -> None, /, *args: P2.args, **kwargs: P2.kwargs) -> None` is not assignable to `ConsumerType[P3@assign]`"
    wrapped: ConsumerType[P3] = consumer
```

### Matching overloads by prefix length

Only the second overload applies when the callback guarantees one positional parameter.

```py
from typing import Callable, Concatenate, overload

@overload
def pick[**P](f: Callable[Concatenate[str, str, P], None]) -> str: ...
@overload
def pick[**P](f: Callable[Concatenate[str, P], None]) -> None: ...
def pick(f):
    raise NotImplementedError

def check[**P](callback: Callable[Concatenate[str, P], None]) -> None:
    reveal_type(pick(callback))  # revealed: None
```

### Matching generic callbacks with `Concatenate`

A generic wrapper accepts the leading `int` and can specialize its remaining arguments to match the
parameter list required by the decorator.

```py
from typing import Callable, Concatenate

def register[**P](wrapper: Callable[Concatenate[int, P], int]) -> Callable[P, int]:
    raise NotImplementedError

@register  # ok
def invoke[**Q](value: int, /, *args: Q.args, **kwargs: Q.kwargs) -> int:
    return value
```

A callback whose leading parameter is bounded by `int` cannot accept the required `str`. The
remaining parameter list does not affect the mismatch.

```py
def accepts_str[**P](callback: Callable[Concatenate[str, P], int]) -> None: ...
def identity[T: int](value: T, /) -> T:
    return value

accepts_str(identity)  # error: [invalid-argument-type]
```
