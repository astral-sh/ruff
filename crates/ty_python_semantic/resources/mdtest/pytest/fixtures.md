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
```

```snapshot
warning[pytest-fixture-type-mismatch]: Fixture `username` provides `str`, which is not assignable to the annotated type `int`
 --> src/test_user.py:4:29
  |
4 | def test_username(username: int):  # snapshot: pytest-fixture-type-mismatch
  |                             ^^^
```
