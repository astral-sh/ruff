## What it did

Checked for type guard function calls without a valid target.

## Examples

```toml
[environment]
python-version = "3.13"
```

```python
from typing import TypeIs


def is_int(value: object = object()) -> TypeIs[int]:
    return isinstance(value, int)


# no positional narrowing target
is_int()  # error

# narrowing target passed by keyword
is_int(value=1)  # error
```
