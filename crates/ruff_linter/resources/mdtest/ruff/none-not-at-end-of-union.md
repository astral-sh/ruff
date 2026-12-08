# `none-not-at-end-of-union` (`RUF036`)

```toml
target-version = "py315"
lint.select = ["RUF036"]
```

## Nested union

Ruff reports `None` before another union member. A nested union is diagnosed without a fix.

```py
# snapshot: none-not-at-end-of-union
def func9(x: int | (str | None) | list): ...
```

```snapshot
error[RUF036]: `None` not at the end of the type union.
 --> src/mdtest_snippet.py:2:14
  |
2 | def func9(x: int | (str | None) | list): ...
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Move `None` to the end of the type union
```

## Default argument

The safe fix moves `None` to the end of an argument annotation without changing its default or an
already correctly ordered return annotation.

```py
# snapshot: none-not-at-end-of-union
def func12(io: None | int = None) -> int | None: ...
```

```snapshot
error[RUF036]: `None` not at the end of the type union.
 --> src/mdtest_snippet.py:2:16
  |
2 | def func12(io: None | int = None) -> int | None: ...
  |                ^^^^^^^^^^
help: Move `None` to the end of the type union
  |
1 | # snapshot: none-not-at-end-of-union
  - def func12(io: None | int = None) -> int | None: ...
2 + def func12(io: int | None = None) -> int | None: ...
  |
```

## Token boundaries

Reordering preserves the spacing needed around adjacent `and` or `or` tokens.

<!-- fmt:off -->

```py
# snapshot: none-not-at-end-of-union
def func15(arg: None | (int)and 2):
    ...


# snapshot: none-not-at-end-of-union
def func16(arg: 2 or(None) | int):
    ...

```

```snapshot
error[RUF036]: `None` not at the end of the type union.
 --> src/mdtest_snippet.py:2:17
  |
2 | def func15(arg: None | (int)and 2):
  |                 ^^^^^^^^^^^^
help: Move `None` to the end of the type union
  |
1 | # snapshot: none-not-at-end-of-union
  - def func15(arg: None | (int)and 2):
2 + def func15(arg: int | None and 2):
3 |     ...
  |


error[RUF036]: `None` not at the end of the type union.
 --> src/mdtest_snippet.py:7:21
  |
7 | def func16(arg: 2 or(None) | int):
  |                     ^^^^^^^^^^^^
help: Move `None` to the end of the type union
  |
6 | # snapshot: none-not-at-end-of-union
  - def func16(arg: 2 or(None) | int):
7 + def func16(arg: 2 or int | None):
8 |     ...
  |
```

<!-- fmt:on -->

## Runtime evaluation on Python 3.13

```toml
target-version = "py313"
lint.select = ["RUF036"]
```

Reordering an annotation that is evaluated at runtime is an unsafe fix.

```py
# snapshot: none-not-at-end-of-union
def func(arg: None | int): ...
```

```snapshot
error[RUF036]: `None` not at the end of the type union.
 --> src/mdtest_snippet.py:2:15
  |
2 | def func(arg: None | int): ...
  |               ^^^^^^^^^^
help: Move `None` to the end of the type union
  |
1 | # snapshot: none-not-at-end-of-union
  - def func(arg: None | int): ...
2 + def func(arg: int | None): ...
3 | print(None | (int) and 2)
  |
note: This is an unsafe fix and may change runtime behavior
```

A bitwise expression used as part of a runtime boolean expression is outside this annotation check.

```py
print(None | (int) and 2)
```

## Ordering union members

`None` is moved to the end of PEP 604 unions and `typing.Union` annotations. A PEP 604 union containing repeated `None` members is reported without a fix.

<!-- fmt:off -->

```py
from typing import Union as U


# snapshot: none-not-at-end-of-union
def func1(arg: None | int):
    ...


# error: [none-not-at-end-of-union]
def func2() -> None | int:
    ...


# snapshot: none-not-at-end-of-union
def func3(arg: None | None | int):
    ...


# snapshot: none-not-at-end-of-union
def func4(arg: U[None, int]):
    ...


# error: [none-not-at-end-of-union]
def func5() -> U[None, int]:
    ...


# snapshot: none-not-at-end-of-union
def func6(arg: U[None, None, int]):
    ...
```

