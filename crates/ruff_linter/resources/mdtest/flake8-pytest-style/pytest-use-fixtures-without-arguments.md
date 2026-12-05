# `pytest-use-fixtures-without-arguments` (`PT026`)

```toml
target-version = "py315"
lint.select = ["PT026"]
```

## Empty usefixtures marks

A `usefixtures` mark without fixture names has no effect. Ruff offers an unsafe deletion for both
the empty call and the bare decorator. Other marks and `usefixtures` with an argument are left
unchanged.

```py
import pytest


@pytest.mark.usefixtures("a")
def test_ok():
    pass


@pytest.mark.foo()
def test_ok_another_mark_with_parens():
    pass


@pytest.mark.foo
def test_ok_another_mark_no_parens():
    pass
```

```py
# snapshot: pytest-use-fixtures-without-arguments
@pytest.mark.usefixtures()
def test_error_with_parens():
    pass


# snapshot: pytest-use-fixtures-without-arguments
@pytest.mark.usefixtures
def test_error_no_parens():
    pass
```

```snapshot
error[PT026]: Useless `pytest.mark.usefixtures` without arguments
  --> src/mdtest_snippet.py:18:1
   |
18 | @pytest.mark.usefixtures()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `usefixtures` decorator or pass arguments
   |
17 | # snapshot: pytest-use-fixtures-without-arguments
   - @pytest.mark.usefixtures()
18 +
19 | def test_error_with_parens():
   |
note: This is an unsafe fix and may change runtime behavior


error[PT026]: Useless `pytest.mark.usefixtures` without arguments
  --> src/mdtest_snippet.py:24:1
   |
24 | @pytest.mark.usefixtures
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `usefixtures` decorator or pass arguments
   |
23 | # snapshot: pytest-use-fixtures-without-arguments
   - @pytest.mark.usefixtures
24 +
25 | def test_error_no_parens():
   |
note: This is an unsafe fix and may change runtime behavior
```
