# `mixed-case-variable-in-class-scope` (`N815`)

```toml
target-version = "py315"
lint.select = ["N815"]
```

## Class-scope variables

Mixed-case class attributes are reported; lowercase names, constants, and recognized type
constructor assignments are accepted.

```py
import collections
from collections import namedtuple
from typing import NamedTuple, TypedDict


class C:
    lower = 0
    CONSTANT = 0
    # snapshot: mixed-case-variable-in-class-scope
    mixedCase = 0

    # error: [mixed-case-variable-in-class-scope] "Variable `_mixedCase` in class scope should not be mixedCase"
    _mixedCase = 0

    # error: [mixed-case-variable-in-class-scope] "Variable `mixed_Case` in class scope should not be mixedCase"
    mixed_Case = 0
    myObj1 = collections.namedtuple("MyObj1", ["a", "b"])
    myObj2 = namedtuple("MyObj2", ["a", "b"])
    Employee = NamedTuple("Employee", [("name", str), ("id", int)])
    Point2D = TypedDict("Point2D", {"in": int, "x-y": int})
```

```snapshot
error[N815]: Variable `mixedCase` in class scope should not be mixedCase
  --> src/mdtest_snippet.py:10:5
   |
10 |     mixedCase = 0
   |     ^^^^^^^^^
```

Attributes on resolved `TypedDict` classes and their subclasses are exempt.

```py
class D(TypedDict):
    lower: int
    CONSTANT: str
    mixedCase: bool
    _mixedCase: list
    mixed_Case: set


class E(D):
    lower: int
    CONSTANT: str
    mixedCase: bool
    _mixedCase: list
    mixed_Case: set
```

Pattern captures in a class body are checked individually, including capture and as-pattern names on
the same line.

```py
class F:
    # error: [mixed-case-variable-in-class-scope] "Variable `tP` in class scope should not be mixedCase"
    tP = 0
    match tP:
        # snapshot: mixed-case-variable-in-class-scope
        case int(fN):  # N815
            ...
        # snapshot: mixed-case-variable-in-class-scope
        # snapshot: mixed-case-variable-in-class-scope
        case fN2 as fN3:  # N815 (both capture and alias)
            ...
        case ok_name:
            ...
```

```snapshot
error[N815]: Variable `fN` in class scope should not be mixedCase
  --> src/mdtest_snippet.py:40:18
   |
40 |         case int(fN):  # N815
   |                  ^^


error[N815]: Variable `fN2` in class scope should not be mixedCase
  --> src/mdtest_snippet.py:44:14
   |
44 |         case fN2 as fN3:  # N815 (both capture and alias)
   |              ^^^


error[N815]: Variable `fN3` in class scope should not be mixedCase
  --> src/mdtest_snippet.py:44:21
   |
44 |         case fN2 as fN3:  # N815 (both capture and alias)
   |                     ^^^
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N815"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Ignore patterns exempt matching class attribute names.

```py
class C:
    badAllowed = 0

    # error: [mixed-case-variable-in-class-scope] "Variable `stillBad` in class scope should not be mixedCase"
    stillBad = 0

    _badAllowed = 0

    # error: [mixed-case-variable-in-class-scope] "Variable `_stillBad` in class scope should not be mixedCase"
    _stillBad = 0

    bad_Allowed = 0

    # error: [mixed-case-variable-in-class-scope] "Variable `still_Bad` in class scope should not be mixedCase"
    still_Bad = 0
```

An unresolved `TypedDict` base does not grant the `TypedDict` exemption; unmatched annotated attributes
are reported.

```py
class D(TypedDict):
    badAllowed: bool
    # snapshot: mixed-case-variable-in-class-scope
    stillBad: bool

    _badAllowed: list

    # error: [mixed-case-variable-in-class-scope] "Variable `_stillBad` in class scope should not be mixedCase"
    _stillBad: list

    bad_Allowed: set

    # error: [mixed-case-variable-in-class-scope] "Variable `still_Bad` in class scope should not be mixedCase"
    still_Bad: set
```

```snapshot
error[N815]: Variable `stillBad` in class scope should not be mixedCase
  --> src/mdtest_snippet.py:19:5
   |
19 |     stillBad: bool
   |     ^^^^^^^^
```
