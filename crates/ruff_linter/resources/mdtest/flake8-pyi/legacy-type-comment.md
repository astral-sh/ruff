# `legacy-type-comment` (`PYI033`)

```toml
target-version = "py315"
lint.select = ["PYI033"]
```

## Type comments

Stub files use annotations instead of type comments. Ruff highlights the entire comment, including
any explanatory text after the type.

```pyi
from collections.abc import Sequence
from typing import TypeAlias
```

```pyi
# snapshot: legacy-type-comment
A: TypeAlias = None  # type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
```

```snapshot
error[PYI033]: Don't use type comments
 --> src/mdtest_snippet.pyi:4:22
  |
4 | A: TypeAlias = None  # type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
  |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# snapshot: legacy-type-comment
B: TypeAlias = None  # type: str  # And here's an extra comment about why it's that type  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
```

```snapshot
error[PYI033]: Don't use type comments
 --> src/mdtest_snippet.pyi:6:22
  |
6 | …one  # type: str  # And here's an extra comment about why it's that type  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Whitespace around the comment marker and `type:` does not prevent detection.

<!-- fmt:off -->

```pyi
# error: [legacy-type-comment]
C: TypeAlias = None  #type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
# error: [legacy-type-comment]
D: TypeAlias = None  #      type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
# snapshot: legacy-type-comment
E: TypeAlias = None#    type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
# error: [legacy-type-comment]
F: TypeAlias = None#type:int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
```

```snapshot
error[PYI033]: Don't use type comments
  --> src/mdtest_snippet.pyi:12:20
   |
12 | E: TypeAlias = None#    type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

Parameters and class attributes are checked too.

<!-- fmt:off -->

```pyi
def func(
    # snapshot: legacy-type-comment
    arg1,  # type: dict[str, int]  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
    # error: [legacy-type-comment]
    arg2  # type: Sequence[bytes]  # And here's some more info about this arg  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
): ...
```

```snapshot
error[PYI033]: Don't use type comments
  --> src/mdtest_snippet.pyi:17:12
   |
17 |     arg1,  # type: dict[str, int]  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

```pyi
class Foo:
    # snapshot: legacy-type-comment
    Attr: TypeAlias = None  # type: set[str]  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
```

```snapshot
error[PYI033]: Don't use type comments
  --> src/mdtest_snippet.pyi:23:29
   |
23 | …as = None  # type: set[str]  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

`type: ignore` directives and whole-line comments are accepted. A type comment is still reported
when its type expression cannot be parsed.

```pyi
G: TypeAlias = None  # type: ignore
H: TypeAlias = None  # type: ignore[attr-defined]
```

<!-- fmt:off -->

```pyi
I: TypeAlias = None  #type: ignore
J: TypeAlias = None  #      type: ignore
K: TypeAlias = None#    type: ignore
L: TypeAlias = None#type:ignore
```

<!-- fmt:on -->

```pyi
# Whole line commented out  # type: int
# snapshot: legacy-type-comment
M: TypeAlias = None  # type: can't parse me!
```

```snapshot
error[PYI033]: Don't use type comments
  --> src/mdtest_snippet.pyi:32:22
   |
32 | M: TypeAlias = None  # type: can't parse me!
   |                      ^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
class Bar:
    # error: [legacy-type-comment]
    N: TypeAlias = None  # type: can't parse me either!
    # This whole line is commented out and indented # type: str
```

## Stable and preview behavior

In a Python file, stable mode accepts a type comment and preview reports it.

```py
# error(preview): [legacy-type-comment]
value = 1  # type: int
```

## Python type comments

```toml
target-version = "py315"
lint.select = ["PYI033"]
lint.preview = true
```

In Python files, type comments are reported only in preview. The entire comment is highlighted,
including explanatory text following the type.

```py
# From https://github.com/PyCQA/flake8-pyi/blob/4212bec43dbc4020a59b90e2957c9488575e57ba/tests/type_comments.pyi

from collections.abc import Sequence
from typing import TypeAlias
```

<!-- fmt:off -->

```py
# error: 22 [legacy-type-comment] "Don't use type comments"
A: TypeAlias = None  # type: int  # error
# snapshot: legacy-type-comment
B: TypeAlias = None  # type: str  # And here's an extra comment about why it's that type  # error
# error: 22 [legacy-type-comment] "Don't use type comments"
C: TypeAlias = None  #type: int  # error
# error: 22 [legacy-type-comment] "Don't use type comments"
D: TypeAlias = None  #      type: int  # error
# error: 20 [legacy-type-comment] "Don't use type comments"
E: TypeAlias = None#    type: int  # error
# error: 20 [legacy-type-comment] "Don't use type comments"
F: TypeAlias = None#type:int  # error
```

```snapshot
error[PYI033]: Don't use type comments
 --> src/mdtest_snippet.py:8:22
  |
8 | B: TypeAlias = None  # type: str  # And here's an extra comment about why it's that type  # error
  |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

Type comments on parameters and class attributes are handled the same way.

<!-- fmt:off -->

```py
def func(
    # error: 12 [legacy-type-comment] "Don't use type comments"
    arg1,  # type: dict[str, int]  # error
    # error: 11 [legacy-type-comment] "Don't use type comments"
    arg2  # type: Sequence[bytes]  # And here's some more info about this arg  # error
): ...
```

<!-- fmt:on -->

```py
class Foo:
    # error: 29 [legacy-type-comment] "Don't use type comments"
    Attr: TypeAlias = None  # type: set[str]  # error
```

Type-ignore comments are accepted despite variations in spacing. Ruff also accepts an ordinary
comment that contains a later `# type:` sequence, but reports an invalid trailing type expression.

<!-- fmt:off -->

```py
G: TypeAlias = None  # type: ignore
H: TypeAlias = None  # type: ignore[attr-defined]
I: TypeAlias = None  #type: ignore
J: TypeAlias = None  #      type: ignore
K: TypeAlias = None#    type: ignore
L: TypeAlias = None#type:ignore
```

<!-- fmt:on -->

```py
# Whole line commented out  # type: int
# error: 22 [legacy-type-comment] "Don't use type comments"
M: TypeAlias = None  # type: can't parse me!


class Bar:
    # error: 26 [legacy-type-comment] "Don't use type comments"
    N: TypeAlias = None  # type: can't parse me either!
    # This whole line is commented out and indented # type: str
```
