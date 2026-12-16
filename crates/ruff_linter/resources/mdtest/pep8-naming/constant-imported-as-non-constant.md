# `constant-imported-as-non-constant` (`N811`)

```toml
target-version = "py315"
lint.select = ["N811"]
```

## Import aliases

An uppercase name imported under a non-constant alias is reported. The highlighted range covers the
imported name and its alias for both `import` and `from` statements.

```py
# snapshot: constant-imported-as-non-constant
import mod.CONST as const
```

```snapshot
error[N811]: Constant `CONST` imported as non-constant `const`
 --> src/mdtest_snippet.py:2:8
  |
2 | import mod.CONST as const
  |        ^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: constant-imported-as-non-constant
from mod import CONSTANT as constant
```

```snapshot
error[N811]: Constant `CONSTANT` imported as non-constant `constant`
 --> src/mdtest_snippet.py:4:17
  |
4 | from mod import CONSTANT as constant
  |                 ^^^^^^^^^^^^^^^^^^^^
```

Other uppercase names, including single-letter names aliased in lowercase, are reported as well.

```py
# error: [constant-imported-as-non-constant] "Constant `ANOTHER_CONSTANT` imported as non-constant `another_constant`"
from mod import ANOTHER_CONSTANT as another_constant

# error: [constant-imported-as-non-constant] "Constant `CON` imported as non-constant `c`"
import mod.CON as c

# error: [constant-imported-as-non-constant] "Constant `C` imported as non-constant `c`"
from mod import C as c
```

A single uppercase letter is ambiguous: it may denote a class, so a CamelCase alias is accepted.

```py
import django.db.models.Q as Query1
from django.db.models import Q as Query2
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N811"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Configured patterns suppress imports whose original name or alias matches; other aliases are still
reported.

```py
import mod.BAD_ALLOWED as badAllowed

# error: [constant-imported-as-non-constant] "Constant `STILL_BAD` imported as non-constant `stillBad`"
import mod.STILL_BAD as stillBad

from mod import BAD_ALLOWED as badAllowed

# error: [constant-imported-as-non-constant] "Constant `STILL_BAD` imported as non-constant `stillBad`"
from mod import STILL_BAD as stillBad
```