```snapshot
error[RUF036]: `None` not at the end of the type union.
 --> src/mdtest_snippet.py:5:16
  |
5 | def func1(arg: None | int):
  |                ^^^^^^^^^^
help: Move `None` to the end of the type union
  |
4 | # snapshot: none-not-at-end-of-union
  - def func1(arg: None | int):
5 + def func1(arg: int | None):
6 |     ...
  |


error[RUF036]: `None` not at the end of the type union.
  --> src/mdtest_snippet.py:15:16
   |
15 | def func3(arg: None | None | int):
   |                ^^^^^^^^^^^^^^^^^
help: Move `None` to the end of the type union


error[RUF036]: `None` not at the end of the type union.
  --> src/mdtest_snippet.py:20:16
   |
20 | def func4(arg: U[None, int]):
   |                ^^^^^^^^^^^^
help: Move `None` to the end of the type union
   |
19 | # snapshot: none-not-at-end-of-union
   - def func4(arg: U[None, int]):
20 + def func4(arg: U[int, None]):
21 |     ...
   |


error[RUF036]: `None` not at the end of the type union.
  --> src/mdtest_snippet.py:30:16
   |
30 | def func6(arg: U[None, None, int]):
   |                ^^^^^^^^^^^^^^^^^^
help: Move `None` to the end of the type union
   |
29 | # snapshot: none-not-at-end-of-union
   - def func6(arg: U[None, None, int]):
30 + def func6(arg: U[int, None, None]):
31 |     ...
   |
```

<!-- fmt:on -->

The fix is unsafe when it would remove a comment. Nested unions are reported without being flattened.

<!-- fmt:off -->

```py
# Comments in annotation (unsafe fix)
# snapshot: none-not-at-end-of-union
def func7() -> U[
    None,
    # comment
    int
]:
    ...


# Nested unions - no fix should be provided
# snapshot: none-not-at-end-of-union
def func8(x: None | U[None, int]):
    ...


# snapshot: none-not-at-end-of-union
def func10(x: U[int, U[None, list | set]]):
    ...
```

```snapshot
error[RUF036]: `None` not at the end of the type union.
  --> src/mdtest_snippet.py:34:16
   |
34 |   def func7() -> U[
   |  ________________^
35 | |     None,
36 | |     # comment
37 | |     int
38 | | ]:
   | |_^
help: Move `None` to the end of the type union
   |
33 | # snapshot: none-not-at-end-of-union
   - def func7() -> U[
   -     None,
   -     # comment
   -     int
   - ]:
34 + def func7() -> U[int, None]:
35 |     ...
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF036]: `None` not at the end of the type union.
  --> src/mdtest_snippet.py:44:14
   |
44 | def func8(x: None | U[None, int]):
   |              ^^^^^^^^^^^^^^^^^^^
help: Move `None` to the end of the type union


error[RUF036]: `None` not at the end of the type union.
  --> src/mdtest_snippet.py:49:15
   |
49 | def func10(x: U[int, U[None, list | set]]):
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Move `None` to the end of the type union
```

<!-- fmt:on -->

Separate parameter and return annotations are checked independently, and longer chains retain every non-`None` member.

<!-- fmt:off -->

```py
# Multiple annotations in the same function
# error: [none-not-at-end-of-union]
# error: [none-not-at-end-of-union]
def func11(x: None | int) -> None | int:
    ...


# 3+ member PEP 604 chains
# snapshot: none-not-at-end-of-union
def func13(arg: None | int | str):
    ...


# error: [none-not-at-end-of-union]
def func14(arg: None | int | str | bytes):
    ...
```

```snapshot
error[RUF036]: `None` not at the end of the type union.
  --> src/mdtest_snippet.py:60:17
   |
60 | def func13(arg: None | int | str):
   |                 ^^^^^^^^^^^^^^^^
help: Move `None` to the end of the type union
   |
59 | # snapshot: none-not-at-end-of-union
   - def func13(arg: None | int | str):
60 + def func13(arg: int | str | None):
61 |     ...
   |
```

<!-- fmt:on -->

Already ordered unions, a lone `None`, and single-element subscripts are accepted.

```py
# Ok
def good_func1(arg: int | None): ...


def good_func2() -> int | None: ...


def good_func3(arg: None): ...


def good_func4(arg: U[None]): ...


def good_func5(arg: U[int]): ...
```
