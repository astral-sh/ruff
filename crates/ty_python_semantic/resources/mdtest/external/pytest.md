# pytest

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["pytest==9.2.0"]

[analysis]
return-type-inference = "always"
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

## Fixture parameters

We infer the types of eligible parameters for which pytest supplies fixture values at runtime.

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

## Disabling fixture inference

```toml
[environment]
python-version = "3.13"
python = "/.venv"

[analysis]
pytest-fixture-inference = false
```

`/.venv/<path-to-site-packages>/_pytest/fixtures.pyi`:

```pyi
def fixture[F](func: F) -> F: ...
```

`test_user.py`:

```py
from _pytest.fixtures import fixture

@fixture
def username() -> str:
    return "Ada"

@fixture
def greeting(username):
    reveal_type(username)  # revealed: Unknown
    return f"Hello, {username}"

def test_user(username):
    reveal_type(username)  # revealed: Unknown

def test_annotated(username: int):
    reveal_type(username)  # revealed: int
```

## Inferring return types across fixtures

Inferred return types can be applied to fixture inference just as if the return types were manually
annotated.

`test_user.py`:

```py
import pytest

@pytest.fixture
def username():
    return "Ada"

@pytest.fixture
def greeting(username):
    return username.upper()

def test_user(username, greeting):
    reveal_type(username)  # revealed: Literal["Ada"]
    reveal_type(greeting)  # revealed: LiteralString
```

## Cyclic fixture dependencies

We complete inference for cyclic fixture dependencies even when inference begins at the test
parameter.

`test_cycle.py`:

```py
import pytest

def test_cycle(left):
    reveal_type(left)  # revealed: Divergent

@pytest.fixture
def left(right):
    return right

@pytest.fixture
def right(left):
    return left
```

## Cycles in fixture discovery

Resolving `resource` in `test_use` creates an inference cycle via the request for `resource` in
`test_check`. We break the cycle by provisionally assuming that no fixture matches that request.
This lets us infer that `test_check` returns `None`, in which case pytest uses the default fixture
name, `resource`.

`test_use.py`:

```py
def test_use(resource):
    reveal_type(resource)  # revealed: int
```

`conftest.py`:

```py
from test_provider import resource
```

`test_provider.py`:

```py
import pytest

def test_check(resource):
    reveal_type(resource)  # revealed: int

@pytest.fixture(name=test_check(1))
def resource() -> int:
    return 1
```

## Generator and async fixtures

### Generator fixtures

We respect pytest's special handling of generators: we infer the yielded value of a generator but do
not alter an iterator that is returned directly.

`test_numbers.py`:

```py
from collections.abc import Callable, Generator, Iterable, Iterator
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

def as_text(fn: Callable[[], int]):
    def wrapper() -> Iterator[str]:
        yield str(fn())

    return wrapper

@pytest.fixture(name="text")
@as_text
def text() -> int:
    return 42

def test_numbers(number, numbers, label, connection, text):
    reveal_type(number)  # revealed: int
    reveal_type(numbers)  # revealed: Iterator[int]
    reveal_type(label)  # revealed: str
    reveal_type(text)  # revealed: str
    with connection as value:
        reveal_type(value)  # revealed: str
```

### Async fixtures

We also mimic pytest's handling of async functions (assuming use of a suitable async plugin): we
await coroutine fixtures once, take the first value yielded by async generator fixtures, and we also
allow a synchronous fixture to provide an `Awaitable` directly.

`test_async.py`:

```py
from collections.abc import AsyncIterator, Awaitable
import pytest

async def get_value() -> int:
    return 42

@pytest.fixture
async def status() -> str:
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

class Client:
    def fetch(self) -> Awaitable[int]:
        return get_value()

# `use_fetch` replaces the async fixture with a synchronous method, so the plugin
# passes the awaitable directly to the test.
def use_fetch(_):
    return Client().fetch

@pytest.fixture(name="bound")
@use_fetch
async def bound() -> int:
    return 42

async def test_values(status, resource, pending, nested, bound):
    reveal_type(status)  # revealed: str
    reveal_type(resource)  # revealed: bytes
    reveal_type(pending)  # revealed: Awaitable[int]
    reveal_type(nested)  # revealed: Awaitable[int]
    reveal_type(bound)  # revealed: Awaitable[int]
```

