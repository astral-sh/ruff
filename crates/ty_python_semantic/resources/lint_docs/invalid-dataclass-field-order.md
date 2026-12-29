## What it does

Checks for dataclass definitions where required positional-or-keyword fields are defined after
positional-or-keyword fields with default values.

## Why is this bad?

In dataclasses, all positional-or-keyword fields that are "required" (do not have default values)
must be defined before any positional-or-keyword fields with default values. `@dataclass` raises
`TypeError` at runtime if the generated `__init__` would place a required positional-or-keyword
parameter after one with a default.

## Example

```python
from dataclasses import dataclass


@dataclass
class Example:
    x: int = 1  # Positional-or-keyword field with default value
    # Required positional-or-keyword field after one with a default
    y: str  # error
```

## Use instead

To fix this diagnostic, either reorder your dataclass fields:

```py
from dataclasses import dataclass


# Fine
@dataclass
class FixedExample:
    y: str
    x: int = 1
```

Or make all fields on your dataclass keyword-only:

```py
# Also fine
@dataclass(kw_only=True)
class FixedExample2:
    x: int = 1
    y: str
```

Or make only some fields on your dataclass keyword-only:

```py
from dataclasses import KW_ONLY


# Also fine
@dataclass
class FixedExample2:
    x: int = 1
    _: KW_ONLY
    y: str
```

## Rule history

- v0.0.102: Renamed from `dataclass-field-order`.

    `dataclass-field-order` remains as a compatibility alias for this rule.
