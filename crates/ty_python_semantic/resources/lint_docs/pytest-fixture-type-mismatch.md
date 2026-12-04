## What it does

Checks whether the value provided by a pytest fixture is assignable to the annotated type of a
parameter that requests it. This applies to both tests and fixtures that depend on other fixtures.

ty skips this check when `analysis.pytest-fixture-inference` is disabled.

## Why is this bad?

Pytest injects fixtures by name. If a parameter's annotation is too narrow, the function may use the
injected value in ways that fail at runtime.

## Example

```python {data-mdtest="ignore"}
import pytest


@pytest.fixture
def username() -> str:
    return "Ada"


def test_username(username: int):
    assert username > 0
```

Use an annotation that accepts the fixture value, or omit the annotation and let ty infer the type.

```python {data-mdtest="ignore"}
def test_username(username: str):
    assert username.isalpha()
```
