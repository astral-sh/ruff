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
    match value:  # TODO: should error
        case "red":
            pass
```

### Concise diagnostics

There may be one missing value, a few, or too many to list comfortably in a concise diagnostic.

```py
from enum import Enum
from typing import Any, Literal

def one_value(value: Literal[1, 2]) -> None:
    match value:  # TODO: should error
        case 1:
            pass

def none(value: Literal[1] | None) -> None:
    match value:  # TODO: should error
        case 1:
            pass

def several_values(value: Literal[1, 2, 3]) -> None:
    match value:  # TODO: should error
        case 1:
            pass

def many_values(value: Literal[0, 1, 2, 3, 4]) -> None:
    match value:  # TODO: should error
        case 0:
            pass
```

The missing value can also be an enum member.

```py
class Color(Enum):
    RED = 1
    BLUE = 2

def enum(value: Color) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

There can be infinitely many missing values. Here `case int()` leaves every string unhandled.

```py
def open_type(value: int | str) -> None:
    match value:  # TODO: should error
        case int():
            pass
```

The subject can also have a dynamic type, either explicitly (`Any`) or implicitly (`Unknown`).

```py
def dynamic(value: Any) -> None:
    match value:  # TODO: should error
        case 1:
            pass

def unknown(value) -> None:
    match value:  # TODO: should error
        case 1:
            pass
```

## Pattern coverage

### Literal patterns

An `OR` match pattern can cover several values in a single `case`. Here it leaves only `"blue"` to
handle.

```py
from typing import Literal

def incomplete(value: Literal["red", "green", "blue"]) -> None:
    match value:  # TODO: should error
        case "red" | "green":
            pass

def complete(value: Literal["red", "green", "blue"]) -> None:
    match value:  # ok
        case "red" | "green":
            pass
        case "blue":
            pass
```

Numeric literal patterns compare by equality, so `0 | 1` covers both boolean values just as `False`
and `True` do.

```py
def booleans(value: bool) -> None:
    match value:  # ok
        case True:
            pass
        case False:
            pass

def boolean_values_as_integers(value: bool) -> None:
    match value:  # ok
        case 0 | 1:
            pass
```

### Wildcard and capture patterns

Wildcard and capture patterns handle every remaining value.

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
    match value:  # TODO: should error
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
        case Color.CRIMSON | Color.GREEN | Color.BLUE:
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
    match value:  # TODO: should error
        case 1:
            pass
```

### Tuple patterns

Of the four possible pairs of booleans in this example, only `(False, False)` is missing from the
first `match`.

```py
def incomplete(value: tuple[bool, bool]) -> None:
    match value:  # TODO: should error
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
    match (first, second):  # TODO: should error
        case (True, _):
            pass
```

### Guards

If `flag` is false here, `case 1 if flag` leaves `1` unhandled. A later unguarded `case` can still
cover it.

```py
from typing import Literal

def guarded(value: Literal[1, 2], flag: bool) -> None:
    match value:  # TODO: should error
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

The guard `if True` has no effect on exhaustiveness. The guard `if False` prevents its `case` from
covering any values. `redundant-condition-strict` exempts both literal guards.

```py
def true_guard(value: Literal[1, 2]) -> None:
    match value:  # ok
        case 1 if True:
            pass
        case 2:
            pass

def false_guard(value: Literal[1, 2]) -> None:
    match value:  # TODO: should error
        case 1 if False:
            pass
        case 2:
            pass
```

Even a wildcard can leave values unhandled if its guard can fail.

```py
def guarded_wildcard(value: str, flag: bool) -> None:
    match value:  # TODO: should error
        case _ if flag:
            pass

def true_guarded_wildcard(value: str) -> None:
    match value:  # ok
        case _ if True:
            pass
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
    match value:  # TODO: should error
        case 1:
            pass
        case 2 if flag:
            pass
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

### Unreachable matches and dynamic subjects

There are no values to handle if the subject has type `Never` or the `match` is unreachable. A
wildcard covers any value, even when the subject has type `Any`.

```py
from typing import Any, Never

def uninhabited(value: Never) -> None:
    match value:  # ok
        case 1:
            pass

def dynamic(value: Any) -> None:
    match value:  # ok
        case _:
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
    match value:  # TODO: should error
        case Direction.NORTH:
            pass
```

### Verbose diagnostics

Here we check the same `match` above with `--verbose`.

```toml
verbose = true

[environment]
python-version = "3.11"

[rules]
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
    match value:  # TODO: should error
        case Direction.NORTH:
            pass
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
    match value:  # TODO: should error
        case Color.RED:
            pass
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
        match value:  # TODO: should error
            case Color.BLUE:
                pass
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
        match value:  # TODO: should error
            case Color.BLUE:
                pass
