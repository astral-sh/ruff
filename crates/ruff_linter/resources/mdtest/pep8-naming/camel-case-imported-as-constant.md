# `camel-case-imported-as-constant` (`N814`)

```toml
target-version = "py315"
lint.select = ["N814"]
```

## Import aliases

A mixed-case name imported under a constant-style alias is reported.

```py
# snapshot: camel-case-imported-as-constant
import mod.Camel as CAMEL

# snapshot: camel-case-imported-as-constant
from mod import CamelCase as CAMELCASE

# error: [camel-case-imported-as-constant] "Camelcase `AnotherCamelCase` imported as constant `ANOTHER_CAMELCASE`"
from mod import AnotherCamelCase as ANOTHER_CAMELCASE
```

```snapshot
error[N814]: Camelcase `Camel` imported as constant `CAMEL`
 --> src/mdtest_snippet.py:2:8
  |
2 | import mod.Camel as CAMEL
  |        ^^^^^^^^^^^^^^^^^^


error[N814]: Camelcase `CamelCase` imported as constant `CAMELCASE`
 --> src/mdtest_snippet.py:5:17
  |
5 | from mod import CamelCase as CAMELCASE
  |                 ^^^^^^^^^^^^^^^^^^^^^^
```

Single-letter acronym aliases are accepted.

```py
import mod.AppleFruit as A
from mod import BananaFruit as B
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N814"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Matching original names or aliases are ignored; the other constant-style aliases are reported.

```py
import mod.BadAllowed as BADALLOWED

# error: [camel-case-imported-as-constant] "Camelcase `StillBad` imported as constant `STILLBAD`"
import mod.StillBad as STILLBAD

from mod import BadAllowed as BADALLOWED

# error: [camel-case-imported-as-constant] "Camelcase `StillBad` imported as constant `STILLBAD`"
from mod import StillBad as STILLBAD

from mod import BadAllowed as BAD_ALLOWED

# error: [camel-case-imported-as-constant] "Camelcase `StillBad` imported as constant `STILL_BAD`"
from mod import StillBad as STILL_BAD
```