### When a decorator makes the fixture value type ambiguous

When a decorator's return type makes it unclear whether the decorated fixture is a
generator/coroutine or a regular function returning the same type, we conservatively infer
`Unknown`.

`test_decorated.py`:

```py
from asyncio import Future
from collections.abc import Awaitable, Callable, Iterator
import pytest

def identity[T](fn: Callable[[], T]) -> Callable[[], T]:
    return fn

@pytest.fixture
@identity
def items() -> Iterator[str]:
    yield "one"

@pytest.fixture
@identity
def pending() -> Awaitable[int] | None:
    return None

# A `Future` is awaitable, but neither a coroutine nor a generator is a
# `Future`, so pytest injects the `Future` itself.
@pytest.fixture
@identity
def scheduled() -> Future[int]:
    return Future()

def test_decorated(items, pending, scheduled):
    reveal_type(items)  # revealed: Unknown
    reveal_type(pending)  # revealed: Unknown
    reveal_type(scheduled)  # revealed: Future[int]
```

## Generic fixtures

We fall back to `Unknown` when the fixture's value depends on a type parameter.

`test_user.py`:

```py
import pytest

@pytest.fixture
def empty_list[T]() -> list[T]:
    return []

def test_empty_list(empty_list):
    reveal_type(empty_list)  # revealed: Unknown

class Base[T]:
    default: T

    @pytest.fixture
    def username(self) -> T:
        return self.default

class TestUser(Base[str]):
    default = "Ada"

    def test_user(self, username):
        reveal_type(username)  # revealed: Unknown
```

## Conditional fixture definitions

We union the return values of two equally viable fixture definitions.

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

## Annotated fixture parameters

The annotation determines the parameter's type inside the function, even when it conflicts with the
fixture's value type.

`conftest.py`:

```py
import pytest

@pytest.fixture
def username() -> str:
    return "Ada"
```

`test_user.py`:

```py
from collections.abc import Iterator
import pytest

def test_username(username: int):  # snapshot: pytest-fixture-type-mismatch
    reveal_type(username)  # revealed: int

def test_keyword_only(*, username: int): ...  # error: [pytest-fixture-type-mismatch]
def test_positional_only(username: int, /): ...
def test_wider(username: object):
    reveal_type(username)  # revealed: object

@pytest.fixture
def size(username: bytes) -> Iterator[int | None]:  # error: [pytest-fixture-type-mismatch]
    yield len(username) or None

def test_size(size: int):  # error: [pytest-fixture-type-mismatch]
    reveal_type(size)  # revealed: int

def test_optional(size: int | None):
    reveal_type(size)  # revealed: int | None

def helper(username: int): ...
def test_default(username: int = 0): ...
def test_unresolved(missing: int): ...

class TestAccess:
    @pytest.fixture
    def api_key(self) -> str:
        return "token"

    @staticmethod
    def test_use(api_key: int): ...  # snapshot: pytest-fixture-type-mismatch
```

```snapshot
warning[pytest-fixture-type-mismatch]: Fixture `username` provides `str`, which is not assignable to the annotated type `int`
 --> src/test_user.py:4:29
  |
4 | def test_username(username: int):  # snapshot: pytest-fixture-type-mismatch
  |                             ^^^


warning[pytest-fixture-type-mismatch]: Fixture `api_key` provides `str`, which is not assignable to the annotated type `int`
  --> src/test_user.py:32:27
   |
32 |     def test_use(api_key: int): ...  # snapshot: pytest-fixture-type-mismatch
   |                           ^^^
```

## Unknown fixture value types

An unannotated fixture with an unknown return type provides too little information to report a
mismatch.

```toml
[environment]
python-version = "3.13"
python = "/.venv"

[analysis]
return-type-inference = "never"
```

`/.venv/<path-to-site-packages>/_pytest/fixtures.pyi`:

```pyi
def fixture[F](func: F) -> F: ...
```

`test_user.py`:

```py
from _pytest.fixtures import fixture

@fixture
def username():
    return "Ada"

def test_user(username: int):
    reveal_type(username)  # revealed: int
```
