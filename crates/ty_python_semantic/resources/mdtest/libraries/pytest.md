# Pytest fixtures

## Only the pytest-asyncio stubs are available

We can infer a fixture parameter from `pytest_asyncio.fixture` even when we can't resolve
`_pytest.fixtures`.

```toml
[environment]
extra-paths = ["/packages"]
```

`/packages/pytest_asyncio/plugin.pyi`:

```pyi
def fixture[T](f: T) -> T: ...
```

`/packages/pytest_asyncio/__init__.pyi`:

```pyi
from .plugin import fixture as fixture
```

`test_example.py`:

```py
import pytest_asyncio

@pytest_asyncio.fixture
async def port() -> int:
    return 8000

def test_server(port):
    reveal_type(port)  # revealed: int
```
