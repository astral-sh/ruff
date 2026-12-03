# `pytest-assert-always-false` (`PT015`)

```toml
target-version = "py315"
lint.select = ["PT015"]
```

## Assertions that always fail

An assertion of a statically empty or false value always fails. Ruff includes empty literals and
recognized built-in constructor calls whose arguments are themselves empty. A nonempty list is
not reported.

```py
import pytest


def test_ok():
    assert [0]
```

```py
def test_error():
    # snapshot: pytest-assert-always-false
    assert None
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert False
    # snapshot: pytest-assert-always-false
    assert 0
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert 0.0
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert ""
    # snapshot: pytest-assert-always-false
    assert f""
    # snapshot: pytest-assert-always-false
    assert []
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert ()
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert {}
    # snapshot: pytest-assert-always-false
    assert list()
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert set()
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert tuple()
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert dict()
    # error: [pytest-assert-always-false] "Assertion always fails, replace with `pytest.fail()`"
    assert frozenset()
    # snapshot: pytest-assert-always-false
    assert list([])
    # snapshot: pytest-assert-always-false
    assert set(set())
    # snapshot: pytest-assert-always-false
    assert tuple("")
```

```snapshot
error[PT015]: Assertion always fails, replace with `pytest.fail()`
 --> src/mdtest_snippet.py:8:5
  |
8 |     assert None
  |     ^^^^^^^^^^^


error[PT015]: Assertion always fails, replace with `pytest.fail()`
  --> src/mdtest_snippet.py:12:5
   |
12 |     assert 0
   |     ^^^^^^^^


error[PT015]: Assertion always fails, replace with `pytest.fail()`
  --> src/mdtest_snippet.py:18:5
   |
18 |     assert f""
   |     ^^^^^^^^^^


error[PT015]: Assertion always fails, replace with `pytest.fail()`
  --> src/mdtest_snippet.py:20:5
   |
20 |     assert []
   |     ^^^^^^^^^


error[PT015]: Assertion always fails, replace with `pytest.fail()`
  --> src/mdtest_snippet.py:26:5
   |
26 |     assert list()
   |     ^^^^^^^^^^^^^


error[PT015]: Assertion always fails, replace with `pytest.fail()`
  --> src/mdtest_snippet.py:36:5
   |
36 |     assert list([])
   |     ^^^^^^^^^^^^^^^


error[PT015]: Assertion always fails, replace with `pytest.fail()`
  --> src/mdtest_snippet.py:38:5
   |
38 |     assert set(set())
   |     ^^^^^^^^^^^^^^^^^


error[PT015]: Assertion always fails, replace with `pytest.fail()`
  --> src/mdtest_snippet.py:40:5
   |
40 |     assert tuple("")
   |     ^^^^^^^^^^^^^^^^
```

Formatted string expressions, conversions and formatting specifications can produce nonempty
strings even when their embedded expression is empty. These cases are not reported; see [the
interpolation regression](https://github.com/astral-sh/ruff/issues/19935).

<!-- fmt:off -->

```py
def test_all_ok():
    assert f"{b""}"
    assert f"{""=}"
    assert f"{""!a}"
    assert f"{""!r}"
    assert f"{"":1}"

```

<!-- fmt:on -->
