## What it does

Checks for named imports and attribute accesses that rely on a module in your project implicitly
re-exporting a name it imports from another module.

The rule skips re-exports from third-party packages. A package may document a name as part of its
public API without explicitly re-exporting it.

The rule also skips wildcard imports (`from module import *`) and modules that define `__all__` when
ty can't determine which names it contains.

## Why is this bad?

A module may import a name solely for its own use. If the module later removes or renames that
import, code that relies on the name can break even though the module's public API hasn't changed.

## Examples

`api.py`:

```python
from pathlib import Path
```

`main.py`:

```python
from api import Path  # error: [implicit-reexport]
```

Import `Path` directly from `pathlib`. If `Path` is part of the public API of `api`, make the
re-export explicit in `api.py` by writing `from pathlib import Path as Path` or including `"Path"`
in `__all__`.

## Default level

This rule is disabled by default. Enabling it leaves the inferred types of runtime imports
unchanged. In stub files, ty always requires explicit re-exports.
