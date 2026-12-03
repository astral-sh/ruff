# `unused-import` (`F401`)

```toml
target-version = "py315"

[lint]
select = ["F401"]
```

## Standard-library generic types

For standard-library generic types such as `slice` and `frozendict`, Ruff visits subscript arguments as
type expressions. Names in quoted annotations therefore mark their imports as used.

```py
from decimal import Decimal  # ok
from fractions import Fraction  # ok

DecimalSlice = slice["Decimal"]
FractionMap = frozendict[str, "Fraction"]
```

## Other subscription arguments

For an arbitrary subscription such as `foo["Decimal"]`, the string argument is not treated as a type
expression. The import of `Decimal` is therefore unused.

```py
from decimal import Decimal  # error: [unused-import]

from somewhere import foo

NotAnAlias = foo["Decimal"]
```

## Imports before a continued statement

When an unused import precedes another statement on the same logical line, the fix removes the import and moves the remaining statement into the surrounding suite. The semicolon can appear before or after the explicit line continuation.

<!-- fmt:off -->

```py
if True:
    # snapshot: unused-import
    import foo3; \
x = 1
```

```snapshot
error[F401]: `foo3` imported but unused
 --> src/mdtest_snippet.py:3:12
  |
3 |     import foo3; \
  |            ^^^^
help: Remove unused import: `foo3`
  |
2 |     # snapshot: unused-import
  -     import foo3; \
  - x = 1
3 +     x = 1
4 | if True:
  |
```

```py
if True:
    # snapshot: unused-import
    import foo4 \
        ; x = 1
```

```snapshot
error[F401]: `foo4` imported but unused
 --> src/mdtest_snippet.py:7:12
  |
7 |     import foo4 \
  |            ^^^^
help: Remove unused import: `foo4`
  |
6 |     # snapshot: unused-import
  -     import foo4 \
  -         ; x = 1
7 +     x = 1
  |
```

<!-- fmt:on -->
