# `never-union` (`RUF020`)

```toml
target-version = "py315"
lint.select = ["RUF020"]
```

## Redundant bottom types

Ruff reports `Never` and `NoReturn` in a `typing.Union` and removes the redundant member.

```py
from typing import Never, NoReturn, Union

# snapshot: never-union
Union[Never, int]
# snapshot: never-union
Union[NoReturn, int]
```

```snapshot
error[RUF020]: `Union[Never, T]` is equivalent to `T`
 --> src/mdtest_snippet.py:4:7
  |
4 | Union[Never, int]
  |       ^^^^^
help: Remove `Never`
  |
3 | # snapshot: never-union
  - Union[Never, int]
4 + int
5 | # snapshot: never-union
  |


error[RUF020]: `Union[NoReturn, T]` is equivalent to `T`
 --> src/mdtest_snippet.py:6:7
  |
6 | Union[NoReturn, int]
  |       ^^^^^^^^
help: Remove `NoReturn`
  |
5 | # snapshot: never-union
  - Union[NoReturn, int]
6 + int
7 | # snapshot: never-union
  |
```

The equivalent `|` syntax is reported as well.

```py
# snapshot: never-union
Never | int
# snapshot: never-union
NoReturn | int
```

```snapshot
error[RUF020]: `Never | T` is equivalent to `T`
 --> src/mdtest_snippet.py:8:1
  |
8 | Never | int
  | ^^^^^
help: Remove `Never`
  |
7 | # snapshot: never-union
  - Never | int
8 + int
9 | # snapshot: never-union
  |


error[RUF020]: `NoReturn | T` is equivalent to `T`
  --> src/mdtest_snippet.py:10:1
   |
10 | NoReturn | int
   | ^^^^^^^^
help: Remove `NoReturn`
   |
9  | # snapshot: never-union
   - NoReturn | int
10 + int
11 | # snapshot: never-union
   |
```

Nested unions and unions with more than two members retain the remaining types.

```py
# snapshot: never-union
# snapshot: never-union
Union[Union[Never, int], Union[NoReturn, int]]
# snapshot: never-union
Union[NoReturn, int, float]
```

```snapshot
error[RUF020]: `Union[Never, T]` is equivalent to `T`
  --> src/mdtest_snippet.py:13:13
   |
13 | Union[Union[Never, int], Union[NoReturn, int]]
   |             ^^^^^
help: Remove `Never`
   |
12 | # snapshot: never-union
   - Union[Union[Never, int], Union[NoReturn, int]]
13 + Union[int, Union[NoReturn, int]]
14 | # snapshot: never-union
   |


error[RUF020]: `Union[NoReturn, T]` is equivalent to `T`
  --> src/mdtest_snippet.py:13:32
   |
13 | Union[Union[Never, int], Union[NoReturn, int]]
   |                                ^^^^^^^^
help: Remove `NoReturn`
   |
12 | # snapshot: never-union
   - Union[Union[Never, int], Union[NoReturn, int]]
13 + Union[Union[Never, int], int]
14 | # snapshot: never-union
   |


error[RUF020]: `Union[NoReturn, T]` is equivalent to `T`
  --> src/mdtest_snippet.py:15:7
   |
15 | Union[NoReturn, int, float]
   |       ^^^^^^^^
help: Remove `NoReturn`
   |
14 | # snapshot: never-union
   - Union[NoReturn, int, float]
15 + Union[int, float]
16 | # snapshot: never-union
   |
```

A union involving bare `None` is reported without a fix when removal would produce `None | None`,
which raises `TypeError` when evaluated ([#14567](https://github.com/astral-sh/ruff/issues/14567)).

```py
# snapshot: never-union
x: None | Never | None
# snapshot: never-union
y: (None | Never) | None
# snapshot: never-union
z: None | (Never | None)
```

```snapshot
error[RUF020]: `Never | T` is equivalent to `T`
  --> src/mdtest_snippet.py:17:11
   |
17 | x: None | Never | None
   |           ^^^^^
help: Remove `Never`


error[RUF020]: `Never | T` is equivalent to `T`
  --> src/mdtest_snippet.py:19:12
   |
19 | y: (None | Never) | None
   |            ^^^^^
help: Remove `Never`


error[RUF020]: `Never | T` is equivalent to `T`
  --> src/mdtest_snippet.py:21:12
   |
21 | z: None | (Never | None)
   |            ^^^^^
help: Remove `Never`
```

The same conservative no-fix policy applies when another member is `int` or when `Never` appears
more than once.

```py
# snapshot: never-union
a: int | Never | None
# snapshot: never-union
# snapshot: never-union
b: Never | Never | None
```

```snapshot
error[RUF020]: `Never | T` is equivalent to `T`
  --> src/mdtest_snippet.py:23:10
   |
23 | a: int | Never | None
   |          ^^^^^
help: Remove `Never`


error[RUF020]: `Never | T` is equivalent to `T`
  --> src/mdtest_snippet.py:26:4
   |
26 | b: Never | Never | None
   |    ^^^^^
help: Remove `Never`


error[RUF020]: `Never | T` is equivalent to `T`
  --> src/mdtest_snippet.py:26:12
   |
26 | b: Never | Never | None
   |            ^^^^^
help: Remove `Never`
```

## Comments in a multiline union

Removing `Never` is unsafe when its union contains comments.

<!-- fmt:off -->

```py
from typing import Never

def func() -> (
        Never  # snapshot: never-union # text
        | # text
        int
): ...
```

```snapshot
error[RUF020]: `Never | T` is equivalent to `T`
 --> src/mdtest_snippet.py:4:9
  |
4 |         Never  # snapshot: never-union # text
  |         ^^^^^
help: Remove `Never`
  |
3 | def func() -> (
  -         Never  # snapshot: never-union # text
  -         | # text
4 |         int
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
