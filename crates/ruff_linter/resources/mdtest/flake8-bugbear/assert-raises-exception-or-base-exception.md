# `assert-raises-exception-or-base-exception` (`B017`)

```toml
target-version = "py315"
lint.select = ["B017"]
```

## Context-manager assertions

Catching `Exception` or `BaseException` in an exception assertion can hide unrelated failures.
Ruff reports broad unittest and pytest assertions, including keyword forms and assertions among
multiple context managers.

Captured exceptions, regular-expression assertions and specific exceptions are not reported.

```py
import asyncio
import unittest
import pytest, contextlib

CONSTANT = True


def something_else() -> None:
    for i in (1, 2, 3):
        print(i)


class Foo:
    pass


class Foobar(unittest.TestCase):
    def evil_raises(self) -> None:
        # snapshot: assert-raises-exception-or-base-exception
        with self.assertRaises(Exception):
            raise Exception("Evil I say!")

    def also_evil_raises(self) -> None:
        # snapshot: assert-raises-exception-or-base-exception
        with self.assertRaises(BaseException):
            raise Exception("Evil I say!")

    def context_manager_raises(self) -> None:
        with self.assertRaises(Exception) as ex:
            raise Exception("Context manager is good")
        self.assertEqual("Context manager is good", str(ex.exception))

    def regex_raises(self) -> None:
        with self.assertRaisesRegex(Exception, "Regex is good"):
            raise Exception("Regex is good")

    def raises_with_absolute_reference(self):
        with self.assertRaises(asyncio.CancelledError):
            Foo()
```

```snapshot
error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:20:14
   |
20 |         with self.assertRaises(Exception):
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B017]: Do not assert blind exception: `BaseException`
  --> src/mdtest_snippet.py:25:14
   |
25 |         with self.assertRaises(BaseException):
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Pytest context managers are checked independently; a positional message or explicit `match`
narrows the assertion.

```py
def test_pytest_raises():
    # snapshot: assert-raises-exception-or-base-exception
    with pytest.raises(Exception):
        raise ValueError("Hello")

    # snapshot: assert-raises-exception-or-base-exception
    with pytest.raises(Exception), pytest.raises(ValueError):
        raise ValueError("Hello")

    with pytest.raises(Exception, "hello"):
        raise ValueError("This is fine")

    with pytest.raises(Exception, match="hello"):
        raise ValueError("This is also fine")

    # snapshot: assert-raises-exception-or-base-exception
    with contextlib.nullcontext(), pytest.raises(Exception):
        raise ValueError("Multiple context managers")
```

```snapshot
error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:42:10
   |
42 |     with pytest.raises(Exception):
   |          ^^^^^^^^^^^^^^^^^^^^^^^^


error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:46:10
   |
46 |     with pytest.raises(Exception), pytest.raises(ValueError):
   |          ^^^^^^^^^^^^^^^^^^^^^^^^


error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:56:36
   |
56 |     with contextlib.nullcontext(), pytest.raises(Exception):
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^
```

The expected exception can also be passed by keyword to pytest or unittest.

```py
def test_pytest_raises_keyword():
    # snapshot: assert-raises-exception-or-base-exception
    with pytest.raises(expected_exception=Exception):
        raise ValueError("Should be flagged")


def test_assert_raises_keyword():
    class TestKwargs(unittest.TestCase):
        def test_method(self):
            # snapshot: assert-raises-exception-or-base-exception
            with self.assertRaises(exception=Exception):
                raise ValueError("Should be flagged")

            # snapshot: assert-raises-exception-or-base-exception
            with self.assertRaises(exception=BaseException):
                raise ValueError("Should be flagged")
```

```snapshot
error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:60:10
   |
60 |     with pytest.raises(expected_exception=Exception):
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:68:18
   |
68 |             with self.assertRaises(exception=Exception):
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B017]: Do not assert blind exception: `BaseException`
  --> src/mdtest_snippet.py:72:18
   |
72 |             with self.assertRaises(exception=BaseException):
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Callable assertions

Both libraries also accept a callable to execute. Broad exception classes are reported in this
form too, unless pytest receives a `match` expression.

```py
import unittest
import pytest


def something_else() -> None:
    for i in (1, 2, 3):
        print(i)


class Foo:
    pass


class Foobar(unittest.TestCase):
    def call_form_raises(self) -> None:
        # snapshot: assert-raises-exception-or-base-exception
        self.assertRaises(Exception, something_else)
        # snapshot: assert-raises-exception-or-base-exception
        self.assertRaises(BaseException, something_else)
```

```snapshot
error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:17:9
   |
17 |         self.assertRaises(Exception, something_else)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B017]: Do not assert blind exception: `BaseException`
  --> src/mdtest_snippet.py:19:9
   |
19 |         self.assertRaises(BaseException, something_else)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
def test_pytest_call_form() -> None:
    # snapshot: assert-raises-exception-or-base-exception
    pytest.raises(Exception, something_else)
    # snapshot: assert-raises-exception-or-base-exception
    pytest.raises(BaseException, something_else)

    pytest.raises(Exception, something_else, match="hello")
```

```snapshot
error[B017]: Do not assert blind exception: `Exception`
  --> src/mdtest_snippet.py:22:5
   |
22 |     pytest.raises(Exception, something_else)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B017]: Do not assert blind exception: `BaseException`
  --> src/mdtest_snippet.py:24:5
   |
24 |     pytest.raises(BaseException, something_else)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
