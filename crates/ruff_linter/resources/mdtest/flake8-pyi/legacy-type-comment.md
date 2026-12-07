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
