# `pytest-fail-without-message` (`PT016`)

```toml
target-version = "py315"
lint.select = ["PT016"]
```

## Failure messages

A nonempty positional message or a nonempty `msg` or `reason` keyword describes the failure. Ruff
reports missing or empty messages, including empty f-strings.

```py
import pytest


# OK
def f():
    pytest.fail("this is a failure")


def f():
    pytest.fail(msg="this is a failure")


def f():
    pytest.fail(reason="this is a failure")
```

```py
def f():
    # snapshot: pytest-fail-without-message
    pytest.fail()
    # error: [pytest-fail-without-message] "No message passed to `pytest.fail()`"
    pytest.fail("")
    # error: [pytest-fail-without-message] "No message passed to `pytest.fail()`"
    pytest.fail(f"")
    # error: [pytest-fail-without-message] "No message passed to `pytest.fail()`"
    pytest.fail(msg="")
    # error: [pytest-fail-without-message] "No message passed to `pytest.fail()`"
    pytest.fail(msg=f"")
    # error: [pytest-fail-without-message] "No message passed to `pytest.fail()`"
    pytest.fail(reason="")
    # error: [pytest-fail-without-message] "No message passed to `pytest.fail()`"
    pytest.fail(reason=f"")
```

```snapshot
error[PT016]: No message passed to `pytest.fail()`
  --> src/mdtest_snippet.py:17:5
   |
17 |     pytest.fail()
   |     ^^^^^^^^^^^
```

Template strings are not classified as empty messages by this rule.

```py
def g():
    pytest.fail(t"")
    pytest.fail(msg=t"")
    pytest.fail(reason=t"")
```
