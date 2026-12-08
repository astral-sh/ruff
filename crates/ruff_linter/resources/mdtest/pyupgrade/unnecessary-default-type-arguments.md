# `unnecessary-default-type-arguments` (`UP043`)

```toml
target-version = "py315"
lint.select = ["UP043"]
```

## `collections.abc` generator types

Trailing `None` type arguments are defaults for `Generator` and `AsyncGenerator`. Ruff removes
them while retaining any non-default send or return type.

```py
from collections.abc import Generator, AsyncGenerator


# snapshot: unnecessary-default-type-arguments
def func() -> Generator[int, None, None]:
    yield 42
```

```snapshot
error[UP043]: Unnecessary default type arguments
 --> src/mdtest_snippet.py:5:15
  |
5 | def func() -> Generator[int, None, None]:
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove default type arguments
  |
4 | # snapshot: unnecessary-default-type-arguments
  - def func() -> Generator[int, None, None]:
5 + def func() -> Generator[int]:
6 |     yield 42
  |
```

```py
# snapshot: unnecessary-default-type-arguments
def func() -> Generator[int, None]:
    yield 42
```

```snapshot
error[UP043]: Unnecessary default type arguments
 --> src/mdtest_snippet.py:8:15
  |
8 | def func() -> Generator[int, None]:
  |               ^^^^^^^^^^^^^^^^^^^^
help: Remove default type arguments
  |
7 | # snapshot: unnecessary-default-type-arguments
  - def func() -> Generator[int, None]:
8 + def func() -> Generator[int]:
9 |     yield 42
  |
```

```py
def func() -> Generator[int]:
    yield 42


def func() -> Generator[int, int, int]:
    foo = yield 42
    return foo


# snapshot: unnecessary-default-type-arguments
def func() -> Generator[int, int, None]:
    _ = yield 42
    return None
```

```snapshot
error[UP043]: Unnecessary default type arguments
  --> src/mdtest_snippet.py:20:15
   |
20 | def func() -> Generator[int, int, None]:
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove default type arguments
   |
19 | # snapshot: unnecessary-default-type-arguments
   - def func() -> Generator[int, int, None]:
20 + def func() -> Generator[int, int]:
21 |     _ = yield 42
   |
```

```py
def func() -> Generator[int, None, int]:
    yield 42
    return 42


# snapshot: unnecessary-default-type-arguments
async def func() -> AsyncGenerator[int, None]:
    yield 42
```

```snapshot
error[UP043]: Unnecessary default type arguments
  --> src/mdtest_snippet.py:29:21
   |
29 | async def func() -> AsyncGenerator[int, None]:
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove default type arguments
   |
28 | # snapshot: unnecessary-default-type-arguments
   - async def func() -> AsyncGenerator[int, None]:
29 + async def func() -> AsyncGenerator[int]:
30 |     yield 42
   |
```

```py
async def func() -> AsyncGenerator[int]:
    yield 42


async def func() -> AsyncGenerator[int, int]:
    foo = yield 42
    return foo
```

## `typing` aliases

The same defaults apply to the aliases imported from `typing`. Removing an argument that carries
a comment is unsafe because the rewrite also removes the comment.

```py
from typing import Generator, AsyncGenerator


# snapshot: unnecessary-default-type-arguments
def func() -> Generator[str, None, None]:
    yield "hello"
```

```snapshot
error[UP043]: Unnecessary default type arguments
 --> src/mdtest_snippet.py:5:15
  |
5 | def func() -> Generator[str, None, None]:
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove default type arguments
  |
4 | # snapshot: unnecessary-default-type-arguments
  - def func() -> Generator[str, None, None]:
5 + def func() -> Generator[str]:
6 |     yield "hello"
  |
```

```py
# snapshot: unnecessary-default-type-arguments
async def func() -> AsyncGenerator[str, None]:
    yield "hello"
```

```snapshot
error[UP043]: Unnecessary default type arguments
 --> src/mdtest_snippet.py:8:21
  |
8 | async def func() -> AsyncGenerator[str, None]:
  |                     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove default type arguments
  |
7 | # snapshot: unnecessary-default-type-arguments
  - async def func() -> AsyncGenerator[str, None]:
8 + async def func() -> AsyncGenerator[str]:
9 |     yield "hello"
  |
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-default-type-arguments
async def func() -> AsyncGenerator[  # type: ignore
    str,
    None
]:
    yield "hello"
```

```snapshot
error[UP043]: Unnecessary default type arguments
  --> src/mdtest_snippet.py:11:21
   |
11 |   async def func() -> AsyncGenerator[  # type: ignore
   |  _____________________^
12 | |     str,
13 | |     None
14 | | ]:
   | |_^
help: Remove default type arguments
   |
10 | # snapshot: unnecessary-default-type-arguments
   - async def func() -> AsyncGenerator[  # type: ignore
   -     str,
   -     None
   - ]:
11 + async def func() -> AsyncGenerator[str]:
12 |     yield "hello"
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
