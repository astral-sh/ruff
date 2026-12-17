# Non-exhaustive match statements

The `non-exhaustive-match` rule detects `match` statements that may not handle every possible
subject value. It can alert developers when, for example, a newly added enum member would otherwise
go unhandled.

Where possible, we try to identify exactly which values are not handled in the `match`, and ideally
we also provide an autofix.

```toml
[environment]
python-version = "3.11"

[rules]
non-exhaustive-match = "error"
# enabled in this file to demonstrate how the two rules interact
redundant-condition-strict = "error"
```

## Diagnostics

### A missing case

Here, if `value` is `"green"`, the function falls through the `match` without running any `case`
body.

```py
from typing import Literal

def describe(value: Literal["red", "green"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "red":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `"green"` is not covered
 --> src/mdtest_snippet.py:4:11
  |
4 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Literal["red", "green"]`
help: Add a `case` branch for the remaining value
  |
5 |         case "red":
  -             pass
6 +             pass
7 +         case "green":
8 +             raise NotImplementedError("TODO")
  |
note: This is an unsafe fix and may change runtime behavior
```

### Concise diagnostics

There may be one missing value, a few, or too many to list comfortably in a concise diagnostic.

```py
from enum import Enum
from typing import Any, Literal, TypeVar

def one_value(value: Literal[1, 2]) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: value `2` is not covered"
    match value:
        case 1:
            pass

def none(value: Literal[1] | None) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: `None` is not covered"
    match value:
        case 1:
            pass

def several_values(value: Literal[1, 2, 3]) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: values `2` and `3` are not covered"
    match value:
        case 1:
            pass

def many_values(value: Literal[0, 1, 2, 3, 4]) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: values `1`, `2`, `3` and 1 more are not covered"
    match value:
        case 0:
            pass
```

The following regression test checks that we list each missing value only once. An early version of
this rule reported that "values `True`, `False` and `True` are not covered". We counted `True` once
for the `bool` bound on `T` and again for `Literal[True]`.

```py
T = TypeVar("T", bound=bool)

def overlapping(value: T | Literal[True] | None) -> None:
    # error: [non-exhaustive-match] "values `True` and `False` are not covered"
    match value:
        case None:
            pass
```

The missing value can also be an enum member.

```py
class Color(Enum):
    RED = 1
    BLUE = 2

def enum(value: Color) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: enum variant `Color.BLUE` is not covered"
    match value:
        case Color.RED:
            pass
```

We use a union here to show that ty narrows the type of `value` from `int | str` to `str` when the
first `case` fails to match. The diagnostic uses this narrowed type to describe all the missing
values, even though there are infinitely many.

```py
def open_type(value: int | str) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: objects of type `str` are not covered"
    match value:
        case int():
            pass
```

The subject can also have a dynamic type, either explicitly (`Any`) or implicitly (`Unknown`).

```py
def dynamic(value: Any) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: subject has type `Any`"
    match value:
        case 1:
            pass

def unknown(value) -> None:
    # error: [non-exhaustive-match] "Match is not exhaustive: subject has type `Unknown`"
    match value:
        case 1:
            pass
```

## Pattern coverage

### OR patterns

An OR pattern can cover several values in a single `case`. Here `case "red" | "green"` leaves only
`"blue"` to handle.

```py
from typing import Literal

def incomplete(value: Literal["red", "green", "blue"]) -> None:
    match value:  # error: [non-exhaustive-match]
        case "red" | "green":
            pass

def complete(value: Literal["red", "green", "blue"]) -> None:
    match value:  # ok
        case "red" | "green":
            pass
        case "blue":
            pass
```

### Literal patterns

`case True` and `case False` compare by identity. Numeric literal patterns compare by equality, so
`case 1` and `case 0` also cover both values of `bool`.

```py
def booleans(value: bool) -> None:
    match value:  # ok
        case True:
            pass
        case False:
            pass

def boolean_values_as_integers(value: bool) -> None:
    match value:  # ok
        case 1:
            pass
        case 0:
            pass
```

`Literal[1]` and `Literal[True]` are distinct types, so ty reports both missing values. Since
`True == 1`, a single `case 1` handles both. A second branch for `True` would be unreachable.

```py
from typing import Literal

