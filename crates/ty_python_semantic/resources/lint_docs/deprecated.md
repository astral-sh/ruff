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

An argument with a gradual type such as `Any` or `list[Any]` can leave several overloads possible. A
more precise type for that argument might select a non-deprecated overload, so ty warns only if all
the remaining overloads are deprecated.

When ty checks the members of a union separately, it warns if any member requires a deprecated
overload.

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
