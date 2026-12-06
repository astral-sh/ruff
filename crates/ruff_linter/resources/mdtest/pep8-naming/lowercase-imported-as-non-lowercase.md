# `lowercase-imported-as-non-lowercase` (`N812`)

```toml
target-version = "py315"
lint.select = ["N812"]
```

## Import aliases

A lowercase name imported with a non-lowercase alias is reported. Both qualified imports and from
imports highlight the imported name together with the alias.

```py
# snapshot: lowercase-imported-as-non-lowercase
import modl.lowercase as Lower

# snapshot: lowercase-imported-as-non-lowercase
from mod import lowercase as Lowercase

# error: [lowercase-imported-as-non-lowercase] "Lowercase `another_lowercase` imported as non-lowercase `AnotherLowercase`"
from mod import another_lowercase as AnotherLowercase
```

```snapshot
error[N812]: Lowercase `lowercase` imported as non-lowercase `Lower`
 --> src/mdtest_snippet.py:2:8
  |
2 | import modl.lowercase as Lower
  |        ^^^^^^^^^^^^^^^^^^^^^^^


error[N812]: Lowercase `lowercase` imported as non-lowercase `Lowercase`
 --> src/mdtest_snippet.py:5:17
  |
5 | from mod import lowercase as Lowercase
  |                 ^^^^^^^^^^^^^^^^^^^^^^
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N812"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Names or aliases matching the configured patterns are exempt; other non-lowercase aliases are
reported.

```py
import mod.badallowed as badAllowed

# error: [lowercase-imported-as-non-lowercase] "Lowercase `stillbad` imported as non-lowercase `stillBad`"
import mod.stillbad as stillBad

from mod import badallowed as BadAllowed

# error: [lowercase-imported-as-non-lowercase] "Lowercase `stillbad` imported as non-lowercase `StillBad`"
from mod import stillbad as StillBad
```