```

Excluding `Color.RED` explicitly before testing truthiness leaves only `Color.GREEN` unhandled.

```py
def previously_excluded(value: Color) -> None:
    if value is not Color.RED and value:
        match value:  # TODO: should error
            case Color.BLUE:
                pass
```

If the subject also includes string literals, a truthiness check can rule out `""`. The `match`
still needs to handle `"stop"`, however.

```py
from typing import Literal

def mixed_union(value: Color | Literal["", "stop"]) -> None:
    if value:
        match value:  # TODO: should error
            case Color.BLUE:
                pass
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
    match value:  # TODO: should error
        case Color.BLUE:
            pass
```

Even when the other type is `Any`, the subject is still a member of `Color`, so we know that the
`match` would be exhaustive if all `Color` members were covered:

```py
def gradual(value: Intersection[Color, Any]) -> None:
    if value is not Color.RED:
        match value:  # TODO: should error
            case Color.BLUE:
                pass
```

A missing member can belong to both intersections in a union.

```py
T = TypeVar("T")
U = TypeVar("U")

def overlapping(value: Intersection[Color, T] | Intersection[Color, U]) -> None:
    match value:  # TODO: should error
        case Color.BLUE:
            pass
```

### Functional enums

With the functional `Enum` API, several missing members can share a single definition site. Our
diagnostics only annotate the definition site once:

```py
from enum import Enum

Color = Enum("Color", "RED GREEN BLUE")

def describe(value: Color) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass

Color2 = Enum("Color2", names={"RED": 1, "BLUE": 2})

def describe2(value: Color2) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

### Multiple functional enums

When the subject is a union of functional enums, several missing members can share one definition
while others belong to a different enum.

```py
from enum import Enum

Color = Enum("Color", "RED GREEN BLUE")
Direction = Enum("Direction", "NORTH SOUTH")

def describe(value: Color | Direction) -> None:
    match value:  # TODO: should error
        case Color.RED | Direction.NORTH:
            pass
```

## Type variables, `NewType` and type aliases

### Type variables and enums

Here the diagnostic lists `Color.BLUE` and `Color.GREEN` as having missing branches, since `Color`
is the upper bound of the type variable `T`:

```py
from enum import Enum
from typing import Literal, TypeVar

class Color(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3

T = TypeVar("T", bound=Color)

def incomplete(value: T) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

Our diagnostic messages are also able to identify exactly which members are missing `case` branches
even when the narrowed type is an intersection with a `TypeVar` bound to an enum as one of the
intersection's positive elements:

```py
def narrowed(value: T) -> None:
    if value is not Color.GREEN:
        match value:  # TODO: should error
            case Color.RED:
                pass

def complete(value: T) -> None:
    match value:  # ok
        case Color.RED | Color.BLUE | Color.GREEN:
            pass
```

For a type variable constrained to `Color` or `Shape`, the `match` needs to cover both enums.

```py
class Shape(Enum):
    CIRCLE = 1
    SQUARE = 2

Constrained = TypeVar("Constrained", Color, Shape)

def constrained(value: Constrained) -> None:
    match value:  # TODO: should error
        case Color.RED | Shape.CIRCLE:
            pass
```

A bound can also restrict the subject to a subset of the enum members.

```py
Bounded = TypeVar("Bounded", bound=Literal[Color.RED, Color.GREEN])

def bounded(value: Bounded) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

An unbounded type variable, meanwhile, can stand for values outside the enum.

```py
Unbounded = TypeVar("Unbounded")

def unbounded(value: Unbounded) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

Even a bounded type variable may allow infinitely many values if its bound includes `str`.

```py
Wide = TypeVar("Wide", bound=Color | str)

def wide(value: Wide) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

### `NewType` wrappers around an enum

`match`ing over a newtype of an enum has the same reachability and narrowing characteristics as
`match`ing over the original enum:

```py
from enum import Enum
from typing import NewType

class Color(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3

ColorId = NewType("ColorId", Color)
NestedColorId = NewType("NestedColorId", ColorId)

def incomplete(value: ColorId) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

The subject can also be narrowed through more than one layer of `NewType`.

```py
def nested(value: NestedColorId) -> None:
    if value is not Color.GREEN:
        match value:  # TODO: should error
            case Color.RED:
                pass

def complete(value: ColorId) -> None:
    match value:  # ok
        case Color.RED | Color.BLUE | Color.GREEN:
            pass
```

### Type aliases

An alias can stand for an enum or a union containing one. It can also serve as a type variable's
bound.

```toml
[environment]
python-version = "3.12"

[rules]
redundant-condition-strict = "error"
```

```py
from enum import Enum
from typing import Literal

class Color(Enum):
    RED = 1
    BLUE = 2

type Identity[T] = T
type Nested = Identity[Identity[Color]]
type Mixed = Color | Literal[7]

