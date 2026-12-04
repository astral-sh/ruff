# Pytest fixtures

```toml
[environment]
python = "/.venv"
python-version = "3.13"

[analysis]
return-type-inference = "always"
```

## Inferred fixture return types

`/.venv/<path-to-site-packages>/_pytest/fixtures.pyi`:

```pyi
def fixture[F](func: F) -> F: ...
```

Resolving a parameter before either fixture body must also terminate for cyclic dependencies.

`test_cycle.py`:

```py
from _pytest.fixtures import fixture

def test_cycle(left):
    reveal_type(left)  # revealed: Divergent

@fixture
def left(right):
    return right

@fixture
def right(left):
    return left
```

`test_user.py`:

```py
from _pytest.fixtures import fixture

@fixture
def username():
    return "Ada"

@fixture
def greeting(username):
    return username.upper()

def test_user(username, greeting):
    reveal_type(username)  # revealed: Literal["Ada"]
    reveal_type(greeting)  # revealed: LiteralString
```

## Decorated async fixtures

A decorator can replace a fixture with an async function or a synchronous function that returns a
coroutine. An async plugin awaits only the former. If the decorator exposes just a callable
signature, we cannot tell which value the test receives.

`/.venv/<path-to-site-packages>/_pytest/fixtures.pyi`:

```pyi
from collections.abc import Callable

def fixture[F](*, name: str) -> Callable[[F], F]: ...
```

`wrappers.pyi`:

```pyi
from asyncio import Future
from collections.abc import Callable, Coroutine
from typing import Any

type Fetch = Callable[[], Coroutine[Any, Any, str]]

def traced(fn: Fetch) -> Fetch: ...
def scheduled(fn: Fetch) -> Callable[[], Future[str]]: ...
async def fetch() -> str: ...

class Deferred:
    def __init__(self, fn: Fetch): ...
    async def run(self) -> str: ...
    def __call__(self) -> Coroutine[Any, Any, str]: ...
```

`test_wrapped.py`:

```py
from _pytest.fixtures import fixture
from wrappers import Deferred, Fetch, fetch, scheduled, traced

def eager(fn: Fetch):
    return fetch

def run(fn: Fetch):
    return Deferred(fn).run

def deferred(fn: Fetch):
    return Deferred(fn).__call__

@fixture(name="token")
@traced
async def token() -> str:
    return "abc"

@fixture(name="ready")
@eager
async def ready() -> str:
    return "abc"

@fixture(name="pending")
@deferred
async def pending() -> str:
    return "abc"

@fixture(name="task")
@scheduled
async def task() -> str:
    return "abc"

@fixture(name="bound")
@run
async def bound() -> str:
    return "abc"

@fixture(name="instance")
@Deferred
async def instance() -> str:
    return "abc"

async def test_tokens(token, ready, pending, task, bound, instance):
    reveal_type(token)  # revealed: Unknown
    reveal_type(ready)  # revealed: str
    reveal_type(pending)  # revealed: Coroutine[Any, Any, str]
    reveal_type(task)  # revealed: Future[str]
    reveal_type(bound)  # revealed: str
    reveal_type(instance)  # revealed: Coroutine[Any, Any, str]
```

## Annotated fixture parameters

The annotation determines the parameter's type inside the function, even when it conflicts with the
fixture's value type.

`/.venv/<path-to-site-packages>/_pytest/fixtures.pyi`:

```pyi
def fixture[F](func: F) -> F: ...
```

`conftest.py`:

```py
from _pytest.fixtures import fixture

@fixture
def username() -> str:
    return "Ada"
```

`test_user.py`:

```py
from _pytest.fixtures import fixture
from collections.abc import Iterator

def test_username(username: int):  # snapshot: pytest-fixture-type-mismatch
    reveal_type(username)  # revealed: int

def test_keyword_only(*, username: int): ...  # error: [pytest-fixture-type-mismatch]
def test_positional_only(username: int, /): ...
def test_wider(username: object):
    reveal_type(username)  # revealed: object

@fixture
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
    @fixture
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
