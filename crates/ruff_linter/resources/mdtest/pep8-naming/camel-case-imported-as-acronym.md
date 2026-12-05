# `camel-case-imported-as-acronym` (`N817`)

```toml
target-version = "py315"
lint.select = ["N817"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

## Ignored import names

The configured `BA` acronym and matching names are exempt. Other acronym aliases are reported for both
qualified imports and from imports.

```py
import mod.BadAllowed as BA

# snapshot: camel-case-imported-as-acronym
import mod.StillBad as SB

from mod import BadAllowed as BA

# snapshot: camel-case-imported-as-acronym
from mod import StillBad as SB
```

```snapshot
error[N817]: CamelCase `StillBad` imported as acronym `SB`
 --> src/mdtest_snippet.py:4:8
  |
4 | import mod.StillBad as SB
  |        ^^^^^^^^^^^^^^^^^^


error[N817]: CamelCase `StillBad` imported as acronym `SB`
 --> src/mdtest_snippet.py:9:17
  |
9 | from mod import StillBad as SB
  |                 ^^^^^^^^^^^^^^
```
