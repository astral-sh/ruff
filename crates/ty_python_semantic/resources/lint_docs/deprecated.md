## What it does

Checks for uses of deprecated items.

## Why is this bad?

Deprecated items should no longer be used.

## Examples

```toml
[environment]
python-version = "3.13"
```

```python
import warnings


@warnings.deprecated("use new_func instead")
def old_func(): ...


old_func()  # error: [deprecated]
```

If an argument of type `Any` leaves several overloads possible, ty warns only if all of them are
deprecated. When ty checks the members of a union separately, it warns if any member requires a
deprecated overload.

```python
from typing import Any, overload


@overload
@warnings.deprecated("Pass an integer instead")
def convert(value: str) -> int: ...
@overload
def convert(value: int) -> int: ...
def convert(value: str | int) -> int:
    return int(value)


def example(dynamic: Any, union: int | str):
    convert(dynamic)  # ok
    convert(union)  # error: [deprecated]
```
