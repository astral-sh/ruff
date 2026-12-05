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

## `LocalPath.join` patch

Until all supported pytest versions include
[this fix](https://github.com/pytest-dev/pytest/pull/15618), we carry a patch that corrects the
annotation of the `join` method of the `LocalPath` instance returned by pytest's built-in `tmpdir`
fixture.

### Pytest's annotation

```py
from _pytest._py.path import LocalPath

def example(tmpdir: LocalPath):
    reveal_type(tmpdir.join)  # revealed: bound method LocalPath.join(*args: str | PathLike[str], abs: bool = False) -> LocalPath
```

### Custom stubs

A custom stub may already accept strings. We preserve its annotation, (including, for example, a
narrower choice of path types).

`/.venv/<path-to-site-packages>/_pytest-stubs/py.typed`:

```text
partial
```

`/.venv/<path-to-site-packages>/_pytest-stubs/_py/path.pyi`:

```pyi
from pathlib import Path

class LocalPath:
    def join(self, *args: str | Path, abs: bool = False) -> LocalPath: ...
```

```py
from _pytest._py.path import LocalPath

def example(tmpdir: LocalPath):
    reveal_type(tmpdir.join)  # revealed: bound method LocalPath.join(*args: str | Path, abs: bool = False) -> LocalPath
```