def missing_one_and_true(value: Literal[1, True, 2]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 2:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `1` and `True` are not covered
  --> src/mdtest_snippet.py:17:11
   |
17 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[1, 2, True]`
help: Add a `case` branch for the remaining values
   |
19 |             pass
20 +         case 1:
21 +             raise NotImplementedError("TODO")
22 | def missing_false_and_zero(value: Literal[False, 0, 2]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

`case False` would miss `0`, whereas `case 0` matches both `0` and `False`. So ty suggests only
`case 0` even when `False` comes first in `Literal`.

```py
def missing_false_and_zero(value: Literal[False, 0, 2]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 2:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `False` and `0` are not covered
  --> src/mdtest_snippet.py:21:11
   |
21 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[False, 0, 2]`
help: Add a `case` branch for the remaining values
   |
22 |         case 2:
   -             pass
23 +             pass
24 +         case 0:
25 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Enum members that compare equal to other literals

`Code.ONE` and `1` have distinct types, so ty reports both missing values. Since `Code.ONE == 1`,
`case Code.ONE` handles both. A separate `case 1` would be unreachable.

```py
from enum import IntEnum, StrEnum
from typing import Literal

class Code(IntEnum):
    ONE = 1

def missing_number(value: Code | Literal[1] | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `Code.ONE` and `1` are not covered
 --> src/mdtest_snippet.py:8:11
  |
5 |     ONE = 1
  |     --- enum variant `Code.ONE` is not covered
6 |
7 | def missing_number(value: Code | Literal[1] | None) -> None:
8 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Code | Literal[1] | None`
help: Add a `case` branch for the remaining values
   |
10 |             pass
11 +         case Code.ONE:
12 +             raise NotImplementedError("TODO")
13 | class Color(StrEnum):
   |
note: This is an unsafe fix and may change runtime behavior
```

The same applies to a `StrEnum` and a string literal. Here the string comes first in the union, so
ty keeps `case "red"`, which also matches `Color.RED`.

```py
class Color(StrEnum):
    RED = "red"

def missing_string(value: Literal["red"] | Color | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `"red"` and `Color.RED` are not covered
  --> src/mdtest_snippet.py:15:11
   |
12 |     RED = "red"
   |     --- enum variant `Color.RED` is not covered
13 |
14 | def missing_string(value: Literal["red"] | Color | None) -> None:
15 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal["red"] | Color | None`
help: Add a `case` branch for the remaining values
   |
16 |         case None:
   -             pass
17 +             pass
18 +         case "red":
19 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Equal enum members and literals with a bounded type variable

`case 1` matches both `1` and `Code.ONE` at runtime. When `Code.ONE` comes from the bound of `T`, ty
would still report `Code.ONE` as missing after adding `case 1`, so it suggests a wildcard.

```py
from enum import IntEnum
from typing import Literal, TypeVar

class Code(IntEnum):
    ONE = 1
    TWO = 2

T = TypeVar("T", bound=Code)

def describe(value: Literal[1] | T) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Code.TWO:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `1` and `Code.ONE` are not covered
  --> src/mdtest_snippet.py:11:11
   |
11 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[1] | T@describe`
   |
  ::: src/mdtest_snippet.py:5:5
   |
 5 |     ONE = 1
   |     --- enum variant `Code.ONE` is not covered
help: Add a `case` branch for the remaining values
   |
12 |         case Code.TWO:
   -             pass
13 +             pass
14 +         case _:
15 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Enums with custom equality

A pattern like `case E.A` compares the subject to `E.A` using `==`. Here the return type of `__eq__`
is just `bool`, so ty cannot prove that even `E.A == E.A` is true. Adding a branch for each member
would leave the same diagnostic, so ty suggests a wildcard.

```py
from enum import Enum

class E(Enum):
    A = 1
    B = 2

    def __eq__(self, other: object) -> bool:
        return self is other

def custom_equality(value: E | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `E.A` and `E.B` are not covered
  --> src/mdtest_snippet.py:11:11
   |
11 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `E | None`
   |
  ::: src/mdtest_snippet.py:4:5
   |
 4 |     A = 1
   |     - enum variant `E.A` is not covered
 5 |     B = 2
   |     - enum variant `E.B` is not covered
help: Add a `case` branch for the remaining values
   |
12 |         case None:
   -             pass
13 +             pass
14 +         case _:
15 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Wildcard and capture patterns

Unguarded wildcard and capture patterns handle every remaining value.

```py
def wildcard(value: str) -> None:
    match value:  # ok
        case "red":
            pass
        case _:
            pass

def capture(value: str) -> None:
    match value:  # ok
        case captured:
            print(captured)
```

A wildcard covers any value, even when the subject has type `Any`.

```py
from typing import Any

def dynamic(value: Any) -> None:
    match value:  # ok
        case _:
            pass
```

### Enum aliases

`Color.CRIMSON` and `Color.RED` are the same member in this example, so a `case` for either name
covers both.

```py
from enum import Enum

class Color(Enum):
    RED = 1
    CRIMSON = 1
    GREEN = 2
    BLUE = 3

def incomplete(value: Color) -> None:
    match value:  # error: [non-exhaustive-match]
        case Color.RED:
            pass

def complete(value: Color) -> None:
    match value:  # ok
        case Color.RED | Color.GREEN:
            pass
        case Color.BLUE:
            pass

def alias(value: Color) -> None:
    match value:  # ok
        case Color.CRIMSON | Color.GREEN:
            pass
        case Color.BLUE:
            pass
```

### Class patterns and unions

`int() | str()` covers every value of `int | str`. After the `isinstance` check narrows the subject
to `int` here, `case int()` alone is exhaustive.

```py
def complete(value: int | str) -> None:
    match value:  # ok
        case int() | str():
            pass

def already_narrowed(value: int | str) -> None:
    if isinstance(value, int):
        match value:  # ok
            case int():
                pass
```

For an `int` subject, `case 1` matches both `1` and `True` but leaves other integers unhandled.

```py
def open_type(value: int) -> None:
    match value:  # error: [non-exhaustive-match]
        case 1:
            pass
```

### Tuple patterns

Of the four possible pairs of booleans in this example, only `(False, False)` is missing from the
first `match`.

```py
def incomplete(value: tuple[bool, bool]) -> None:
    match value:  # error: [non-exhaustive-match]
        case (True, _):
            pass
        case (False, True):
            pass

def complete(value: tuple[bool, bool]) -> None:
    match value:  # ok
        case (True, _):
            pass
        case (False, True):
            pass
        case (False, False):
            pass
```

The subject can also be a tuple constructed directly in the `match` statement.

```py
def expression_subject(first: bool, second: bool) -> None:
    match (first, second):  # ok
        case (True, _):
            pass
        case (False, _):
            pass

def expression_incomplete(first: bool, second: bool) -> None:
    match (first, second):  # error: [non-exhaustive-match]
        case (True, _):
            pass
```

With a `bool` and a two-member enum, there are four possible pairs to cover. The first `match` in
`mixed` mentions both boolean values and both enum members, but it misses `(True, Color.WHITE)`.

```py
from enum import Enum

class Color(Enum):
    BLACK = 0
    WHITE = 1

def mixed(first: bool, second: Color) -> None:
    # error: [non-exhaustive-match] "tuple[Literal[True], Literal[Color.WHITE]]"
    match (first, second):
        case (True, Color.BLACK):
            pass
        case (False, Color.BLACK):
            pass
        case (False, Color.WHITE):
            pass

    match (first, second):  # ok
        case (True, Color.BLACK):
            pass
        case (False, Color.BLACK):
            pass
        case (False, Color.WHITE):
            pass
        case (True, Color.WHITE):
            pass
```

### Guards

If `flag` is false here, `case 1 if flag` leaves `1` unhandled. The patterns alone cover both
values, so ty points out the effect of the guard. A later unguarded `case` can still cover `1`.

```py
from typing import Literal

def guarded(value: Literal[1, 2], flag: bool) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 1 if flag:
            pass
        case 2:
            pass

    match value:  # ok
        case 1 if flag:
            pass
        case 1 | 2:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `1` is not covered
 --> src/mdtest_snippet.py:4:11
  |
4 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Literal[1, 2]`
5 |         case 1 if flag:
  |                   ---- note: ty may not count a `case` toward exhaustiveness if its guard may be false
info: This `match` would be exhaustive without guards
help: Add a `case` branch for the remaining value
   |
8  |             pass
9  +         case 1:
10 +             raise NotImplementedError("TODO")
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The guard `if True` has no effect on exhaustiveness. The guard `if False` prevents its `case` from
covering any values. Since ty knows this guard always fails, it reports `1` as unhandled without
highlighting the guard. `redundant-condition-strict` exempts both literal guards.

```py
def true_guard(value: Literal[1, 2]) -> None:
    match value:  # ok
        case 1 if True:
            pass
        case 2:
            pass

def false_guard(value: Literal[1, 2]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 1 if False:
            pass
        case 2:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `1` is not covered
  --> src/mdtest_snippet.py:23:11
   |
23 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[1, 2]`
help: Add a `case` branch for the remaining value
   |
27 |             pass
28 +         case 1:
29 +             raise NotImplementedError("TODO")
30 | def guarded_wildcard(value: str, flag: bool) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Even a wildcard can leave values unhandled if its guard can fail.

```py
def guarded_wildcard(value: str, flag: bool) -> None:
    match value:  # error: [non-exhaustive-match]
        case _ if flag:
            pass

def true_guarded_wildcard(value: str) -> None:
    match value:  # ok
        case _ if True:
            pass
```

Every integer satisfies one of the following guards. ty cannot yet combine the two comparisons to
prove that the `match` is exhaustive. Removing either guard would make its pattern cover every
integer, so ty highlights the first guard.

```py
def sign(value: int) -> None:
    match value:  # snapshot: non-exhaustive-match
        case n if n >= 0:
            pass
        case n if n < 0:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `int` are not covered
  --> src/mdtest_snippet.py:38:11
   |
38 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `int`
39 |         case n if n >= 0:
   |                   ------ note: ty may not count a `case` toward exhaustiveness if its guard may be false
info: This `match` would be exhaustive without guards
help: Add a `case` branch for the remaining values
   |
42 |             pass
43 +         case _:
44 +             raise NotImplementedError("TODO")
45 | def subject_guard(value: Literal[1, 2]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Here the pattern guarantees that the guard succeeds, whether it checks the subject or a captured
name. Both `match` statements are exhaustive, and ty flags both guards as redundant.

```py
def subject_guard(value: Literal[1, 2]) -> None:
    match value:  # ok
        case 1 if value == 1:  # error: [redundant-condition-strict] "always true"
            pass
        case 2:
            pass

def capture_guard(value: Literal[1, 2]) -> None:
    match value:  # ok
        case 1 as captured if captured == 1:  # error: [redundant-condition-strict] "always true"
            pass
        case 2:
            pass
```

The final `case` covers `2` only if its guard always succeeds when the pattern matches. The pattern
guarantees `captured == 2`, but it tells us nothing about `flag`.

```py
def final_capture_guard(value: Literal[1, 2]) -> None:
    match value:  # ok
        case 1:
            pass
        case 2 as captured if captured == 2:  # error: [redundant-condition-strict] "always true"
            pass

def final_ambiguous_guard(value: Literal[1, 2], flag: bool) -> None:
    match value:  # error: [non-exhaustive-match]
        case 1:
            pass
        case 2 if flag:
            pass
```

The unguarded `case 1` handles `1` even if `first` is false. The guards `second` and `third` can
each leave a value unhandled on their own, so ty skips `first` and highlights `second`.

```py
def repeated_pattern(value: Literal[1, 2, 3], first: bool, second: bool, third: bool) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 1 if first:
            pass
        case 1:
            pass
        case 2 if second:
            pass
        case 3 if third:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `2` and `3` are not covered
  --> src/mdtest_snippet.py:70:11
   |
70 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[1, 2, 3]`
71 |         case 1 if first:
72 |             pass
73 |         case 1:
74 |             pass
75 |         case 2 if second:
   |                   ------ note: ty may not count a `case` toward exhaustiveness if its guard may be false
info: This `match` would be exhaustive without guards
help: Add `case` branches for the remaining values
   |
78 |             pass
79 +         case 2:
80 +             raise NotImplementedError("TODO")
81 +         case 3:
82 +             raise NotImplementedError("TODO")
83 | def changing_subject(value: int | str, again: bool) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Even if `value` changes type between iterations, `str() as captured` guarantees that the guard
`captured is not None` succeeds.

```py
def changing_subject(value: int | str, again: bool) -> None:
    while again:
        match value:  # ok
            case str() as captured if captured is not None:  # error: [redundant-condition-strict] "always true"
                value = 1
            case int():
                value = 0
```

The wildcard matches every value, but `value is None` lets only `None` enter the first case. That
leaves only integers for `case int()`.

```py
def guarded_none(value: int | None) -> int:
    match value:  # ok
        case _ if value is None:
            return 0
        case int():
            return value
```

A string would satisfy `value is not None`, but it never reaches that guard because it doesn't match
`int() | None`. The first case handles integers and the second handles `None`, leaving only strings
uncovered.

```py
def guarded_alternatives(value: int | str | None) -> None:
    # error: [non-exhaustive-match] "objects of type `str` are not covered"
    match value:
        case int() | None if value is not None:
            pass
        case None:
            pass
```

### Unreachable matches

There are no values to handle if the subject has type `Never` or the `match` is unreachable.

```py
from typing import Never

def uninhabited(value: Never) -> None:
    match value:  # ok
        case 1:
            pass

def unreachable(value: int) -> None:
    if False:
        match value:  # ok
            case 1:
                pass
```

## Missing enum members

### Default diagnostics

In the below example, only one of the five `Direction`s has a `case`, leaving four enum members
unhandled.

```py
from enum import Enum

class Direction(Enum):
    NORTH = 1
    SOUTH = 2
    EAST = 3
    WEST = 4
    UP = 5

def describe(value: Direction) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Direction.NORTH:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Direction.SOUTH`, `Direction.EAST`, `Direction.WEST` and 1 more are not covered
  --> src/mdtest_snippet.py:11:11
   |
11 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Direction`
   |
  ::: src/mdtest_snippet.py:5:5
   |
 5 |     SOUTH = 2
   |     ----- enum variant `SOUTH` is not covered
 6 |     EAST = 3
   |     ---- enum variant `EAST` is not covered
 7 |     WEST = 4
   |     ---- enum variant `WEST` is not covered
info: Use `--verbose` to see all 4 uncovered values
help: Add a `case` branch for the remaining values
   |
12 |         case Direction.NORTH:
   -             pass
13 +             pass
14 +         case Direction.SOUTH | Direction.EAST | Direction.WEST | Direction.UP:
15 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Verbose diagnostics

Here we check the same `match` above with `--verbose`.

```toml
verbose = true

[environment]
python-version = "3.11"

[rules]
non-exhaustive-match = "error"
redundant-condition-strict = "error"
```

```py
from enum import Enum

class Direction(Enum):
    NORTH = 1
    SOUTH = 2
    EAST = 3
    WEST = 4
    UP = 5

def describe(value: Direction) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Direction.NORTH:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Direction.SOUTH`, `Direction.EAST`, `Direction.WEST` and `Direction.UP` are not covered
  --> src/mdtest_snippet.py:11:11
   |
 5 |     SOUTH = 2
   |     ----- enum variant `SOUTH` is not covered
 6 |     EAST = 3
   |     ---- enum variant `EAST` is not covered
 7 |     WEST = 4
   |     ---- enum variant `WEST` is not covered
 8 |     UP = 5
   |     -- enum variant `UP` is not covered
 9 |
10 | def describe(value: Direction) -> None:
11 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Direction`
help: Add a `case` branch for the remaining values
info: rule `non-exhaustive-match` was selected in the configuration file
   |
12 |         case Direction.NORTH:
   -             pass
13 +             pass
14 +         case Direction.SOUTH | Direction.EAST | Direction.WEST | Direction.UP:
15 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### A union of members of the same enum

In this example, the `match` subject can only be one of three members of `Color`. There is no need
to handle `Color.YELLOW`, even though it belongs to the same enum.

```py
from enum import Enum
from typing import Literal

class Color(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3
    YELLOW = 4

def describe(value: Literal[Color.RED, Color.BLUE, Color.GREEN]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.BLUE` and `Color.GREEN` are not covered
  --> src/mdtest_snippet.py:11:11
   |
11 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[Color.RED, Color.BLUE, Color.GREEN]`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `BLUE` is not covered
 7 |     GREEN = 3
   |     ----- enum variant `GREEN` is not covered
help: Add `case` branches for the remaining values
   |
12 |         case Color.RED:
   -             pass
13 +             pass
14 +         case Color.BLUE:
15 +             raise NotImplementedError("TODO")
16 +         case Color.GREEN:
17 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### An enum subject narrowed by excluding a member

An earlier condition can rule out a member before the `match`. Here we can exclude `Color.RED` even
though the annotation allows any `Color`:

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3
    YELLOW = 4

def describe(value: Color) -> None:
    if value is not Color.RED:
        match value:  # snapshot: non-exhaustive-match
            case Color.BLUE:
                pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.GREEN` and `Color.YELLOW` are not covered
  --> src/mdtest_snippet.py:11:15
   |
 6 |     GREEN = 3
   |     ----- enum variant `GREEN` is not covered
 7 |     YELLOW = 4
   |     ------ enum variant `YELLOW` is not covered
 8 |
 9 | def describe(value: Color) -> None:
10 |     if value is not Color.RED:
11 |         match value:  # snapshot: non-exhaustive-match
   |               ^^^^^ Subject has type `Literal[Color.BLUE, Color.GREEN, Color.YELLOW]`
help: Add `case` branches for the remaining values
   |
12 |             case Color.BLUE:
   -                 pass
13 +                 pass
14 +             case Color.GREEN:
15 +                 raise NotImplementedError("TODO")
16 +             case Color.YELLOW:
17 +                 raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### An enum subject narrowed by truthiness

The truthiness check in this example narrows `value` to an intersection with `AlwaysTruthy`.
Although `Color.RED` is falsy at runtime, the return annotation of `__bool__` doesn't tell ty which
members are falsy, so we cannot simplify this type to a union of enum-literal types:

```py
from enum import Enum

class Color(Enum):
    RED = 0
    BLUE = 1
    GREEN = 2

    def __bool__(self) -> bool:
        return self.value != 0

def describe(value: Color) -> None:
    if value:
        match value:  # snapshot: non-exhaustive-match
            case Color.BLUE:
                pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.GREEN` are not covered
  --> src/mdtest_snippet.py:13:15
   |
13 |         match value:  # snapshot: non-exhaustive-match
   |               ^^^^^ Subject has type `Color & ~AlwaysFalsy`
   |
  ::: src/mdtest_snippet.py:4:5
   |
 4 |     RED = 0
   |     --- enum variant `RED` is not covered
 5 |     BLUE = 1
 6 |     GREEN = 2
   |     ----- enum variant `GREEN` is not covered
help: Add `case` branches for the remaining values
   |
15 |                 pass
16 +             case Color.RED:
17 +                 raise NotImplementedError("TODO")
18 +             case Color.GREEN:
19 +                 raise NotImplementedError("TODO")
20 | def previously_excluded(value: Color) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Excluding `Color.RED` explicitly before testing truthiness leaves only `Color.GREEN` unhandled.

```py
def previously_excluded(value: Color) -> None:
    if value is not Color.RED and value:
        match value:  # snapshot: non-exhaustive-match
            case Color.BLUE:
                pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.GREEN` is not covered
  --> src/mdtest_snippet.py:18:15
   |
18 |         match value:  # snapshot: non-exhaustive-match
   |               ^^^^^ Subject has type `Color & ~Literal[Color.RED] & ~AlwaysFalsy`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     GREEN = 2
   |     ----- enum variant `GREEN` is not covered
help: Add a `case` branch for the remaining value
   |
20 |                 pass
21 +             case Color.GREEN:
22 +                 raise NotImplementedError("TODO")
23 | from typing import Literal
   |
note: This is an unsafe fix and may change runtime behavior
```

If the subject also includes string literals, a truthiness check can rule out `""`. The `match`
still needs to handle `"stop"`, however.

```py
from typing import Literal

def mixed_union(value: Color | Literal["", "stop"]) -> None:
    if value:
        match value:  # snapshot: non-exhaustive-match
            case Color.BLUE:
                pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `Color.RED`, `Color.GREEN` and `"stop"` are not covered
  --> src/mdtest_snippet.py:25:15
   |
25 |         match value:  # snapshot: non-exhaustive-match
   |               ^^^^^ Subject has type `(Color & ~AlwaysFalsy) | Literal["stop"]`
   |
  ::: src/mdtest_snippet.py:4:5
   |
 4 |     RED = 0
   |     --- enum variant `Color.RED` is not covered
 5 |     BLUE = 1
 6 |     GREEN = 2
   |     ----- enum variant `Color.GREEN` is not covered
help: Add `case` branches for the remaining values
   |
26 |             case Color.BLUE:
   -                 pass
27 +                 pass
28 +             case Color.RED:
29 +                 raise NotImplementedError("TODO")
30 +             case Color.GREEN:
31 +                 raise NotImplementedError("TODO")
32 +             case "stop":
33 +                 raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Enum intersections with additional constraints

Intersecting an enum with `AlwaysTruthy` or `AlwaysFalsy` can rule out members. Here, however, the
return type of `__bool__` leaves open which members satisfy `AlwaysTruthy`, meaning that the type of
`value` remains an unsimplified intersection:

```py
from enum import Enum
from typing import Any, TypeVar

from ty_extensions import AlwaysTruthy, Intersection

class Color(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3

    def __bool__(self) -> bool:
        return self.value != 1

def truthy(value: Intersection[Color, AlwaysTruthy]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.BLUE:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.GREEN` are not covered
  --> src/mdtest_snippet.py:15:11
   |
15 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color & AlwaysTruthy`
   |
  ::: src/mdtest_snippet.py:7:5
   |
 7 |     RED = 1
   |     --- enum variant `RED` is not covered
 8 |     BLUE = 2
 9 |     GREEN = 3
   |     ----- enum variant `GREEN` is not covered
help: Add `case` branches for the remaining values
   |
17 |             pass
18 +         case Color.RED:
19 +             raise NotImplementedError("TODO")
20 +         case Color.GREEN:
21 +             raise NotImplementedError("TODO")
22 | def gradual(value: Intersection[Color, Any]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Even when the other type is `Any`, the subject is still a member of `Color`, so we know that the
`match` would be exhaustive if all `Color` members were covered:

```py
def gradual(value: Intersection[Color, Any]) -> None:
    if value is not Color.RED:
        match value:  # snapshot: non-exhaustive-match
            case Color.BLUE:
                pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.GREEN` is not covered
  --> src/mdtest_snippet.py:20:15
   |
20 |         match value:  # snapshot: non-exhaustive-match
   |               ^^^^^ Subject has type `Color & Any & ~Literal[Color.RED]`
   |
  ::: src/mdtest_snippet.py:9:5
   |
 9 |     GREEN = 3
   |     ----- enum variant `GREEN` is not covered
help: Add a `case` branch for the remaining value
   |
22 |                 pass
23 +             case Color.GREEN:
24 +                 raise NotImplementedError("TODO")
25 | T = TypeVar("T")
   |
note: This is an unsafe fix and may change runtime behavior
```

A missing member can belong to both intersections in a union.

```py
T = TypeVar("T")
U = TypeVar("U")

def overlapping(value: Intersection[Color, T] | Intersection[Color, U]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.BLUE:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.GREEN` are not covered
  --> src/mdtest_snippet.py:27:11
   |
27 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `(Color & T@overlapping) | (Color & U@overlapping)`
   |
  ::: src/mdtest_snippet.py:7:5
   |
 7 |     RED = 1
   |     --- enum variant `RED` is not covered
 8 |     BLUE = 2
 9 |     GREEN = 3
   |     ----- enum variant `GREEN` is not covered
help: Add `case` branches for the remaining values
   |
28 |         case Color.BLUE:
   -             pass
29 +             pass
30 +         case Color.RED:
31 +             raise NotImplementedError("TODO")
32 +         case Color.GREEN:
33 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Functional enums

With the functional `Enum` API, several missing members can share a single definition site. Our
diagnostics only annotate the definition site once:

```py
from enum import Enum

Color = Enum("Color", "RED GREEN BLUE")

def describe(value: Color) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass

Color2 = Enum("Color2", names={"RED": 1, "BLUE": 2})

def describe2(value: Color2) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.GREEN` and `Color.BLUE` are not covered
 --> src/mdtest_snippet.py:6:11
  |
3 | Color = Enum("Color", "RED GREEN BLUE")
  |                       ---------------- Enum variants `GREEN` and `BLUE` are not covered
4 |
5 | def describe(value: Color) -> None:
6 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color`
help: Add `case` branches for the remaining values
   |
8  |             pass
9  +         case Color.GREEN:
10 +             raise NotImplementedError("TODO")
11 +         case Color.BLUE:
12 +             raise NotImplementedError("TODO")
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color2.RED` and `Color2.BLUE` are not covered
  --> src/mdtest_snippet.py:13:11
   |
10 | Color2 = Enum("Color2", names={"RED": 1, "BLUE": 2})
   |                               --------------------- Enum variants `RED` and `BLUE` are not covered
11 |
12 | def describe2(value: Color2) -> None:
13 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color2`
help: Add `case` branches for the remaining values
   |
15 |             pass
16 +         case Color2.RED:
17 +             raise NotImplementedError("TODO")
18 +         case Color2.BLUE:
19 +             raise NotImplementedError("TODO")
20 | Status = Enum("Status", ["OK", "class", "line\nbreak"])
   |
note: This is an unsafe fix and may change runtime behavior
```

The functional API also accepts member names that we can't use in a dotted pattern. For example,
`class` is a keyword and a newline would split the pattern across two lines. We display these
members using lookups such as `Status["class"]`. Python doesn't allow such lookups in patterns, so
we suggest `case _:`.

```py
Status = Enum("Status", ["OK", "class", "line\nbreak"])

def status(value: Status) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Status.OK:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Status["class"]` and `Status["line\nbreak"]` are not covered
  --> src/mdtest_snippet.py:19:11
   |
16 | Status = Enum("Status", ["OK", "class", "line\nbreak"])
   |                         ------------------------------ Enum variants `Status["class"]` and `Status["line\nbreak"]` are not covered
17 |
18 | def status(value: Status) -> None:
19 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Status`
help: Add a `case` branch for the remaining values
   |
20 |         case Status.OK:
   -             pass
21 +             pass
22 +         case _:
23 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Multiple functional enums

When a `match` leaves out members of two functional enums, we annotate each enum's list of names
once. Here one annotation on `"RED GREEN BLUE"` lists both `Color.GREEN` and `Color.BLUE`. A second
annotation on `"NORTH SOUTH"` identifies `Direction.SOUTH`.

```py
from enum import Enum

Color = Enum("Color", "RED GREEN BLUE")
Direction = Enum("Direction", "NORTH SOUTH")

def describe(value: Color | Direction) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED | Direction.NORTH:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.GREEN`, `Color.BLUE` and `Direction.SOUTH` are not covered
 --> src/mdtest_snippet.py:7:11
  |
3 | Color = Enum("Color", "RED GREEN BLUE")
  |                       ---------------- Enum variants `Color.GREEN` and `Color.BLUE` are not covered
4 | Direction = Enum("Direction", "NORTH SOUTH")
  |                               ------------- Enum variant `Direction.SOUTH` is not covered
5 |
6 | def describe(value: Color | Direction) -> None:
7 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | Direction`
help: Add `case` branches for the remaining values
   |
8  |         case Color.RED | Direction.NORTH:
   -             pass
9  +             pass
10 +         case Color.GREEN:
11 +             raise NotImplementedError("TODO")
12 +         case Color.BLUE:
13 +             raise NotImplementedError("TODO")
14 +         case Direction.SOUTH:
15 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Type variables, `NewType` and type aliases

### Type variables and enums

Since `Color` is the upper bound of `T`, handling all three members of `Color` makes the `match`
exhaustive. If we handle only `Color.RED`, the diagnostic lists `Color.BLUE` and `Color.GREEN` as
missing.

```py
from enum import Enum
from typing import Literal, TypeVar

class Color(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3

T = TypeVar("T", bound=Color)

def incomplete(value: T) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass

def complete(value: T) -> None:
    match value:  # ok
        case Color.RED | Color.BLUE | Color.GREEN:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.BLUE` and `Color.GREEN` are not covered
  --> src/mdtest_snippet.py:12:11
   |
12 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `T@incomplete`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
 7 |     GREEN = 3
   |     ----- enum variant `Color.GREEN` is not covered
help: Add `case` branches for the remaining values
   |
14 |             pass
15 +         case Color.BLUE:
16 +             raise NotImplementedError("TODO")
17 +         case Color.GREEN:
18 +             raise NotImplementedError("TODO")
19 |
   |
note: This is an unsafe fix and may change runtime behavior
```

In `narrowed`, the `is not` check rules out `Color.GREEN`, leaving `value` with the intersection
type `T & ~Literal[Color.GREEN]`. The first `match` is missing only `Color.BLUE`. The second covers
both remaining members.

```py
def narrowed(value: T) -> None:
    if value is not Color.GREEN:
        match value:  # snapshot: non-exhaustive-match
            case Color.RED:
                pass

        match value:  # ok
            case Color.RED | Color.BLUE:
                pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.BLUE` is not covered
  --> src/mdtest_snippet.py:22:15
   |
22 |         match value:  # snapshot: non-exhaustive-match
   |               ^^^^^ Subject has type `T@narrowed & ~Literal[Color.GREEN]`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining value
   |
24 |                 pass
25 +             case Color.BLUE:
26 +                 raise NotImplementedError("TODO")
27 |
   |
note: This is an unsafe fix and may change runtime behavior
```

For a type variable constrained to `Color` or `Shape`, the `match` needs to cover both enums.

```py
class Shape(Enum):
    CIRCLE = 1
    SQUARE = 2

Constrained = TypeVar("Constrained", Color, Shape)

def constrained(value: Constrained) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED | Shape.CIRCLE:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.BLUE`, `Color.GREEN` and `Shape.SQUARE` are not covered
  --> src/mdtest_snippet.py:36:11
   |
36 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Constrained@constrained`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
 7 |     GREEN = 3
   |     ----- enum variant `Color.GREEN` is not covered
   |
  ::: src/mdtest_snippet.py:31:5
   |
31 |     SQUARE = 2
   |     ------ enum variant `Shape.SQUARE` is not covered
help: Add `case` branches for the remaining values
   |
38 |             pass
39 +         case Color.BLUE:
40 +             raise NotImplementedError("TODO")
41 +         case Color.GREEN:
42 +             raise NotImplementedError("TODO")
43 +         case Shape.SQUARE:
44 +             raise NotImplementedError("TODO")
45 | Bounded = TypeVar("Bounded", bound=Literal[Color.RED, Color.GREEN])
   |
note: This is an unsafe fix and may change runtime behavior
```

A bound can also restrict the subject to a subset of the enum members.

```py
Bounded = TypeVar("Bounded", bound=Literal[Color.RED, Color.GREEN])

def bounded(value: Bounded) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.GREEN` is not covered
  --> src/mdtest_snippet.py:42:11
   |
42 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Bounded@bounded`
   |
  ::: src/mdtest_snippet.py:7:5
   |
 7 |     GREEN = 3
   |     ----- enum variant `Color.GREEN` is not covered
help: Add a `case` branch for the remaining value
   |
44 |             pass
45 +         case Color.GREEN:
46 +             raise NotImplementedError("TODO")
47 | Unbounded = TypeVar("Unbounded")
   |
note: This is an unsafe fix and may change runtime behavior
```

An unbounded type variable, meanwhile, can stand for values outside the enum.

```py
Unbounded = TypeVar("Unbounded")

def unbounded(value: Unbounded) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Unbounded@unbounded & ~Literal[Color.RED]` are not covered
  --> src/mdtest_snippet.py:48:11
   |
48 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Unbounded@unbounded`
help: Add a `case` branch for the remaining values
   |
50 |             pass
51 +         case _:
52 +             raise NotImplementedError("TODO")
53 | Wide = TypeVar("Wide", bound=Color | str)
   |
note: This is an unsafe fix and may change runtime behavior
```

Even a bounded type variable may allow infinitely many values if its bound includes `str`.

```py
Wide = TypeVar("Wide", bound=Color | str)

def wide(value: Wide) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Wide@wide & ~Literal[Color.RED]` are not covered
  --> src/mdtest_snippet.py:54:11
   |
54 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Wide@wide`
help: Add a `case` branch for the remaining values
   |
55 |         case Color.RED:
   -             pass
56 +             pass
57 +         case _:
58 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### `NewType` wrappers around an enum

`match`ing over a newtype of an enum has the same reachability and narrowing characteristics as
`match`ing over the original enum:

```py
from enum import Enum
from typing import Literal, NewType

class Color(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3

ColorId = NewType("ColorId", Color)
NestedColorId = NewType("NestedColorId", ColorId)

def incomplete(value: ColorId) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.BLUE` and `Color.GREEN` are not covered
  --> src/mdtest_snippet.py:13:11
   |
13 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `ColorId`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `BLUE` is not covered
 7 |     GREEN = 3
   |     ----- enum variant `GREEN` is not covered
help: Add `case` branches for the remaining values
   |
15 |             pass
16 +         case Color.BLUE:
17 +             raise NotImplementedError("TODO")
18 +         case Color.GREEN:
19 +             raise NotImplementedError("TODO")
20 | def nested(value: NestedColorId) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

The subject can also be narrowed through more than one layer of `NewType`.

```py
def nested(value: NestedColorId) -> None:
    if value is not Color.GREEN:
        match value:  # snapshot: non-exhaustive-match
            case Color.RED:
                pass

def complete(value: ColorId) -> None:
    match value:  # ok
        case Color.RED | Color.BLUE | Color.GREEN:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.BLUE` is not covered
  --> src/mdtest_snippet.py:18:15
   |
18 |         match value:  # snapshot: non-exhaustive-match
   |               ^^^^^ Subject has type `NestedColorId & ~Literal[Color.GREEN]`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `BLUE` is not covered
help: Add a `case` branch for the remaining value
   |
20 |                 pass
21 +             case Color.BLUE:
22 +                 raise NotImplementedError("TODO")
23 |
   |
note: This is an unsafe fix and may change runtime behavior
```

An early version of this rule reported four missing members even though `Color` has only three. We
counted `Color.BLUE` once for `Literal[Color.BLUE]` and again when listing the possible values of
`ColorId`. The suggested fix also included `Color.BLUE` twice.

```py
def overlapping(value: Literal[Color.BLUE] | ColorId | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.BLUE`, `Color.RED` and `Color.GREEN` are not covered
  --> src/mdtest_snippet.py:27:11
   |
27 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[Color.BLUE] | ColorId | None`
   |
  ::: src/mdtest_snippet.py:5:5
   |
 5 |     RED = 1
   |     --- enum variant `Color.RED` is not covered
 6 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
 7 |     GREEN = 3
   |     ----- enum variant `Color.GREEN` is not covered
help: Add `case` branches for the remaining values
   |
28 |         case None:
   -             pass
29 +             pass
30 +         case Color.BLUE:
31 +             raise NotImplementedError("TODO")
32 +         case Color.RED:
33 +             raise NotImplementedError("TODO")
34 +         case Color.GREEN:
35 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Type aliases

An alias can stand for an enum or a union containing one. It can also serve as a type variable's
bound.

```toml
[environment]
python-version = "3.12"

[rules]
non-exhaustive-match = "error"
redundant-condition-strict = "error"
```

```py
from enum import Enum
from typing import Literal, Never

class Color(Enum):
    RED = 1
    BLUE = 2

type Identity[T] = T
type Nested = Identity[Identity[Color]]
type Mixed = Color | Literal[7]

def nested(value: Nested) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.BLUE` is not covered
  --> src/mdtest_snippet.py:13:11
   |
13 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Nested`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `BLUE` is not covered
help: Add a `case` branch for the remaining value
   |
15 |             pass
16 +         case Color.BLUE:
17 +             raise NotImplementedError("TODO")
18 | def mixed(value: Mixed) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def mixed(value: Mixed) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `Color.BLUE` and `7` are not covered
  --> src/mdtest_snippet.py:17:11
   |
17 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Mixed`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
help: Add `case` branches for the remaining values
   |
19 |             pass
20 +         case Color.BLUE:
21 +             raise NotImplementedError("TODO")
22 +         case 7:
23 +             raise NotImplementedError("TODO")
24 | def bounded[T: Nested](value: T) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def bounded[T: Nested](value: T) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.BLUE` is not covered
  --> src/mdtest_snippet.py:21:11
   |
21 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `T@bounded`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining value
   |
23 |             pass
24 +         case Color.BLUE:
25 +             raise NotImplementedError("TODO")
26 | type Tree = Color | list[Tree]
   |
note: This is an unsafe fix and may change runtime behavior
```

In this example, the recursive alias `Tree` also allows lists of arbitrary length, so its values
cannot all be enumerated in our diagnostic message.

```py
type Tree = Color | list[Tree]

def recursive(value: Tree) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Literal[Color.BLUE] | list[Tree]` are not covered
  --> src/mdtest_snippet.py:27:11
   |
27 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Tree`
help: Add a `case` branch for the remaining values
   |
29 |             pass
30 +         case _:
31 +             raise NotImplementedError("TODO")
32 | def recursive_bound[T: Tree](value: T) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

The same recursive alias can appear in a type variable's bound.

```py
def recursive_bound[T: Tree](value: T) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `T@recursive_bound & ~Literal[Color.RED]` are not covered
  --> src/mdtest_snippet.py:31:11
   |
31 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `T@recursive_bound`
help: Add a `case` branch for the remaining values
   |
33 |             pass
34 +         case _:
35 +             raise NotImplementedError("TODO")
36 | type BinaryTree = int | tuple[BinaryTree, BinaryTree]
   |
note: This is an unsafe fix and may change runtime behavior
```

A `BinaryTree` is either an integer or a pair of `BinaryTree` values. The first `match` misses pairs
whose right child is itself a pair, such as `(0, (1, 2))`. Adding `(_, (_, _))` covers all of them,
no matter how deeply nested the tree is.

```py
type BinaryTree = int | tuple[BinaryTree, BinaryTree]

def binary_tree(value: BinaryTree) -> None:
    # error: [non-exhaustive-match] "tuple[BinaryTree, tuple[BinaryTree, BinaryTree]]"
    match value:
        case int():
            pass
        case (_, int()):
            pass

    match value:  # ok
        case int():
            pass
        case (_, int()):
            pass
        case (_, (_, _)):
            pass
```

An alias for `Never` has no possible values to cover, even if a guard can fail.

```py
def uninhabited(value: Identity[Never], enabled: bool) -> None:
    match value:  # ok
        case _ if enabled:
            pass
```

## Flags

### Flag combinations

An `enum.Flag` can have unnamed combinations of members. For example, a `Permission` can have both
the `READ` and `WRITE` bits set.

```py
from enum import Flag

class Permission(Flag):
    READ = 1
    WRITE = 2

def describe(value: Permission) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Permission.READ:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Permission & ~Literal[Permission.READ]` are not covered
 --> src/mdtest_snippet.py:8:11
  |
8 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Permission`
info: An `enum.Flag` can have unnamed combinations of members
info: See https://docs.python.org/3/howto/enum.html#combining-members-of-flag
help: Add a `case` branch for the remaining values
   |
10 |             pass
11 +         case _:
12 +             raise NotImplementedError("TODO")
13 | def all_members(value: Permission) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

The `|` in this pattern matches either named member. It misses the combination of the two.

```py
def all_members(value: Permission) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Permission.READ | Permission.WRITE:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Permission & ~Literal[Permission.READ] & ~Literal[Permission.WRITE]` are not covered
  --> src/mdtest_snippet.py:12:11
   |
12 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Permission`
info: An `enum.Flag` can have unnamed combinations of members
info: See https://docs.python.org/3/howto/enum.html#combining-members-of-flag
help: Add a `case` branch for the remaining values
   |
14 |             pass
15 +         case _:
16 +             raise NotImplementedError("TODO")
17 | from typing import Literal
   |
note: This is an unsafe fix and may change runtime behavior
```

With a union of literal flag members, the only possible values are the ones explicitly listed.

```py
from typing import Literal

def literal_members(value: Literal[Permission.READ, Permission.WRITE]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Permission.READ:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Permission.WRITE` is not covered
  --> src/mdtest_snippet.py:18:11
   |
18 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[Permission.READ, Permission.WRITE]`
   |
  ::: src/mdtest_snippet.py:5:5
   |
 5 |     WRITE = 2
   |     ----- enum variant `WRITE` is not covered
help: Add a `case` branch for the remaining value
   |
19 |         case Permission.READ:
   -             pass
20 +             pass
21 +         case Permission.WRITE:
22 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Flag instances in a union

Here `case bytes()` leaves both strings and `Permission` flags unhandled.

```py
from enum import IntFlag

class Permission(IntFlag):
    READ = 1
    WRITE = 2

def unhandled_flag_and_string(value: Permission | str | bytes) -> None:
    match value:  # snapshot: non-exhaustive-match
        case bytes():
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Permission | str` are not covered
 --> src/mdtest_snippet.py:8:11
  |
8 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Permission | str | bytes`
info: An `enum.Flag` can have unnamed combinations of members
info: See https://docs.python.org/3/howto/enum.html#combining-members-of-flag
help: Add a `case` branch for the remaining values
   |
10 |             pass
11 +         case _:
12 +             raise NotImplementedError("TODO")
13 | def unhandled_string(value: Permission | str) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

In this example, `case Permission()` covers every combination of flags. Only strings go unhandled.

```py
def unhandled_string(value: Permission | str) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Permission():
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `str` are not covered
  --> src/mdtest_snippet.py:12:11
   |
12 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Permission | str`
help: Add a `case` branch for the remaining values
   |
13 |         case Permission():
   -             pass
14 +             pass
15 +         case _:
16 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### Type variables and `NewType` wrappers around flags

Unnamed combinations are also possible when the flag class is the bound of a type variable or the
base of a `NewType`.

```py
from enum import Flag
from typing import Literal, NewType, TypeVar

class Permission(Flag):
    READ = 1
    WRITE = 2

T = TypeVar("T", bound=Permission)
PermissionId = NewType("PermissionId", Permission)

def type_variable(value: T) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Permission.READ:
            pass

def newtype(value: PermissionId) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Permission.READ:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `T@type_variable & ~Literal[Permission.READ]` are not covered
  --> src/mdtest_snippet.py:12:11
   |
12 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `T@type_variable`
info: An `enum.Flag` can have unnamed combinations of members
info: See https://docs.python.org/3/howto/enum.html#combining-members-of-flag
help: Add a `case` branch for the remaining values
   |
14 |             pass
15 +         case _:
16 +             raise NotImplementedError("TODO")
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[non-exhaustive-match]: Match is not exhaustive: objects of type `PermissionId & ~Literal[Permission.READ]` are not covered
  --> src/mdtest_snippet.py:17:11
   |
17 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `PermissionId`
info: An `enum.Flag` can have unnamed combinations of members
info: See https://docs.python.org/3/howto/enum.html#combining-members-of-flag
help: Add a `case` branch for the remaining values
   |
19 |             pass
20 +         case _:
21 +             raise NotImplementedError("TODO")
22 | Member = TypeVar("Member", bound=Literal[Permission.READ, Permission.WRITE])
   |
note: This is an unsafe fix and may change runtime behavior
```

If the bound lists individual flag members, only those members are possible. Here the missing case
is just `Permission.WRITE`.

```py
Member = TypeVar("Member", bound=Literal[Permission.READ, Permission.WRITE])

def literal_bound(value: Member) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Permission.READ:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Permission.WRITE` is not covered
  --> src/mdtest_snippet.py:23:11
   |
23 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Member@literal_bound`
   |
  ::: src/mdtest_snippet.py:6:5
   |
 6 |     WRITE = 2
   |     ----- enum variant `Permission.WRITE` is not covered
help: Add a `case` branch for the remaining value
   |
25 |             pass
26 +         case Permission.WRITE:
27 +             raise NotImplementedError("TODO")
28 | def literal_bound_or_string(value: Member | str | None) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Adding `str` makes it impossible to list every missing value. We still omit the note about unnamed
flag combinations because the bound rules them out.

```py
def literal_bound_or_string(value: Member | str | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Member@literal_bound_or_string | str` are not covered
  --> src/mdtest_snippet.py:27:11
   |
27 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Member@literal_bound_or_string | str | None`
help: Add a `case` branch for the remaining values
   |
28 |         case None:
   -             pass
29 +             pass
30 +         case _:
31 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Suggested patterns for missing values

By default, ty suggests a separate `case` for each missing value so that each can have its own
implementation. The fix is unsafe because each new branch raises `NotImplementedError` until the
user replaces the placeholder.

```py
from typing import Literal

def describe(value: Literal["red", "green", "blue"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "red":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `"green"` and `"blue"` are not covered
 --> src/mdtest_snippet.py:4:11
  |
4 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Literal["red", "green", "blue"]`
help: Add `case` branches for the remaining values
   |
6  |             pass
7  +         case "green":
8  +             raise NotImplementedError("TODO")
9  +         case "blue":
10 +             raise NotImplementedError("TODO")
11 | def invisible_characters(value: Literal["handled", "\x1b", "\u200b", "\U000e0001"]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Invisible characters can make distinct string patterns look identical. Escaping them makes each
missing value visible in the diagnostic and the suggested fix.

```py
def invisible_characters(value: Literal["handled", "\x1b", "\u200b", "\U000e0001"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "handled":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `"\x1b"`, `"\u200b"` and `"\U000e0001"` are not covered
 --> src/mdtest_snippet.py:8:11
  |
8 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Literal["handled", "\x1b", "\u200b", "\U000e0001"]`
help: Add `case` branches for the remaining values
   |
10 |             pass
11 +         case "\x1b":
12 +             raise NotImplementedError("TODO")
13 +         case "\u200b":
14 +             raise NotImplementedError("TODO")
15 +         case "\U000e0001":
16 +             raise NotImplementedError("TODO")
17 | def line_break(value: Literal["handled", "\n"]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

An unescaped newline could split a suggested pattern in an autofix across two lines.

```py
def line_break(value: Literal["handled", "\n"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "handled":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `"\n"` is not covered
  --> src/mdtest_snippet.py:12:11
   |
12 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal["handled", "\n"]`
help: Add a `case` branch for the remaining value
   |
14 |             pass
15 +         case "\n":
16 +             raise NotImplementedError("TODO")
17 | def byte_string(value: Literal[b"red", b"blue"]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Omitting the `b` prefix here would turn a bytes pattern into a string pattern.

```py
def byte_string(value: Literal[b"red", b"blue"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case b"red":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `b"blue"` is not covered
  --> src/mdtest_snippet.py:16:11
   |
16 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[b"red", b"blue"]`
help: Add a `case` branch for the remaining value
   |
18 |             pass
19 +         case b"blue":
20 +             raise NotImplementedError("TODO")
21 | def boolean(value: Literal[True, False]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

A single boolean can be left unhandled whether the subject is `bool` (written here as
`Literal[True, False]`) or a mixed union.

```py
def boolean(value: Literal[True, False]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case True:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `False` is not covered
  --> src/mdtest_snippet.py:20:11
   |
20 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `bool`
help: Add a `case` branch for the remaining value
   |
22 |             pass
23 +         case False:
24 +             raise NotImplementedError("TODO")
25 | def mixed_boolean(value: Literal[True, "stop"]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def mixed_boolean(value: Literal[True, "stop"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `True` is not covered
  --> src/mdtest_snippet.py:24:11
   |
24 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[True, "stop"]`
help: Add a `case` branch for the remaining value
   |
26 |             pass
27 +         case True:
28 +             raise NotImplementedError("TODO")
29 | def optional_string(value: Literal["red"] | None) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Here `case "red"` matches a single string and `case int()` matches every integer. Both leave only
`None` uncovered.

```py
def optional_string(value: Literal["red"] | None) -> None:
    match value:  # error: [non-exhaustive-match] "`None` is not covered"
        case "red":
            pass
```

```py
def optional_int(value: int | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case int():
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: `None` is not covered
  --> src/mdtest_snippet.py:32:11
   |
32 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `int | None`
help: Add a `case` branch for the remaining value
   |
34 |             pass
35 +         case None:
36 +             raise NotImplementedError("TODO")
37 | from enum import Enum
   |
note: This is an unsafe fix and may change runtime behavior
```

Here the missing values are `Color.BLUE` and `"blue"`. Although `Color.BLUE.value` is `"blue"`, a
plain `Enum` member does not compare equal to its value. The fix needs both patterns.

```py
from enum import Enum

class Color(Enum):
    RED = "red"
    BLUE = "blue"

def enum_and_literal(value: Color | Literal["blue"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `Color.BLUE` and `"blue"` are not covered
  --> src/mdtest_snippet.py:42:11
   |
39 |     BLUE = "blue"
   |     ---- enum variant `Color.BLUE` is not covered
40 |
41 | def enum_and_literal(value: Color | Literal["blue"]) -> None:
42 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color | Literal["blue"]`
help: Add `case` branches for the remaining values
   |
44 |             pass
45 +         case Color.BLUE:
46 +             raise NotImplementedError("TODO")
47 +         case "blue":
48 +             raise NotImplementedError("TODO")
49 | def enum_and_str(value: Color | str) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Replacing `Literal["blue"]` with `str` leaves `Color.BLUE` and every possible string unhandled.
Since ty cannot list all the missing values, it suggests a single wildcard to cover them all.

```py
def enum_and_str(value: Color | str) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `Literal[Color.BLUE] | str` are not covered
  --> src/mdtest_snippet.py:46:11
   |
46 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color | str`
help: Add a `case` branch for the remaining values
   |
48 |             pass
49 +         case _:
50 +             raise NotImplementedError("TODO")
51 | from typing import LiteralString
   |
note: This is an unsafe fix and may change runtime behavior
```

No finite list of string literals can cover every `str`. The same is true of `LiteralString`.

```py
from typing import LiteralString

def literal_string(value: LiteralString) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "red":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `LiteralString & ~Literal["red"]` are not covered
  --> src/mdtest_snippet.py:52:11
   |
52 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `LiteralString`
help: Add a `case` branch for the remaining values
   |
54 |             pass
55 +         case _:
56 +             raise NotImplementedError("TODO")
57 | def five_missing(value: Literal[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

When four or five values are missing, ty groups them in an OR pattern if separate branches would at
least double the number of cases. Here five cases are present and five are missing.

```py
def five_missing(value: Literal[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 0:
            pass
        case 1:
            pass
        case 2:
            pass
        case 3:
            pass
        case 4:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `5`, `6`, `7` and 2 more are not covered
  --> src/mdtest_snippet.py:56:11
   |
56 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[0, 1, 2, 3, 4, ... omitted 5 literals]`
info: Use `--verbose` to see all 5 uncovered values
help: Add a `case` branch for the remaining values
   |
66 |             pass
67 +         case 5 | 6 | 7 | 8 | 9:
68 +             raise NotImplementedError("TODO")
69 | def four_missing(value: Literal[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Handling one more value leaves four missing values and six existing cases, so ty suggests four
separate branches.

```py
def four_missing(value: Literal[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 0:
            pass
        case 1:
            pass
        case 2:
            pass
        case 3:
            pass
        case 4:
            pass
        case 5:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `6`, `7`, `8` and 1 more are not covered
  --> src/mdtest_snippet.py:68:11
   |
68 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[0, 1, 2, 3, 4, ... omitted 5 literals]`
info: Use `--verbose` to see all 4 uncovered values
help: Add `case` branches for the remaining values
   |
80 |             pass
81 +         case 6:
82 +             raise NotImplementedError("TODO")
83 +         case 7:
84 +             raise NotImplementedError("TODO")
85 +         case 8:
86 +             raise NotImplementedError("TODO")
87 +         case 9:
88 +             raise NotImplementedError("TODO")
89 | def six_missing(value: Literal[0, 1, 2, 3, 4, 5, 6]) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

With more than five missing values, ty uses a wildcard to keep the fix short.

```py
def six_missing(value: Literal[0, 1, 2, 3, 4, 5, 6]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 0:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `1`, `2`, `3` and 3 more are not covered
  --> src/mdtest_snippet.py:82:11
   |
82 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[0, 1, 2, 3, 4, 5, 6]`
info: Use `--verbose` to see all 6 uncovered values
help: Add a `case` branch for the remaining values
   |
84 |             pass
85 +         case _:
86 +             raise NotImplementedError("TODO")
87 | def guarded_enum(value: Color, enabled: bool) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

A guard can leave a value unhandled even when a pattern explicitly mentions it. If `enabled` is
false in `guarded_enum`, an additional `case` needs to handle `Color.RED` as well as `Color.BLUE`.
ty does not highlight `enabled` because `Color.BLUE` would still be missing without the guard.

A guard could rebind `Color`, so a new `case Color.RED` could refer to the wrong enum. When a
`match` has a guard and a missing value is an enum member, ty suggests `case _:` even if the guard
is as simple as `if enabled`.

```py
def guarded_enum(value: Color, enabled: bool) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Color.RED if enabled:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
  --> src/mdtest_snippet.py:86:11
   |
86 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color`
   |
  ::: src/mdtest_snippet.py:38:5
   |
38 |     RED = "red"
   |     --- enum variant `RED` is not covered
39 |     BLUE = "blue"
   |     ---- enum variant `BLUE` is not covered
help: Add a `case` branch for the remaining values
   |
88 |             pass
89 +         case _:
90 +             raise NotImplementedError("TODO")
91 | def guarded_literals(value: Literal[1, 2, 3], allow_one: bool, allow_two: bool) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

ty suggests unguarded branches for both `1` and `2`. To choose a guard to highlight, ty asks whether
keeping that guard alone could leave a value unhandled. Removing `if False` lets the first `case 1`
handle `1` even if `allow_one` is false. The guard `if allow_two` can still leave `2` unhandled on
its own, so ty highlights it.

```py
def guarded_literals(value: Literal[1, 2, 3], allow_one: bool, allow_two: bool) -> None:
    match value:  # snapshot: non-exhaustive-match
        case 3 if True:
            pass
        case 1 if False:
            pass
        case 1 if allow_one:
            pass
        case 2 if allow_two:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `1` and `2` are not covered
  --> src/mdtest_snippet.py:90:11
   |
90 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Literal[1, 2, 3]`
   |
  ::: src/mdtest_snippet.py:97:19
   |
97 |         case 2 if allow_two:
   |                   --------- note: ty may not count a `case` toward exhaustiveness if its guard may be false
info: This `match` would be exhaustive without guards
help: Add `case` branches for the remaining values
    |
98  |             pass
99  +         case 1:
100 +             raise NotImplementedError("TODO")
101 +         case 2:
102 +             raise NotImplementedError("TODO")
103 | def guarded_boolean(value: bool, enabled: bool) -> None:
    |
note: This is an unsafe fix and may change runtime behavior
```

`False` never matches `case True`, and the guard can leave `True` unhandled too. ty suggests a
separate branch for each boolean.

```py
def guarded_boolean(value: bool, enabled: bool) -> None:
    match value:  # snapshot: non-exhaustive-match
        case True if enabled:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: values `True` and `False` are not covered
   --> src/mdtest_snippet.py:100:11
    |
100 |     match value:  # snapshot: non-exhaustive-match
    |           ^^^^^ Subject has type `bool`
help: Add `case` branches for the remaining values
    |
102 |             pass
103 +         case True:
104 +             raise NotImplementedError("TODO")
105 +         case False:
106 +             raise NotImplementedError("TODO")
107 | def shadowed_exception(value: bool, NotImplementedError: int) -> None:
    |
note: This is an unsafe fix and may change runtime behavior
```

If a parameter shadows the builtin `NotImplementedError`, the suggested `raise` would try to call
the parameter. ty still shows how to match the missing value, but the fix is display-only.

```py
def shadowed_exception(value: bool, NotImplementedError: int) -> None:
    match value:  # snapshot: non-exhaustive-match
        case True:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `False` is not covered
   --> src/mdtest_snippet.py:104:11
    |
104 |     match value:  # snapshot: non-exhaustive-match
    |           ^^^^^ Subject has type `bool`
help: Add a `case` branch for the remaining value
    |
105 |         case True:
    -             pass
106 +             pass
107 +         case False:
108 +             raise NotImplementedError("TODO")
    |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## Referring to enum members in suggested patterns

A suggested pattern in an autofix needs a name that refers to the enum at runtime. A name that works
in an annotation might be unavailable, refer to a different object, or be illegal in a pattern at
the point where we insert the new `case`. If we can't find a usable name, we suggest `case _:`.

### Enums defined in the same file

Here, the enum is in scope even though none of the existing patterns mention it.

If a parameter shadows the class, `Color` in a pattern would refer to the argument, so we cannot
suggest an autofix that would use `Color.RED` cases or similar:

`module_scope.py`:

```py
from enum import Enum
from typing import Literal

class Color(Enum):
    RED = 1
    BLUE = 2

def describe(value: Color | Literal["stop"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass

def shadowed(value: Color | Literal["stop"], Color: int) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/module_scope.py:9:11
  |
5 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
6 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
7 |
8 | def describe(value: Color | Literal["stop"]) -> None:
9 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | Literal["stop"]`
help: Add `case` branches for the remaining values
   |
11 |             pass
12 +         case Color.RED:
13 +             raise NotImplementedError("TODO")
14 +         case Color.BLUE:
15 +             raise NotImplementedError("TODO")
16 |
   |
note: This is an unsafe fix and may change runtime behavior


error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
  --> src/module_scope.py:14:11
   |
14 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color | Literal["stop"]`
   |
  ::: src/module_scope.py:5:5
   |
 5 |     RED = 1
   |     --- enum variant `Color.RED` is not covered
 6 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining values
   |
15 |         case "stop":
   -             pass
16 +             pass
17 +         case _:
18 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

An enum defined inside a function is available locally, even though it has no module-level name.

`function_scope.py`:

```py
from enum import Enum
from typing import Literal, cast

def describe(value: object) -> None:
    class Color(Enum):
        RED = 1
        BLUE = 2

    narrowed = cast(Color | Literal["stop"], value)
    match narrowed:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
  --> src/function_scope.py:10:11
   |
 6 |         RED = 1
   |         --- enum variant `Color.RED` is not covered
 7 |         BLUE = 2
   |         ---- enum variant `Color.BLUE` is not covered
 8 |
 9 |     narrowed = cast(Color | Literal["stop"], value)
10 |     match narrowed:  # snapshot: non-exhaustive-match
   |           ^^^^^^^^ Subject has type `Color | Literal["stop"]`
help: Add `case` branches for the remaining values
   |
11 |         case "stop":
   -             pass
12 +             pass
13 +         case Color.RED:
14 +             raise NotImplementedError("TODO")
15 +         case Color.BLUE:
16 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

An enum method can refer to the enum by name. Suggesting `case Color.BLUE` here lets ty flag missing
cases if we add more colors later.

`method.py`:

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2

    def describe(self) -> None:
        match self:  # snapshot: non-exhaustive-match
            case Color.RED:
                print("red")
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.BLUE` is not covered
 --> src/method.py:8:15
  |
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
6 |
7 |     def describe(self) -> None:
8 |         match self:  # snapshot: non-exhaustive-match
  |               ^^^^ Subject has type `Self@describe`
help: Add a `case` branch for the remaining value
   |
9  |             case Color.RED:
   -                 print("red")
10 +                 print("red")
11 +             case Color.BLUE:
12 +                 raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

Like any other reference in a function body, a pattern can use a module-level name defined later in
the file. ty doesn't check whether someone calls `describe` before Python defines `Color`.

`forward_reference.py`:

```py
from __future__ import annotations
from enum import Enum
from typing import Literal

def describe(value: Color | Literal["stop"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass

class Color(Enum):
    RED = 1
    BLUE = 2
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
  --> src/forward_reference.py:6:11
   |
 6 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color | Literal["stop"]`
   |
  ::: src/forward_reference.py:11:5
   |
11 |     RED = 1
   |     --- enum variant `Color.RED` is not covered
12 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
help: Add `case` branches for the remaining values
   |
8  |             pass
9  +         case Color.RED:
10 +             raise NotImplementedError("TODO")
11 +         case Color.BLUE:
12 +             raise NotImplementedError("TODO")
13 |
   |
note: This is an unsafe fix and may change runtime behavior
```

When the match and the enum definition are in the same function body, their order matters. The
string annotation in `cast` can refer to `Color` before it's defined, but a pattern would try to
look up `Color` immediately.

`local_forward_reference.py`:

```py
from enum import Enum
from typing import cast

def describe(value: object) -> None:
    color = cast("Color | None", value)
    match color:  # snapshot: non-exhaustive-match
        case None:
            pass

    class Color(Enum):
        RED = 1
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.RED` is not covered
  --> src/local_forward_reference.py:6:11
   |
 6 |     match color:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color | None`
   |
  ::: src/local_forward_reference.py:11:9
   |
11 |         RED = 1
   |         --- enum variant `Color.RED` is not covered
help: Add a `case` branch for the remaining value
   |
8  |             pass
9  +         case _:
10 +             raise NotImplementedError("TODO")
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```

An enum can be named `_`, but Python treats `_` as a wildcard in a pattern, so `case _.RED:` is a
syntax error.

`underscore.py`:

```py
from enum import Enum

class _(Enum):
    RED = 1

def describe(value: _ | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `_.RED` is not covered
 --> src/underscore.py:7:11
  |
4 |     RED = 1
  |     --- enum variant `_.RED` is not covered
5 |
6 | def describe(value: _ | None) -> None:
7 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `_ | None`
help: Add a `case` branch for the remaining value
   |
8  |         case None:
   -             pass
9  +             pass
10 +         case _:
11 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

The annotation on `describe` refers to `Color` in `outer`. Adding `case Color.RED:` inside
`describe` would use `Color` in the function body before `nonlocal Color`, which Python rejects even
if the case never runs.

`nonlocal_enum.py`:

```py
from enum import Enum

def outer() -> None:
    class Color(Enum):
        RED = 1

    def describe(value: Color | None) -> None:
        match value:  # snapshot: non-exhaustive-match
            case None:
                pass
        nonlocal Color
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.RED` is not covered
 --> src/nonlocal_enum.py:8:15
  |
5 |         RED = 1
  |         --- enum variant `Color.RED` is not covered
6 |
7 |     def describe(value: Color | None) -> None:
8 |         match value:  # snapshot: non-exhaustive-match
  |               ^^^^^ Subject has type `Color | None`
help: Add a `case` branch for the remaining value
   |
10 |                 pass
11 +             case _:
12 +                 raise NotImplementedError("TODO")
13 |         nonlocal Color
   |
note: This is an unsafe fix and may change runtime behavior
```

### Imported enums

We can import the enum under an alias or give its module an alias. Both forms let us refer to the
enum members in a pattern.

```toml
[environment]
python-version = "3.12"

[rules]
non-exhaustive-match = "error"
redundant-condition-strict = "error"
```

`colors.py`:

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2

DEFAULT = Color.RED
```

The enum is available as `Hue` in both functions in the following file. `describe` already uses
`Hue` in a pattern, while `without_enum_pattern` uses it only in the annotation.

`enum_alias.py`:

```py
from typing import Literal
from colors import Color as Hue

def describe(value: Hue) -> None:
    match value:  # snapshot: non-exhaustive-match
        case Hue.RED:
            pass

def without_enum_pattern(value: Hue | Literal["stop"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.BLUE` is not covered
 --> src/enum_alias.py:5:11
  |
5 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color`
  |
 ::: src/colors.py:5:5
  |
5 |     BLUE = 2
  |     ---- enum variant `BLUE` is not covered
help: Add a `case` branch for the remaining value
   |
7  |             pass
8  +         case Hue.BLUE:
9  +             raise NotImplementedError("TODO")
10 |
   |
note: This is an unsafe fix and may change runtime behavior


error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
  --> src/enum_alias.py:10:11
   |
10 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `Color | Literal["stop"]`
   |
  ::: src/colors.py:4:5
   |
 4 |     RED = 1
   |     --- enum variant `Color.RED` is not covered
 5 |     BLUE = 2
   |     ---- enum variant `Color.BLUE` is not covered
help: Add `case` branches for the remaining values
   |
11 |         case "stop":
   -             pass
12 +             pass
13 +         case Hue.RED:
14 +             raise NotImplementedError("TODO")
15 +         case Hue.BLUE:
16 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

A parameter can shadow an imported name, too. Here, the annotation refers to the enum, but inside
the function `Hue` is an integer.

`shadowed.py`:

```py
from typing import Literal
from colors import Color as Hue

def describe(value: Hue | Literal["stop"], Hue: int) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/shadowed.py:5:11
  |
5 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | Literal["stop"]`
  |
 ::: src/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining values
  |
6 |         case "stop":
  -             pass
7 +             pass
8 +         case _:
9 +             raise NotImplementedError("TODO")
  |
note: This is an unsafe fix and may change runtime behavior
```

In this example, an import inside `if TYPE_CHECKING` makes `Hue` available in annotations, but
looking up `Hue.RED` in a pattern would raise `NameError`.

`type_only.py`:

```py
from __future__ import annotations
from typing import TYPE_CHECKING, Literal

if TYPE_CHECKING:
    from colors import Color as Hue

def describe(value: Hue | Literal["stop"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/type_only.py:8:11
  |
8 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | Literal["stop"]`
  |
 ::: src/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining values
   |
9  |         case "stop":
   -             pass
10 +             pass
11 +         case _:
12 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

Since `colors` is already imported as `palette`, the fix can suggest `case palette.Color.RED:`
without adding `Color` to `from colors import DEFAULT`.

`module_alias.py`:

```py
from typing import Literal
import colors as palette
from colors import DEFAULT

def describe(value: palette.Color | Literal["stop"] = DEFAULT) -> None:
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/module_alias.py:6:11
  |
6 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | Literal["stop"]`
  |
 ::: src/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
help: Add `case` branches for the remaining values
   |
7  |         case "stop":
   -             pass
8  +             pass
9  +         case palette.Color.RED:
10 +             raise NotImplementedError("TODO")
11 +         case palette.Color.BLUE:
12 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

With `import colors as _`, `_.Color` works in the annotation, but `case _.Color.RED:` is a syntax
error.

`underscore_module.py`:

```py
import colors as _

def describe(value: _.Color | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/underscore_module.py:4:11
  |
4 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | None`
  |
 ::: src/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining values
  |
5 |         case None:
  -             pass
6 +             pass
7 +         case _:
8 +             raise NotImplementedError("TODO")
  |
note: This is an unsafe fix and may change runtime behavior
```

As with `nonlocal`, Python rejects a use of `Hue` in the function body before `global Hue`. Adding
`case Hue.RED:` would introduce such a use.

`global_alias.py`:

```py
from colors import Color as Hue

def describe(value: Hue | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
    global Hue
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/global_alias.py:4:11
  |
4 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | None`
  |
 ::: src/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining values
  |
6 |             pass
7 +         case _:
8 +             raise NotImplementedError("TODO")
9 |     global Hue
  |
note: This is an unsafe fix and may change runtime behavior
```

The defining module can delete the enum's original name while keeping an alias. A pattern using
`renamed.Color.RED` would then raise `AttributeError`. We look up imports by the enum's original
name, so we suggest `case _:` even though `case renamed.Hue.RED:` would work.

`renamed.py`:

```py
from enum import Enum

class Color(Enum):
    RED = 1

Hue = Color
del Color
```

`deleted_name.py`:

```py
import renamed

def describe(value: renamed.Hue | None) -> None:
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.RED` is not covered
 --> src/deleted_name.py:4:11
  |
4 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | None`
  |
 ::: src/renamed.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
help: Add a `case` branch for the remaining value
  |
5 |         case None:
  -             pass
6 +             pass
7 +         case _:
8 +             raise NotImplementedError("TODO")
  |
note: This is an unsafe fix and may change runtime behavior
```

Here the annotation refers to the enum, but by the time the `match` runs, `palette.Color` has been
redefined to `None`.

`reassigned.py`:

```py
from typing import Literal
import colors as palette

def describe(value: palette.Color | Literal["stop"]) -> None:
    palette.Color = None  # ty: ignore[invalid-assignment]
    match value:  # snapshot: non-exhaustive-match
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/reassigned.py:6:11
  |
6 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | Literal["stop"]`
  |
 ::: src/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining values
   |
7  |         case "stop":
   -             pass
8  +             pass
9  +         case _:
10 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

If we set `pkg.colors` to `None`, a pattern like `case pkg.colors.Color.RED:` would fail when Python
tries to look up `Color` on `None`.

`pkg/__init__.py`:

```py
```

`pkg/colors.py`:

```py
from enum import Enum

class Color(Enum):
    RED = 1
```

`reassigned_module.py`:

```py
import pkg.colors

def describe(value: pkg.colors.Color | None) -> None:
    pkg.colors = None  # ty: ignore[invalid-assignment]
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.RED` is not covered
 --> src/reassigned_module.py:5:11
  |
5 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | None`
  |
 ::: src/pkg/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
help: Add a `case` branch for the remaining value
  |
6 |         case None:
  -             pass
7 +             pass
8 +         case _:
9 +             raise NotImplementedError("TODO")
  |
note: This is an unsafe fix and may change runtime behavior
```

After `del pkg.colors`, `pkg` is still in scope, but looking up `colors` on it would raise
`AttributeError`.

`deleted_module.py`:

```py
import pkg.colors

def describe(value: pkg.colors.Color | None) -> None:
    del pkg.colors
    match value:  # snapshot: non-exhaustive-match
        case None:
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variant `Color.RED` is not covered
 --> src/deleted_module.py:5:11
  |
5 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | None`
  |
 ::: src/pkg/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
help: Add a `case` branch for the remaining value
  |
6 |         case None:
  -             pass
7 +             pass
8 +         case _:
9 +             raise NotImplementedError("TODO")
  |
note: This is an unsafe fix and may change runtime behavior
```

A reassignment can also happen in a guard. If `palette.Color.RED` matches, the guard replaces
`palette.Color` with `None` and returns `False`. Looking up another member in a later `case` would
then raise `AttributeError`.

`guard.py`:

```py
from typing import Literal
import colors as palette

def rebind() -> bool:
    palette.Color = None  # ty: ignore[invalid-assignment]
    return False

def describe(value: palette.Color | Literal["stop"]) -> None:
    match value:  # snapshot: non-exhaustive-match
        case palette.Color.RED if rebind():
            pass
        case "stop":
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `Color.RED` and `Color.BLUE` are not covered
 --> src/guard.py:9:11
  |
9 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Color | Literal["stop"]`
  |
 ::: src/colors.py:4:5
  |
4 |     RED = 1
  |     --- enum variant `Color.RED` is not covered
5 |     BLUE = 2
  |     ---- enum variant `Color.BLUE` is not covered
help: Add a `case` branch for the remaining values
   |
12 |         case "stop":
   -             pass
13 +             pass
14 +         case _:
15 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

Two modules can each define an enum named `Color`. We include the module name in the diagnostic even
when only `colors.Color.BLUE` is missing. Otherwise, `Color.BLUE` could refer to either enum in the
subject type.

`other_colors.py`:

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2
```

`same_name.py`:

```py
import colors
import other_colors

def describe(value: colors.Color | other_colors.Color) -> None:
    match value:  # snapshot: non-exhaustive-match
        case colors.Color.RED | other_colors.Color.RED:
            pass

def one_missing(value: colors.Color | other_colors.Color) -> None:
    match value:  # snapshot: non-exhaustive-match
        case colors.Color.RED | other_colors.Color():
            pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: enum variants `colors.Color.BLUE` and `other_colors.Color.BLUE` are not covered
 --> src/same_name.py:5:11
  |
5 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `colors.Color | other_colors.Color`
  |
 ::: src/colors.py:5:5
  |
5 |     BLUE = 2
  |     ---- enum variant `colors.Color.BLUE` is not covered
  |
 ::: src/other_colors.py:5:5
  |
5 |     BLUE = 2
  |     ---- enum variant `other_colors.Color.BLUE` is not covered
help: Add `case` branches for the remaining values
   |
7  |             pass
8  +         case colors.Color.BLUE:
9  +             raise NotImplementedError("TODO")
10 +         case other_colors.Color.BLUE:
11 +             raise NotImplementedError("TODO")
12 |
   |
note: This is an unsafe fix and may change runtime behavior


error[non-exhaustive-match]: Match is not exhaustive: enum variant `colors.Color.BLUE` is not covered
  --> src/same_name.py:10:11
   |
10 |     match value:  # snapshot: non-exhaustive-match
   |           ^^^^^ Subject has type `colors.Color | other_colors.Color`
   |
  ::: src/colors.py:5:5
   |
 5 |     BLUE = 2
   |     ---- enum variant `colors.Color.BLUE` is not covered
help: Add a `case` branch for the remaining value
   |
11 |         case colors.Color.RED | other_colors.Color():
   -             pass
12 +             pass
13 +         case colors.Color.BLUE:
14 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

The name `Color.BLUE` is still ambiguous when the two enums appear in a type alias, a type
variable's bound, or its constraints. In `mixed`, the unbounded `T` also allows values outside the
two enums, so we describe the remaining type. We qualify `Color.BLUE` as `colors.Color.BLUE` there
too.

`same_name_indirect.py`:

```py
import colors
import other_colors

type Both = colors.Color | other_colors.Color

def aliased(value: Both) -> None:
    # error: [non-exhaustive-match] "enum variant `colors.Color.BLUE` is not covered"
    match value:
        case colors.Color.RED | other_colors.Color():
            pass

def bounded[T: Both](value: T) -> None:
    # error: [non-exhaustive-match] "enum variant `colors.Color.BLUE` is not covered"
    match value:
        case colors.Color.RED | other_colors.Color():
            pass

def constrained[T: (colors.Color, other_colors.Color)](value: T) -> None:
    # error: [non-exhaustive-match] "enum variant `colors.Color.BLUE` is not covered"
    match value:
        case colors.Color.RED | other_colors.Color():
            pass

def mixed[T](value: Both | T) -> None:
    # error: [non-exhaustive-match] "Literal[colors.Color.BLUE]"
    match value:
        case colors.Color.RED | other_colors.Color():
            pass
```

`Hue` is a `NewType` based on `other_colors.Color`, imported here as `Color`. Reporting `Color.BLUE`
would point to a member already covered by `Color()`. We report `colors.Color.BLUE` whether
`colors.Color | Hue` is the subject's type or a type variable's bound.

`same_name_newtype.py`:

```py
from typing import NewType

import colors
from other_colors import Color

Hue = NewType("Hue", Color)

def wrapped(value: colors.Color | Hue) -> None:
    # error: [non-exhaustive-match] "enum variant `colors.Color.BLUE` is not covered"
    match value:
        case colors.Color.RED | Color():
            pass

def bounded[T: colors.Color | Hue](value: T) -> None:
    # error: [non-exhaustive-match] "enum variant `colors.Color.BLUE` is not covered"
    match value:
        case colors.Color.RED | Color():
            pass
```

## Placement of the suggested `case`

### Trailing comments

Adding a `case` branch in an autofix should leave the inline comment attached to `pass`:

```py
def describe(value: int | str) -> None:
    match value:  # snapshot: non-exhaustive-match
        case int():
            pass  # Kept with the existing `case`.
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: objects of type `str` are not covered
 --> src/mdtest_snippet.py:2:11
  |
2 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `int | str`
help: Add a `case` branch for the remaining values
  |
4 |             pass  # Kept with the existing `case`.
5 +         case _:
6 +             raise NotImplementedError("TODO")
7 | from typing import Literal
  |
note: This is an unsafe fix and may change runtime behavior
```

In a nested `match`, the last branch can also end with a comment on its own line. An autofix should
not disturb this placement:

```py
from typing import Literal

def nested(value: Literal[1, 2], enabled: bool) -> None:
    if enabled:
        match value:  # snapshot: non-exhaustive-match
            case 1:
                pass
                # This comment belongs to the existing `case`.
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `2` is not covered
 --> src/mdtest_snippet.py:9:15
  |
9 |         match value:  # snapshot: non-exhaustive-match
  |               ^^^^^ Subject has type `Literal[1, 2]`
help: Add a `case` branch for the remaining value
   |
11 |                 pass
   -                 # This comment belongs to the existing `case`.
12 +                 # This comment belongs to the existing `case`.
13 +             case 2:
14 +                 raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

### A single-line `case` body

A single-line `case` gives us no indented body to use as a guide for a new branch in a possible
autofix.

```py
from typing import Literal

def describe(value: Literal["red", "green"]) -> None:
    # fmt: off
    match value:  # snapshot: non-exhaustive-match
        case "red": pass  # Kept with the existing `case`.
    # fmt: on
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `"green"` is not covered
 --> src/mdtest_snippet.py:5:11
  |
5 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `Literal["red", "green"]`
help: Add a `case` branch for the remaining value
  |
6 |         case "red": pass  # Kept with the existing `case`.
7 +         case "green":
8 +             raise NotImplementedError("TODO")
9 |     # fmt: on
  |
note: This is an unsafe fix and may change runtime behavior
```

### Explicit line continuations

The backslash after `pass` joins it to the blank line that follows. Inserting `case False:` before
that line would put it on the same logical line as `pass`, which is invalid Python.

<!-- fmt:off -->

```py
def continued_statement(value: bool) -> None:
    match value:  # snapshot: non-exhaustive-match
        case True:
            pass \

    print("done")
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `False` is not covered
 --> src/mdtest_snippet.py:2:11
  |
2 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `bool`
help: Add a `case` branch for the remaining value
  |
5 |
6 +         case False:
7 +             raise NotImplementedError("TODO")
8 |     print("done")
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The backslash after `case True:` puts `pass` on the same logical line as the header. Copying the
indentation of `pass` would leave the suggested `raise` level with `case False:`, making the fix
invalid Python.

<!-- fmt:off -->

```py
def continued_header(value: bool) -> None:
    match value:  # snapshot: non-exhaustive-match
        case True: \
        pass
```

```snapshot
error[non-exhaustive-match]: Match is not exhaustive: value `False` is not covered
 --> src/mdtest_snippet.py:8:11
  |
8 |     match value:  # snapshot: non-exhaustive-match
  |           ^^^^^ Subject has type `bool`
help: Add a `case` branch for the remaining value
   |
9  |         case True: \
   -         pass
10 +         pass
11 +         case False:
12 +             raise NotImplementedError("TODO")
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
