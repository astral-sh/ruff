# Unreachable match cases

The `unreachable-case` rule reports cases that cannot match any value remaining after preceding
cases.

```toml
[rules]
unreachable-case = "warn"
```

## A pattern that cannot match the subject type

```py
from typing import Literal

def pick(choice: Literal["primary", "backup"]) -> int:
    match choice:
        case "primray":  # snapshot: unreachable-case
            return 0
        case "primary":
            return 1
        case "backup":
            return 2
```

```snapshot
warning[unreachable-case]: Case is unreachable
 --> src/mdtest_snippet.py:5:14
  |
5 |         case "primray":  # snapshot: unreachable-case
  |              ^^^^^^^^^ This pattern cannot match any remaining value
```

## A case shadowed by an earlier case

```py
from typing import Literal

def duplicate(value: Literal[1, 2]) -> None:
    match value:
        case 1:
            pass
        case 1:  # error: [unreachable-case] "Case is unreachable"
            pass
        case 2:
            pass
```

## A nested class pattern over a generic union

The nested literal pattern can make the whole class pattern impossible, even though the subject
types share the same generic class.

```py
from typing import Generic, Literal, TypeVar

Tag = TypeVar("Tag")
Value = TypeVar("Value")

class Won(Generic[Tag, Value]):
    __match_args__ = ("tag", "value")
    tag: Tag
    value: Value

def generic_union(
    choice: Won[Literal["primary"], int] | Won[Literal["backup"], str],
) -> None:
    match choice:
        case Won("primray", value):  # snapshot: unreachable-case
            reveal_type(value)  # revealed: Never

def generic_union_without_capture(
    choice: Won[Literal["primary"], int] | Won[Literal["backup"], str],
) -> None:
    match choice:
        case Won("primray", _):  # error: [unreachable-case] "Case is unreachable"
            pass
```

```snapshot
warning[unreachable-case]: Case is unreachable
  --> src/mdtest_snippet.py:15:14
   |
15 |         case Won("primray", value):  # snapshot: unreachable-case
   |              ^^^^^^^^^^^^^^^^^^^^^ This pattern cannot match any remaining value
```

## Unknown values are not reported

When the subject has an open-ended type, a literal pattern may still match even if its value is not
listed elsewhere.

```py
def open_string(value: str) -> None:
    match value:
        case "primray":
            pass
```
