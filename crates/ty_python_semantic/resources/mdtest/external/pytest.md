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
    username.upper()
    username.missing  # error: [missing-attribute]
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
async def value() -> int:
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

async def test_values(value, marked, resource, pending, nested):
    reveal_type(value)  # revealed: int
    reveal_type(marked)  # revealed: str
    reveal_type(resource)  # revealed: bytes
    reveal_type(pending)  # revealed: Awaitable[int]
    reveal_type(nested)  # revealed: Awaitable[int]
```

## Inherited fixtures

`test_inherited.py`:

```py
from typing import Self
import pytest

class Base:
    @pytest.fixture
    def current(self) -> Self:
        return self

class TestChild(Base):
    def test_current(self, current):
        reveal_type(current)  # revealed: TestChild
```

## Parameters with the same name as a fixture

`test_user.py`:

```py
import pytest

@pytest.fixture
def username() -> str:
    return "Ada"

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
