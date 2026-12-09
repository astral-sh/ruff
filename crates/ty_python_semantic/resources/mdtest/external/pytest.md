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

## Fixture parameters

Pytest injects fixtures into tests and into other fixtures. A fixture in `conftest.py` is available
even when the test module doesn't import it.

`conftest.py`:

```py
import pytest

@pytest.fixture
def username() -> str:
    return "Ada"
```

`test_user.py`:

```py
import pytest

@pytest.fixture
def user_id(username) -> int:
    reveal_type(username)  # revealed: str
    return len(username)

def test_user(username, user_id, tmp_path):
    reveal_type(username)  # revealed: str
    reveal_type(user_id)  # revealed: int
    reveal_type(tmp_path)  # revealed: Path
    username.missing  # error: [missing-attribute]

def helper(username):
    reveal_type(username)  # revealed: Unknown

def test_annotated(username: object):
    reveal_type(username)  # revealed: object

def test_default(username=None):
    reveal_type(username)  # revealed: Unknown | None

@pytest.mark.parametrize("username", [1])
def test_parametrized(username):
    reveal_type(username)  # revealed: Unknown
```

## Generator fixtures

Pytest injects a generator fixture's yielded value. A fixture that returns an iterator directly
provides the iterator itself.

`test_numbers.py`:

```py
from collections.abc import Generator, Iterable, Iterator
from contextlib import contextmanager
import pytest

@pytest.fixture
def number() -> Iterator[int]:
    yield 1

@pytest.fixture
def numbers() -> Iterator[int]:
    return iter([1])

@pytest.fixture
def label() -> Iterable[str]:
    yield "one"

@pytest.fixture
@contextmanager
def connection() -> Generator[str]:
    yield "connected"

def test_numbers(number, numbers, label, connection):
    reveal_type(number)  # revealed: int
    reveal_type(numbers)  # revealed: Iterator[int]
    reveal_type(label)  # revealed: str
    with connection as value:
        reveal_type(value)  # revealed: str
```

## Async fixtures

Plugins such as pytest-asyncio and AnyIO await coroutine fixtures once and take the yielded value of
async generator fixtures. A synchronous fixture can provide an awaitable directly.

`test_async.py`:

```py
from collections.abc import AsyncIterator, Awaitable
import pytest

async def get_value() -> int:
    return 42

@pytest.fixture
@pytest.mark.asyncio
async def marked() -> str:
    return "ready"

@pytest.fixture
async def resource() -> AsyncIterator[bytes]:
    yield b"data"

@pytest.fixture
def pending() -> Awaitable[int]:
    return get_value()

@pytest.fixture
async def nested() -> Awaitable[int]:
    return get_value()

async def test_values(marked, resource, pending, nested):
    reveal_type(marked)  # revealed: str
    reveal_type(resource)  # revealed: bytes
    reveal_type(pending)  # revealed: Awaitable[int]
    reveal_type(nested)  # revealed: Awaitable[int]
```

## Inherited fixtures

An inherited fixture can depend on a fixture that each subclass implements differently. If the base
fixture only raises `NotImplementedError`, its annotation doesn't tell us what pytest injects into
the inherited fixture.

`test_user.py`:

```py
from collections.abc import Iterator
from typing import Self
import pytest

class Base:
    @pytest.fixture
    def current(self) -> Self:
        return self

    @pytest.fixture
    def username(self) -> Iterator[str]:
        raise NotImplementedError

    @pytest.fixture
    def greeting(self, username) -> str:
        reveal_type(username)  # revealed: Unknown
        return username.upper()

class TestUser(Base):
    @pytest.fixture
    def username(self) -> Iterator[str]:
        yield "Ada"

    def test_user(self, current, username, greeting):
        reveal_type(current)  # revealed: TestUser
        reveal_type(username)  # revealed: str
```

## Conditional fixture definitions

`test_value.py`:

```py
import pytest
import random

if random.choice([True, False]):
    @pytest.fixture
    def value() -> int:
        return 1

else:
    @pytest.fixture
    def value() -> str:
        return "one"

def test_value(value):
    reveal_type(value)  # revealed: int | str
```

## Unknown fixture value types

An unannotated fixture with an unknown return type provides too little information to report a
mismatch.

`test_user.py`:

```py
import pytest

@pytest.fixture
def username():
    return "Ada"

def test_user(username: int):
    reveal_type(username)  # revealed: int
```
