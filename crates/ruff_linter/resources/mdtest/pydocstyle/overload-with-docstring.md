# `overload-with-docstring` (`D418`)

```toml
target-version = "py315"
lint.select = ["D418"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Overload docstrings in stubs

Ruff accepts a docstring on an overload declaration in a stub file.

```pyi
from typing import overload

@overload
def overloaded_func(a: int) -> str: ...
@overload
def overloaded_func(a: str) -> str:
    """Return the string form of ``a``."""
```
