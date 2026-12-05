# Pytest's `LocalPath.join`

```toml
[environment]
python = "/.venv"
python-version = "3.13"
```

## Custom stubs

ty preserves a custom signature that ties the return type to the path arguments. The workaround also
leaves other classes' `join` methods unchanged.

`/.venv/<path-to-site-packages>/_pytest/_py/path.pyi`:

```pyi
from os import PathLike

class LocalPath:
    def join[T: PathLike[str]](self, *args: T) -> T: ...

class Other:
    def join(self, *args: PathLike[str]) -> None: ...
```

```py
from _pytest._py.path import LocalPath, Other

LocalPath().join("file.txt")  # error: [invalid-argument-type]
Other().join("file.txt")  # error: [invalid-argument-type]
```
