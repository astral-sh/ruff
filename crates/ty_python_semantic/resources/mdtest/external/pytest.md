# pytest

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["pytest==9.2.0"]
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

## `pytest.importorskip`

`pytest.importorskip` either returns the requested module or skips the test. When ty can resolve the
module name, it checks attribute access just as it would for a regular import.

```py
import pytest

def test_factorial():
    math = pytest.importorskip("math")
    reveal_type(math)  # revealed: <module 'math'>
    assert math.factorial(5) == 120  # ok
    assert math.factoral(5) == 120  # error: [missing-attribute]
```

A dotted name selects the submodule. Optional arguments don't change which module pytest returns.

```py
def test_collections_abc():
    abc = pytest.importorskip(modname="collections.abc", reason="Requires collections.abc")
    reveal_type(abc)  # revealed: <module 'collections.abc'>
```

If the module cannot be resolved, we fall back to `Any`:

```py
def test_missing_dependency():
    reveal_type(pytest.importorskip("missing_dependency"))  # revealed: Any

def load(name: str):
    reveal_type(pytest.importorskip(name))  # revealed: Any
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
