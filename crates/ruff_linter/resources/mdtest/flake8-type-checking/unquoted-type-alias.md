# `unquoted-type-alias` (`TC007`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["TC007", "TC008"]
```

Both alias rules are enabled so that quoting and unquoting fixes must converge.

## Runtime aliases

A legacy `TypeAlias` must quote a name that is available only during type checking. Runtime names are accepted.

```py
from __future__ import annotations

from typing import Dict, TypeAlias, TYPE_CHECKING

if TYPE_CHECKING:
    from typing import Dict

    from foo import Foo

    OptStr: TypeAlias = str | None
    Bar: TypeAlias = Foo[int]

a: TypeAlias = int  # OK
b: TypeAlias = Dict  # OK
# snapshot: unquoted-type-alias
c: TypeAlias = Foo  # TC007
```

```snapshot
error[TC007]: Add quotes to type alias
  --> src/mdtest_snippet.py:16:16
   |
16 | c: TypeAlias = Foo  # TC007
   |                ^^^
help: Add quotes
   |
15 | # snapshot: unquoted-type-alias
   - c: TypeAlias = Foo  # TC007
16 + c: TypeAlias = "Foo"  # TC007
17 | # snapshot: unquoted-type-alias
   |
note: This is an unsafe fix and may change runtime behavior
```

A union is quoted as a whole. Each unavailable name in a union receives its own diagnostic, with the same fix.

```py
# snapshot: unquoted-type-alias
d: TypeAlias = Foo | None  # TC007
# error: 16 [unquoted-type-alias]
e: TypeAlias = OptStr  # TC007
# error: 16 [unquoted-type-alias]
f: TypeAlias = Bar  # TC007
# snapshot: unquoted-type-alias
# snapshot: unquoted-type-alias
g: TypeAlias = Foo | Bar  # TC007 x2
```

```snapshot
error[TC007]: Add quotes to type alias
  --> src/mdtest_snippet.py:18:16
   |
18 | d: TypeAlias = Foo | None  # TC007
   |                ^^^
help: Add quotes
   |
17 | # snapshot: unquoted-type-alias
   - d: TypeAlias = Foo | None  # TC007
18 + d: TypeAlias = "Foo | None"  # TC007
19 | # error: 16 [unquoted-type-alias]
   |
note: This is an unsafe fix and may change runtime behavior

error[TC007]: Add quotes to type alias
  --> src/mdtest_snippet.py:25:16
   |
25 | g: TypeAlias = Foo | Bar  # TC007 x2
   |                ^^^
help: Add quotes
   |
24 | # snapshot: unquoted-type-alias
   - g: TypeAlias = Foo | Bar  # TC007 x2
25 + g: TypeAlias = "Foo | Bar"  # TC007 x2
26 | # snapshot: unquoted-type-alias
   |
note: This is an unsafe fix and may change runtime behavior

error[TC007]: Add quotes to type alias
  --> src/mdtest_snippet.py:25:22
   |
25 | g: TypeAlias = Foo | Bar  # TC007 x2
   |                      ^^^
help: Add quotes
   |
24 | # snapshot: unquoted-type-alias
   - g: TypeAlias = Foo | Bar  # TC007 x2
25 + g: TypeAlias = "Foo | Bar"  # TC007 x2
26 | # snapshot: unquoted-type-alias
   |
note: This is an unsafe fix and may change runtime behavior
```

For a subscript, Ruff quotes the full alias expression.

```py
# snapshot: unquoted-type-alias
h: TypeAlias = Foo[str]  # TC007
```

```snapshot
error[TC007]: Add quotes to type alias
  --> src/mdtest_snippet.py:27:16
   |
27 | h: TypeAlias = Foo[str]  # TC007
   |                ^^^
help: Add quotes
   |
26 | # snapshot: unquoted-type-alias
   - h: TypeAlias = Foo[str]  # TC007
27 + h: TypeAlias = "Foo[str]"  # TC007
28 | # snapshot: unquoted-type-alias
   |
note: This is an unsafe fix and may change runtime behavior
```

A comment inside a continued alias is removed by the unsafe fix.

<!-- fmt:off -->

```py
# snapshot: unquoted-type-alias
i: TypeAlias = (Foo |  # TC007 x2 (fix removes comment currently)
    # error: 5 [unquoted-type-alias]
    Bar)
```

```snapshot
error[TC007]: Add quotes to type alias
  --> src/mdtest_snippet.py:29:17
   |
29 | i: TypeAlias = (Foo |  # TC007 x2 (fix removes comment currently)
   |                 ^^^
help: Add quotes
   |
28 | # snapshot: unquoted-type-alias
   - i: TypeAlias = (Foo |  # TC007 x2 (fix removes comment currently)
   -     # error: 5 [unquoted-type-alias]
   -     Bar)
29 + i: TypeAlias = ("Foo | Bar")
30 | type C = Foo  # OK
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

PEP 695 aliases evaluate lazily and accept the same unquoted names.

```py
type C = Foo  # OK
type D = Foo | None  # OK
type E = OptStr  # OK
type F = Bar  # OK
type G = Foo | Bar  # OK
type H = Foo[str]  # OK
type I = (
    Foo  # OK
    | Bar
)
```

## Escape sequences in the quoted alias

Quoting an alias that contains an escape sequence leaves a backslash in the forward reference, which
tools like ty can't analyze. The fix is display-only in that case.

```py
from __future__ import annotations

from typing import Literal, TypeAlias, TYPE_CHECKING

if TYPE_CHECKING:
    from foo import Foo

# snapshot: unquoted-type-alias
j: TypeAlias = Foo | Literal["\n"]  # TC007
```

```snapshot
error[TC007]: Add quotes to type alias
 --> src/mdtest_snippet.py:9:16
  |
9 | j: TypeAlias = Foo | Literal["\n"]  # TC007
  |                ^^^
help: Add quotes
  |
8 | # snapshot: unquoted-type-alias
  - j: TypeAlias = Foo | Literal["\n"]  # TC007
9 + j: TypeAlias = "Foo | Literal['\\n']"  # TC007
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```
