## What it does

Reports `case` branches whose patterns cannot match any value remaining at that point in the `match`
statement.

## Why is this bad?

An unreachable case never runs. It can indicate a misspelled pattern or a case shadowed by an
earlier pattern.

## Example

```python
from typing import Literal


def pick(choice: Literal["primary", "backup"]) -> int:
    match choice:
        case "primray":  # error: [unreachable-case]
            return 0
        case "primary":
            return 1
        case "backup":
            return 2
```

Correct the pattern or remove the unreachable case. ty reports a case only when it can prove from
the subject type and preceding cases that the pattern cannot match.
