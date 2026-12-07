# `mixed-case-variable-in-global-scope` (`N816`)

```toml
target-version = "py315"
lint.select = ["N816"]
```

## Module-scope variables

Mixed-case module variables are reported, while lowercase names, constants, and recognized type
constructor assignments are accepted.

```py
import collections
from collections import namedtuple
from typing import NamedTuple, TypedDict

lower = 0
CONSTANT = 0
# snapshot: mixed-case-variable-in-global-scope
mixedCase = 0
# error: [mixed-case-variable-in-global-scope] "Variable `_mixedCase` in global scope should not be mixedCase"
_mixedCase = 0
# error: [mixed-case-variable-in-global-scope] "Variable `mixed_Case` in global scope should not be mixedCase"
mixed_Case = 0
myObj1 = collections.namedtuple("MyObj1", ["a", "b"])
myObj2 = namedtuple("MyObj2", ["a", "b"])
Employee = NamedTuple("Employee", [("name", str), ("id", int)])
Point2D = TypedDict("Point2D", {"in": int, "x-y": int})
```

```snapshot
error[N816]: Variable `mixedCase` in global scope should not be mixedCase
 --> src/mdtest_snippet.py:8:1
  |
8 | mixedCase = 0
  | ^^^^^^^^^
```

Module-level pattern captures are checked individually, including both names in an as pattern and
the mapping-rest name.

```py
# error: [mixed-case-variable-in-global-scope] "Variable `tP` in global scope should not be mixedCase"
tP = 0
match tP:
    # snapshot: mixed-case-variable-in-global-scope
    # snapshot: mixed-case-variable-in-global-scope
    case fN1 as fN2:  # N816 (both capture and alias)
        ...
    # snapshot: mixed-case-variable-in-global-scope
    case {"key": 1, **fN3}:  # N816 (mapping rest)
        ...
    case ok_name:
        ...
```

```snapshot
error[N816]: Variable `fN1` in global scope should not be mixedCase
  --> src/mdtest_snippet.py:22:10
   |
22 |     case fN1 as fN2:  # N816 (both capture and alias)
   |          ^^^


error[N816]: Variable `fN2` in global scope should not be mixedCase
  --> src/mdtest_snippet.py:22:17
   |
22 |     case fN1 as fN2:  # N816 (both capture and alias)
   |                 ^^^


error[N816]: Variable `fN3` in global scope should not be mixedCase
  --> src/mdtest_snippet.py:25:23
   |
25 |     case {"key": 1, **fN3}:  # N816 (mapping rest)
   |                       ^^^
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N816"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Matching ignore patterns exempt module variables; unmatched mixed-case names remain reported.

```py
badAllowed = 0
# error: [mixed-case-variable-in-global-scope] "Variable `stillBad` in global scope should not be mixedCase"
stillBad = 0

_badAllowed = 0
# error: [mixed-case-variable-in-global-scope] "Variable `_stillBad` in global scope should not be mixedCase"
_stillBad = 0

bad_Allowed = 0
# error: [mixed-case-variable-in-global-scope] "Variable `still_Bad` in global scope should not be mixedCase"
still_Bad = 0
```