def nested(value: Nested) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass

def mixed(value: Mixed) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass

def bounded[T: Nested](value: T) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

In this example, the recursive alias `Tree` also allows lists of arbitrary length, so its values
cannot all be enumerated in our diagnostic message.

```py
type Tree = Color | list[Tree]

def recursive(value: Tree) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

The same recursive alias can appear in a type variable's bound.

```py
def recursive_bound[T: Tree](value: T) -> None:
    match value:  # TODO: should error
        case Color.RED:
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
    match value:  # TODO: should error
        case Permission.READ:
            pass
```

The `|` in this pattern matches either named member. It misses the combination of the two.

```py
def all_members(value: Permission) -> None:
    match value:  # TODO: should error
        case Permission.READ | Permission.WRITE:
            pass
```

With a union of literal flag members, the only possible values are the ones explicitly listed.

```py
from typing import Literal

def literal_members(value: Literal[Permission.READ, Permission.WRITE]) -> None:
    match value:  # TODO: should error
        case Permission.READ:
            pass
```

### Flag instances in a union

Here `case bytes()` leaves both strings and `Permission` flags unhandled.

```py
from enum import IntFlag

class Permission(IntFlag):
    READ = 1
    WRITE = 2

def unhandled_flag_and_string(value: Permission | str | bytes) -> None:
    match value:  # TODO: should error
        case bytes():
            pass
```

In this example, `case Permission()` covers every combination of flags. Only strings go unhandled.

```py
def unhandled_string(value: Permission | str) -> None:
    match value:  # TODO: should error
        case Permission():
            pass
```

### Type variables and `NewType` wrappers around flags

Unnamed combinations are also possible when the flag class is the bound of a type variable or the
base of a `NewType`.

```py
from enum import Flag
from typing import NewType, TypeVar

class Permission(Flag):
    READ = 1
    WRITE = 2

T = TypeVar("T", bound=Permission)
PermissionId = NewType("PermissionId", Permission)

def type_variable(value: T) -> None:
    match value:  # TODO: should error
        case Permission.READ:
            pass

def newtype(value: PermissionId) -> None:
    match value:  # TODO: should error
        case Permission.READ:
            pass
```

## Suggested patterns for missing values

In many cases, our diagnostics are accompanied by autofixes that can demonstrate to the user how to
fix their code, providing documentary value even if the user does not want to immediately apply the
fix.

An additional `case` can handle several missing values at once with an OR pattern.

```py
from typing import Literal

def describe(value: Literal["red", "green", "blue"]) -> None:
    match value:  # TODO: should error
        case "red":
            pass
```

When the alternatives are string literals, invisible characters can make them look identical in a
diagnostic.

```py
def invisible_characters(value: Literal["handled", "\x1b", "\u200b", "\U000e0001"]) -> None:
    match value:  # TODO: should error
        case "handled":
            pass
```

An unescaped newline could split a suggested pattern in an autofix across two lines.

```py
def line_break(value: Literal["handled", "\n"]) -> None:
    match value:  # TODO: should error
        case "handled":
            pass
```

Omitting the `b` prefix here would turn a bytes pattern into a string pattern.

```py
def byte_string(value: Literal[b"red", b"blue"]) -> None:
    match value:  # TODO: should error
        case b"red":
            pass
```

A single boolean can be left unhandled whether the subject is `bool` (written here as
`Literal[True, False]`) or a mixed union.

```py
def boolean(value: Literal[True, False]) -> None:
    match value:  # TODO: should error
        case True:
            pass

def mixed_boolean(value: Literal[True, "stop"]) -> None:
    match value:  # TODO: should error
        case "stop":
            pass
```

In the next two examples, only `None` is missing. The first pattern matches a single string, and the
second matches every integer.

```py
def optional_string(value: Literal["red"] | None) -> None:
    match value:  # TODO: should error
        case "red":
            pass

def optional_int(value: int | None) -> None:
    match value:  # TODO: should error
        case int():
            pass
```

An OR pattern can also cover both a missing enum member (`Color.BLUE`) and a string literal
(`"stop"`).

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2

def enum_and_literal(value: Color | Literal["stop"]) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

Replacing `Literal["stop"]` with `str` leaves `Color.BLUE` and every possible string unhandled.

```py
def enum_and_str(value: Color | str) -> None:
    match value:  # TODO: should error
        case Color.RED:
            pass
```

No finite list of string literals can cover every `str`. The same is true of `LiteralString`.

```py
from typing import LiteralString

def literal_string(value: LiteralString) -> None:
    match value:  # TODO: should error
        case "red":
            pass
```

An example or our diagnostics where we could suggest a very long `OR` pattern:

```py
def five_missing(value: Literal[0, 1, 2, 3, 4, 5]) -> None:
    match value:  # TODO: should error
        case 0:
            pass

