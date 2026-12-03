# `pytest-fixture-positional-arguments` (`PT002`)

```toml
target-version = "py315"
lint.select = ["PT002"]
```

## Fixture configuration

Fixture configuration is passed by keyword. Empty decorator calls and keyword-only configuration
are allowed; positional arguments are reported even when keywords are present too.

```py
import pytest


@pytest.fixture()
def my_fixture():  # OK no args
    return 0


@pytest.fixture(scope="module")
def my_fixture():  # OK only kwargs
    return 0
```

```py
# snapshot: pytest-fixture-positional-arguments
@pytest.fixture("module")
def my_fixture():  # Error only args
    return 0


# snapshot: pytest-fixture-positional-arguments
@pytest.fixture("module", autouse=True)
def my_fixture():  # Error mixed
    return 0
```

```snapshot
error[PT002]: Configuration for fixture `my_fixture` specified via positional args, use kwargs
  --> src/mdtest_snippet.py:13:1
   |
13 | @pytest.fixture("module")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^


error[PT002]: Configuration for fixture `my_fixture` specified via positional args, use kwargs
  --> src/mdtest_snippet.py:19:1
   |
19 | @pytest.fixture("module", autouse=True)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
