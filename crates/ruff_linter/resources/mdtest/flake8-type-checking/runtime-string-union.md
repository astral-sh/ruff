# `runtime-string-union` (`TC010`)

```toml
target-version = "py313"

[lint]
preview = true
select = ["TC010"]
```

## Escape sequences in the extended quotes

Extending the quotes around a union that contains an escape sequence leaves a backslash in the
forward reference, which tools like ty can't analyze. The fix is display-only in that case.

```py
from typing import Literal, TYPE_CHECKING

if TYPE_CHECKING:
    from foo import Foo

a: "Foo" | Literal["\n"]  # snapshot: runtime-string-union
b: "Foo" | Literal["'"]  # snapshot: runtime-string-union
```

```snapshot
error[TC010]: Invalid string member in `X | Y`-style union type
 --> src/mdtest_snippet.py:6:4
  |
6 | a: "Foo" | Literal["\n"]  # snapshot: runtime-string-union
  |    ^^^^^
help: Extend quotes
  |
5 |
  - a: "Foo" | Literal["\n"]  # snapshot: runtime-string-union
6 + a: "Foo | Literal['\\n']"  # snapshot: runtime-string-union
7 | b: "Foo" | Literal["'"]  # snapshot: runtime-string-union
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

error[TC010]: Invalid string member in `X | Y`-style union type
 --> src/mdtest_snippet.py:7:4
  |
7 | b: "Foo" | Literal["'"]  # snapshot: runtime-string-union
  |    ^^^^^
help: Extend quotes
  |
6 | a: "Foo" | Literal["\n"]  # snapshot: runtime-string-union
  - b: "Foo" | Literal["'"]  # snapshot: runtime-string-union
7 + b: "Foo | Literal[\"'\"]"  # snapshot: runtime-string-union
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## No escape sequence

The fix stays safe when the extended quotes don't need an escape sequence.

```py
from typing import Literal, TYPE_CHECKING

if TYPE_CHECKING:
    from foo import Foo

a: "Foo" | Literal["n"]  # snapshot: runtime-string-union
```

```snapshot
error[TC010]: Invalid string member in `X | Y`-style union type
 --> src/mdtest_snippet.py:6:4
  |
6 | a: "Foo" | Literal["n"]  # snapshot: runtime-string-union
  |    ^^^^^
help: Extend quotes
  |
5 |
  - a: "Foo" | Literal["n"]  # snapshot: runtime-string-union
6 + a: "Foo | Literal['n']"  # snapshot: runtime-string-union
  |
```
