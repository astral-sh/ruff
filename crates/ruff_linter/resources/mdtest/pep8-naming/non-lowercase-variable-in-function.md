# `non-lowercase-variable-in-function` (`N806`)

```toml
target-version = "py315"
lint.select = ["N806"]
```

## Function-local names

Local assignments use lowercase names. Global declarations, recognized type constructors, and type
aliases are accepted.

```py
import collections
from collections import namedtuple
from typing import Type, TypeAlias, TypeVar, NewType, NamedTuple, TypedDict

GLOBAL: str = "foo"


def assign():
    global GLOBAL
    GLOBAL = "bar"
    lower = 0
    # snapshot: non-lowercase-variable-in-function
    Camel = 0
    # error: [non-lowercase-variable-in-function] "Variable `CONSTANT` in function should be lowercase"
    CONSTANT = 0
    _ = 0

    MyObj1 = collections.namedtuple("MyObj1", ["a", "b"])
    MyObj2 = namedtuple("MyObj12", ["a", "b"])

    T = TypeVar("T")
    UserId = NewType("UserId", int)

    Employee = NamedTuple("Employee", [("name", str), ("id", int)])

    Point2D = TypedDict("Point2D", {"in": int, "x-y": int})

    IntOrStr: TypeAlias = int | str

    type MyInt = int
```

```snapshot
error[N806]: Variable `Camel` in function should be lowercase
  --> src/mdtest_snippet.py:13:5
   |
13 |     Camel = 0
   |     ^^^^^
```

Assignments to names declared global remain exempt in augmented assignments and loops.

```py
def aug_assign(rank, world_size):
    global CURRENT_PORT

    CURRENT_PORT += 1
    if CURRENT_PORT > MAX_PORT:
        CURRENT_PORT = START_PORT


def loop_assign():
    global CURRENT_PORT
    for CURRENT_PORT in range(5):
        pass
```

Django model lookups and `import_string` calls accept matching type names. Mismatching or missing
model names and `import_string` calls without a matching literal are reported; an annotated model
lookup with a dynamic name is accepted.

```py
def model_assign() -> None:
    # snapshot: non-lowercase-variable-in-function
    Bad = apps.get_model("zerver", "Stream")  # N806
    Attachment = apps.get_model("zerver", "Attachment")  # OK
    Recipient = apps.get_model("zerver", model_name="Recipient")  # OK
    Address: Type = apps.get_model("zerver", "Address")  # OK

    from django.utils.module_loading import import_string

    # snapshot: non-lowercase-variable-in-function
    Bad = import_string("django.core.exceptions.ValidationError")  # N806
    ValidationError = import_string("django.core.exceptions.ValidationError")  # OK

    # error: [non-lowercase-variable-in-function] "Variable `Bad` in function should be lowercase"
    Bad = apps.get_model()  # N806
    # error: [non-lowercase-variable-in-function] "Variable `Bad` in function should be lowercase"
    Bad = apps.get_model(model_name="Stream")  # N806

    Address: Type = apps.get_model("zerver", variable)  # OK
    # snapshot: non-lowercase-variable-in-function
    ValidationError = import_string(variable)  # N806
```

```snapshot
error[N806]: Variable `Bad` in function should be lowercase
  --> src/mdtest_snippet.py:45:5
   |
45 |     Bad = apps.get_model("zerver", "Stream")  # N806
   |     ^^^


error[N806]: Variable `Bad` in function should be lowercase
  --> src/mdtest_snippet.py:53:5
   |
53 |     Bad = import_string("django.core.exceptions.ValidationError")  # N806
   |     ^^^


error[N806]: Variable `ValidationError` in function should be lowercase
  --> src/mdtest_snippet.py:63:5
   |
63 |     ValidationError = import_string(variable)  # N806
   |     ^^^^^^^^^^^^^^^
```

Capture names in match patterns are checked individually, including class, star, mapping-value, and
as-pattern captures.

```py
def match_case_names(x):
    match x:
        # snapshot: non-lowercase-variable-in-function
        case BadName:  # N806
            ...
        # snapshot: non-lowercase-variable-in-function
        case int(GoodName):  # N806 (capture in class pattern)
            ...
        # snapshot: non-lowercase-variable-in-function
        case [*Rest]:  # N806 (star pattern)
            ...
        # snapshot: non-lowercase-variable-in-function
        # snapshot: non-lowercase-variable-in-function
        case {"key": Val} as Alias:  # N806 (mapping value + as pattern)
            ...
        case ok_name:  # OK
            ...
        case _:  # OK
            ...
```

```snapshot
error[N806]: Variable `BadName` in function should be lowercase
  --> src/mdtest_snippet.py:67:14
   |
67 |         case BadName:  # N806
   |              ^^^^^^^


error[N806]: Variable `GoodName` in function should be lowercase
  --> src/mdtest_snippet.py:70:18
   |
70 |         case int(GoodName):  # N806 (capture in class pattern)
   |                  ^^^^^^^^


error[N806]: Variable `Rest` in function should be lowercase
  --> src/mdtest_snippet.py:73:16
   |
73 |         case [*Rest]:  # N806 (star pattern)
   |                ^^^^


error[N806]: Variable `Val` in function should be lowercase
  --> src/mdtest_snippet.py:77:22
   |
77 |         case {"key": Val} as Alias:  # N806 (mapping value + as pattern)
   |                      ^^^


error[N806]: Variable `Alias` in function should be lowercase
  --> src/mdtest_snippet.py:77:30
   |
77 |         case {"key": Val} as Alias:  # N806 (mapping value + as pattern)
   |                              ^^^^^
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N806"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Matching ignore patterns exempt local names; unmatched mixed-case and uppercase names are reported.

```py
def assign():
    badAllowed = 0
    # error: [non-lowercase-variable-in-function] "Variable `stillBad` in function should be lowercase"
    stillBad = 0

    BAD_ALLOWED = 0
    # error: [non-lowercase-variable-in-function] "Variable `STILL_BAD` in function should be lowercase"
    STILL_BAD = 0
```
