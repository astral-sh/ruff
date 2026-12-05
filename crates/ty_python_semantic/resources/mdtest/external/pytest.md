# pytest

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["pytest==9.0.1"]
```

## `pytest.fail`

Make sure that we recognize `pytest.fail` calls as terminal:

```py
import pytest

def some_runtime_condition() -> bool:
    return True

def test_something():
    if not some_runtime_condition():
        pytest.fail("Runtime condition failed")

        no_error_here_this_is_unreachable
```

## `LocalPath.join`

The legacy `tmpdir` fixture provides a `LocalPath`. Its `join` method accepts strings and path-like
objects in the same call.

```py
from _pytest._py.path import LocalPath
from os import PathLike

def example(tmpdir: LocalPath, directory: PathLike[str], name: str):
    reveal_type(tmpdir.join)  # revealed: bound method LocalPath.join(*args: str | PathLike[str], abs: bool = False) -> LocalPath
    tmpdir.join(directory, name, "file.txt", abs=True)  # ok
    tmpdir.join(b"file.txt")  # error: [invalid-argument-type]
    tmpdir.join("file.txt", abs="yes")  # error: [invalid-argument-type]
```
