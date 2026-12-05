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
