# `pytest-raises-without-exception` (`PT010`)

```toml
target-version = "py315"
lint.select = ["PT010"]
```

## Expected exception or predicate

A bare `pytest.raises()` call lacks an expected exception. Calls with an exception type, `match`,
`check`, or both predicates are accepted.

```py
import pytest


def test_missing_exception():
    # snapshot: pytest-raises-without-exception
    with pytest.raises():
        pass
```

```snapshot
error[PT010]: Set the expected exception in `pytest.raises()`
 --> src/mdtest_snippet.py:6:10
  |
6 |     with pytest.raises():
  |          ^^^^^^^^^^^^^
```

```py
def test_expected_exception():
    with pytest.raises(UnicodeError):
        pass


def test_match_only():
    with pytest.raises(match="some error message"):
        pass


def test_check_only():
    with pytest.raises(check=lambda e: True):
        pass


def test_match_and_check():
    with pytest.raises(match="some error message", check=lambda e: True):
        pass
```