def six_missing(value: Literal[0, 1, 2, 3, 4, 5, 6]) -> None:
    match value:  # TODO: should error
        case 0:
            pass
```

A guard can leave a value unhandled even when a pattern explicitly mentions it. If `enabled` is
false in `guarded_enum`, an additional `case` needs to handle `Color.RED` as well as `Color.BLUE`.

```py
def guarded_enum(value: Color, enabled: bool) -> None:
    match value:  # TODO: should error
        case Color.RED if enabled:
            pass

def guarded_literal(value: Literal[1, 2], enabled: bool) -> None:
    match value:  # TODO: should error
        case 1 if enabled:
            pass
```

## Referring to enum members in suggested patterns

A suggested pattern in an autofix needs a name that refers to the enum at runtime. A name that works
in an annotation might be unavailable or refer to a different object inside the `match`.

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
    match value:  # TODO: should error
        case "stop":
            pass

def shadowed(value: Color | Literal["stop"], Color: int) -> None:
    match value:  # TODO: should error
        case "stop":
            pass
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
    match narrowed:  # TODO: should error
        case "stop":
            pass
```

With postponed annotations, `describe` can refer to `Color` in its signature before the class is
defined. If we call `describe` before then, looking up `Color.RED` in a pattern would raise
`NameError`.

`forward_reference.py`:

```py
from __future__ import annotations
from enum import Enum
from typing import Literal

def describe(value: Color | Literal["stop"]) -> None:
    match value:  # TODO: should error
        case "stop":
            pass

class Color(Enum):
    RED = 1
    BLUE = 2
```

### Imported enums

We can import the enum under an alias or give its module an alias. Both forms let us refer to the
enum members in a pattern.

`colors.py`:

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2
```

The enum is available as `Hue` in both functions in the following file. `describe` already uses
`Hue` in a pattern, while `without_enum_pattern` uses it only in the annotation.

`enum_alias.py`:

```py
from typing import Literal
from colors import Color as Hue

def describe(value: Hue) -> None:
    match value:  # TODO: should error
        case Hue.RED:
            pass

def without_enum_pattern(value: Hue | Literal["stop"]) -> None:
    match value:  # TODO: should error
        case "stop":
            pass
```

A parameter can shadow an imported name, too. Here, the annotation refers to the enum, but inside
the function `Hue` is an integer.

`shadowed.py`:

```py
from typing import Literal
from colors import Color as Hue

def describe(value: Hue | Literal["stop"], Hue: int) -> None:
    match value:  # TODO: should error
        case "stop":
            pass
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
    match value:  # TODO: should error
        case "stop":
            pass
```

Importing the module under an alias here makes the enum available as `palette.Color`:

`module_alias.py`:

```py
from typing import Literal
import colors as palette

def describe(value: palette.Color | Literal["stop"]) -> None:
    match value:  # TODO: should error
        case "stop":
            pass
```

Here the annotation refers to the enum, but by the time the `match` runs, `palette.Color` has been
redefined to `None`.

`reassigned.py`:

```py
from typing import Literal
import colors as palette

def describe(value: palette.Color | Literal["stop"]) -> None:
    palette.Color = None  # ty: ignore[invalid-assignment]
    match value:  # TODO: should error
        case "stop":
            pass
```

The reassignment can also happen in a guard. If `palette.Color.RED` matches, the guard replaces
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
    match value:  # TODO: should error
        case palette.Color.RED if rebind():
            pass
        case "stop":
            pass
```

Two modules can each define an enum named `Color`. Here `colors.Color.BLUE` and
`other_colors.Color.BLUE` are distinct values, so our diagnostics use fully qualified names when
enumerating the missing branches:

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
    match value:  # TODO: should error
        case colors.Color.RED | other_colors.Color.RED:
            pass
```

## Placement of the suggested `case`

### Trailing comments

Adding a `case` branch in an autofix should leave the inline comment attached to `pass`:

```py
def describe(value: int | str) -> None:
    match value:  # TODO: should error
        case int():
            pass  # Kept with the existing `case`.
```

In a nested `match`, the last branch can also end with a comment on its own line. An autofix should
not disturb this placement:

```py
from typing import Literal

def nested(value: Literal[1, 2], enabled: bool) -> None:
    if enabled:
        match value:  # TODO: should error
            case 1:
                pass
                # This comment belongs to the existing `case`.
```

### A single-line `case` body

A single-line `case` gives us no indented body to use as a guide for a new branch in a possible
autofix.

```py
from typing import Literal

def describe(value: Literal["red", "green"]) -> None:
    # fmt: off
    match value:  # TODO: should error
        case "red": pass  # Kept with the existing `case`.
    # fmt: on
```
