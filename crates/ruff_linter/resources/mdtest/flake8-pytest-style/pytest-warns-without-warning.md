# `pytest-warns-without-warning` (`PT029`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PT029"]
```

## Expected warning

Calling `pytest.warns()` without an expected warning accepts any warning category. Ruff reports the call so the test can name the warning it expects.

```py
import pytest


def test_unspecified_warning():
    # snapshot: pytest-warns-without-warning
    with pytest.warns():
        pass
```

```snapshot
error[PT029]: Set the expected warning in `pytest.warns()`
 --> src/mdtest_snippet.py:6:10
  |
6 |     with pytest.warns():
  |          ^^^^^^^^^^^^
```

Specifying the expected warning category is accepted.

```py
def test_expected_warning():
    with pytest.warns(UserWarning):
        pass
```
