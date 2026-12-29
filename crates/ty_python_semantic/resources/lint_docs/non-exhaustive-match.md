## What it does

Detects `match` statements that may not cover every possible subject value.

## Why is this bad?

If no `case` matches, none of the `case` bodies runs, and execution continues after the `match`
statement. Missing a `case` can therefore leave a value unhandled, especially when a new member is
added to an enum or a union.

## Rule status

This rule is disabled by default. Exhaustive matches can make code more robust, but requiring every
match to be exhaustive is an opinionated choice: a non-exhaustive match can be intentional and is
not necessarily incorrect.

## Example

```py
from enum import Enum


class Direction(Enum):
    NORTH = 1
    SOUTH = 2


def describe(direction: Direction) -> None:
    match direction:  # error: [non-exhaustive-match]
        case Direction.NORTH:
            print("north")
```

Handle the missing `case`:

```py
def describe_complete(direction: Direction) -> None:
    match direction:
        case Direction.NORTH:
            print("north")
        case Direction.SOUTH:
            print("south")
```

If the other values are intentionally ignored, use a wildcard `case` to make that explicit:

```py
def describe_north(direction: Direction) -> None:
    match direction:
        case Direction.NORTH:
            print("north")
        case _:
            pass
```

## Known issues

A guard can prevent a `case` from running even when its pattern matches. ty can use some guards to
determine which values a `case` handles. For example, in a `match` on `value`, ty knows that
`case _ if value is None` handles `None`.

ty cannot always prove that guards cover every possibility. Here, every integer satisfies one of the
two guards, but ty cannot combine the comparisons to prove that the `match` is exhaustive.

```py
def describe_sign(value: int) -> None:
    match value:  # error: [non-exhaustive-match]
        case n if n >= 0:
            print("nonnegative")
        case n if n < 0:
            print("negative")
```

Since the first branch handles every nonnegative integer, the last branch can use a wildcard
instead.

```py
def describe_sign_complete(value: int) -> None:
    match value:
        case n if n >= 0:
            print("nonnegative")
        case _:
            print("negative")
```

## Fix safety

ty's autofix appends `case` branches that raise `NotImplementedError`. The fix is unsafe because
values that previously fell through the `match` now raise an exception. ty cannot infer what each
`case` branch should do, so after applying the fix you need to replace each placeholder with the
intended behavior.

If `NotImplementedError` is shadowed from the builtin scope, ty will show the suggested `case`
branches when rendering the diagnostic on the command line, but will not offer a quick fix in an
IDE.
