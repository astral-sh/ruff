# `non-pep646-unpack` (`UP044`)

```toml
target-version = "py311"
lint.select = ["UP044"]
```

## Starred unpacking syntax

On Python 3.11, Ruff replaces `typing.Unpack` in supported type argument positions with starred
syntax. These fixes are unsafe.

```py
from typing import Generic, TypeVarTuple, Unpack

Shape = TypeVarTuple("Shape")


# snapshot: non-pep646-unpack
class C(Generic[Unpack[Shape]]):
    pass
```

```snapshot
error[UP044]: Use `*` for unpacking
 --> src/mdtest_snippet.py:7:17
  |
7 | class C(Generic[Unpack[Shape]]):
  |                 ^^^^^^^^^^^^^
help: Convert to `*` for unpacking
  |
6 | # snapshot: non-pep646-unpack
  - class C(Generic[Unpack[Shape]]):
7 + class C(Generic[*Shape]):
8 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 17 [non-pep646-unpack] "Use `*` for unpacking"
class D(Generic[Unpack[Shape]]):
    pass
```

A variadic positional parameter can use a starred tuple annotation.

```py
# snapshot: non-pep646-unpack
def f(*args: Unpack[tuple[int, ...]]):
    pass
```

```snapshot
error[UP044]: Use `*` for unpacking
  --> src/mdtest_snippet.py:13:14
   |
13 | def f(*args: Unpack[tuple[int, ...]]):
   |              ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `*` for unpacking
   |
12 | # snapshot: non-pep646-unpack
   - def f(*args: Unpack[tuple[int, ...]]):
13 + def f(*args: *tuple[int, ...]):
14 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Qualified annotation expressions and unpacking inside another generic are converted too.

```py
# snapshot: non-pep646-unpack
def f(*args: Unpack[other.Type]):
    pass
```

```snapshot
error[UP044]: Use `*` for unpacking
  --> src/mdtest_snippet.py:16:14
   |
16 | def f(*args: Unpack[other.Type]):
   |              ^^^^^^^^^^^^^^^^^^
help: Convert to `*` for unpacking
   |
15 | # snapshot: non-pep646-unpack
   - def f(*args: Unpack[other.Type]):
16 + def f(*args: *other.Type):
17 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep646-unpack
def f(*args: Generic[int, Unpack[int]]):
    pass
```

```snapshot
error[UP044]: Use `*` for unpacking
  --> src/mdtest_snippet.py:19:27
   |
19 | def f(*args: Generic[int, Unpack[int]]):
   |                           ^^^^^^^^^^^
help: Convert to `*` for unpacking
   |
18 | # snapshot: non-pep646-unpack
   - def f(*args: Generic[int, Unpack[int]]):
19 + def f(*args: Generic[int, *int]):
20 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff does not report `Unpack` around union, boolean, or comparison expressions in these annotations.

```py
def f(*args: Unpack[int | str]) -> None:
    pass


def f(*args: Unpack[int and str]) -> None:
    pass


def f(*args: Unpack[int > str]) -> None:
    pass
```

An unpacked keyword-parameter `TypedDict`, a runtime expression, and an ordinary parameter
annotation are not reported.

```py
from typing import TypedDict


class KwargsDict(TypedDict):
    x: int
    y: int


# OK
def f(name: str, /, **kwargs: Unpack[KwargsDict]) -> None:
    pass


# OK
def f() -> object:
    return Unpack[tuple[int, ...]]


# OK
def f(x: Unpack[int]) -> object: ...
```
