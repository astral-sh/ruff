# `camel-case-imported-as-lowercase` (`N813`)

```toml
target-version = "py315"
lint.select = ["N813"]
```

## Import aliases

A mixed-case name imported under a lowercase alias is reported for both qualified imports and from
imports.

```py
# snapshot: camel-case-imported-as-lowercase
import mod.Camel as camel

# snapshot: camel-case-imported-as-lowercase
from mod import CamelCase as camelcase

# error: [camel-case-imported-as-lowercase] "Camelcase `AnotherCamelCase` imported as lowercase `another_camelcase`"
from mod import AnotherCamelCase as another_camelcase
```

```snapshot
error[N813]: Camelcase `Camel` imported as lowercase `camel`
 --> src/mdtest_snippet.py:2:8
  |
2 | import mod.Camel as camel
  |        ^^^^^^^^^^^^^^^^^^


error[N813]: Camelcase `CamelCase` imported as lowercase `camelcase`
 --> src/mdtest_snippet.py:5:17
  |
5 | from mod import CamelCase as camelcase
  |                 ^^^^^^^^^^^^^^^^^^^^^^
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N813"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Ignore patterns exempt matching original names or aliases. Other lowercase aliases are reported,
with or without an underscore.

```py
import mod.BadAllowed as badallowed

# error: [camel-case-imported-as-lowercase] "Camelcase `stillBad` imported as lowercase `stillbad`"
import mod.stillBad as stillbad

from mod import BadAllowed as badallowed

# error: [camel-case-imported-as-lowercase] "Camelcase `StillBad` imported as lowercase `stillbad`"
from mod import StillBad as stillbad

from mod import BadAllowed as bad_allowed

# error: [camel-case-imported-as-lowercase] "Camelcase `StillBad` imported as lowercase `still_bad`"
from mod import StillBad as still_bad
```
