# `pytest-assert-in-except` (`PT017`)

```toml
target-version = "py315"
lint.select = ["PT017"]
```

## Assertions about caught exceptions

Use `pytest.raises` to inspect an expected exception. Ruff reports assertions on the caught
exception inside its `except` block, including assertions that reference it more than once.

```py
import pytest


def test_ok():
    try:
        something()
    except Exception as e:
        something_else()

    with pytest.raises(ZeroDivisionError) as e:
        1 / 0
    assert e.value.message
```

```py
def test_error():
    try:
        something()
    except Exception as e:
        # snapshot: pytest-assert-in-except
        assert e.message, "blah blah"


def test_error_with_multiple_exception_references():
    try:
        something()
    except Exception as e:
        # snapshot: pytest-assert-in-except
        assert len(e.args) == 1, e.args
```

```snapshot
error[PT017]: Found assertion on exception `e` in `except` block, use `pytest.raises()` instead
  --> src/mdtest_snippet.py:18:9
   |
18 |         assert e.message, "blah blah"
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PT017]: Found assertion on exception `e` in `except` block, use `pytest.raises()` instead
  --> src/mdtest_snippet.py:26:9
   |
26 |         assert len(e.args) == 1, e.args
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
