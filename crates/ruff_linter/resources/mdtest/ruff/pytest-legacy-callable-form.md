# `pytest-legacy-callable-form` (`RUF061`)

```toml
lint.select = ["RUF061"]
```

An extra positional argument is invalid in the context-manager form, but recommending that form is
unhelpful when the call is already a `with` context expression.

## `pytest.raises`

Legacy calls in the body are still reported.

```py
import pytest


def func(a, b):
    return a / b


def test_error_nested_in_with():
    with pytest.raises(ValueError, "oops"):  # ok
        # error: [pytest-legacy-callable-form]
        pytest.raises(ZeroDivisionError, func, 1, b=0)
```

## `pytest.warns`

```py
import pytest


def test_ok_positional_args():
    with pytest.warns(UserWarning, "oops"):  # ok
        pass
```

## `pytest.deprecated_call`

```py
import pytest


def test_ok_positional_args():
    with pytest.deprecated_call("oops"):  # ok
        pass
```

## Callable form of pytest.raises

```toml
target-version = "py315"
lint.select = ["RUF061"]
```

The context-manager form of `pytest.raises` is accepted, with or without binding the exception
information.

```py
import pytest


def func(a, b):
    return a / b


def test_ok():
    with pytest.raises(ValueError):
        raise ValueError


def test_ok_as():
    with pytest.raises(ValueError) as excinfo:
        raise ValueError
```

Passing the callable and its arguments directly is reported, with an unsafe rewrite into a `with`
statement.

```py
def test_error_trivial():
    # snapshot: pytest-legacy-callable-form
    pytest.raises(ZeroDivisionError, func, 1, b=0)
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.raises()`
  --> src/mdtest_snippet.py:18:5
   |
18 |     pytest.raises(ZeroDivisionError, func, 1, b=0)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.raises()` as a context-manager
   |
17 |     # snapshot: pytest-legacy-callable-form
   -     pytest.raises(ZeroDivisionError, func, 1, b=0)
18 +     with pytest.raises(ZeroDivisionError):
19 +         func(1, b=0)
20 | def test_error_match():
   |
note: This is an unsafe fix and may change runtime behavior
```

A chained `.match()` becomes the context manager’s `match` argument.

```py
def test_error_match():
    # snapshot: pytest-legacy-callable-form
    pytest.raises(ZeroDivisionError, func, 1, b=0).match("division by zero")
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.raises()`
  --> src/mdtest_snippet.py:21:5
   |
21 |     pytest.raises(ZeroDivisionError, func, 1, b=0).match("division by zero")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.raises()` as a context-manager
   |
20 |     # snapshot: pytest-legacy-callable-form
   -     pytest.raises(ZeroDivisionError, func, 1, b=0).match("division by zero")
21 +     with pytest.raises(ZeroDivisionError, match="division by zero"):
22 +         func(1, b=0)
23 | def test_error_assign():
   |
note: This is an unsafe fix and may change runtime behavior
```

An assignment can bind the context manager’s exception information instead.

```py
def test_error_assign():
    # snapshot: pytest-legacy-callable-form
    excinfo = pytest.raises(ZeroDivisionError, func, 1, b=0)
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.raises()`
  --> src/mdtest_snippet.py:24:15
   |
24 |     excinfo = pytest.raises(ZeroDivisionError, func, 1, b=0)
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.raises()` as a context-manager
   |
23 |     # snapshot: pytest-legacy-callable-form
   -     excinfo = pytest.raises(ZeroDivisionError, func, 1, b=0)
24 +     with pytest.raises(ZeroDivisionError) as excinfo:
25 +         func(1, b=0)
26 | def test_error_kwargs():
   |
note: This is an unsafe fix and may change runtime behavior
```

The callable and expected exception may also be supplied by keyword.

```py
def test_error_kwargs():
    # snapshot: pytest-legacy-callable-form
    pytest.raises(func=func, expected_exception=ZeroDivisionError)
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.raises()`
  --> src/mdtest_snippet.py:27:5
   |
27 |     pytest.raises(func=func, expected_exception=ZeroDivisionError)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.raises()` as a context-manager
   |
26 |     # snapshot: pytest-legacy-callable-form
   -     pytest.raises(func=func, expected_exception=ZeroDivisionError)
27 +     with pytest.raises(ZeroDivisionError):
28 +         func()
29 | def test_error_multi_statement():
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix keeps a later assertion that uses the bound exception information.

```py
def test_error_multi_statement():
    # snapshot: pytest-legacy-callable-form
    excinfo = pytest.raises(ValueError, int, "hello")
    assert excinfo.match("^invalid literal")
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.raises()`
  --> src/mdtest_snippet.py:30:15
   |
30 |     excinfo = pytest.raises(ValueError, int, "hello")
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.raises()` as a context-manager
   |
29 |     # snapshot: pytest-legacy-callable-form
   -     excinfo = pytest.raises(ValueError, int, "hello")
30 +     with pytest.raises(ValueError) as excinfo:
31 +         int("hello")
32 |     assert excinfo.match("^invalid literal")
   |
note: This is an unsafe fix and may change runtime behavior
```

A supplied lambda is called inside the context manager.

```py
def test_error_lambda():
    # snapshot: pytest-legacy-callable-form
    pytest.raises(ZeroDivisionError, lambda: 1 / 0)
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.raises()`
  --> src/mdtest_snippet.py:34:5
   |
34 |     pytest.raises(ZeroDivisionError, lambda: 1 / 0)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.raises()` as a context-manager
   |
33 |     # snapshot: pytest-legacy-callable-form
   -     pytest.raises(ZeroDivisionError, lambda: 1 / 0)
34 +     with pytest.raises(ZeroDivisionError):
35 +         (lambda: 1 / 0)()
36 | def test_error_mixed_argument_order(args):
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix preserves the order of arguments passed to the callable, even when a keyword precedes
a starred argument.

```py
def test_error_mixed_argument_order(args):
    # snapshot: pytest-legacy-callable-form
    pytest.raises(ZeroDivisionError, func, b=0, *args)
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.raises()`
  --> src/mdtest_snippet.py:37:5
   |
37 |     pytest.raises(ZeroDivisionError, func, b=0, *args)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.raises()` as a context-manager
   |
36 |     # snapshot: pytest-legacy-callable-form
   -     pytest.raises(ZeroDivisionError, func, b=0, *args)
37 +     with pytest.raises(ZeroDivisionError):
38 +         func(b=0, *args)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Callable form of pytest.warns

```toml
target-version = "py315"
lint.select = ["RUF061"]
```

The context-manager form of `pytest.warns` is accepted.

```py
import warnings
import pytest


def raise_user_warning(s):
    warnings.warn(s, UserWarning)
    return s


def test_ok():
    with pytest.warns(UserWarning):
        raise_user_warning("")
```

A directly supplied warning-producing callable is moved into the context manager.

```py
def test_error_trivial():
    # snapshot: pytest-legacy-callable-form
    pytest.warns(UserWarning, raise_user_warning, "warning")
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.warns()`
  --> src/mdtest_snippet.py:15:5
   |
15 |     pytest.warns(UserWarning, raise_user_warning, "warning")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.warns()` as a context-manager
   |
14 |     # snapshot: pytest-legacy-callable-form
   -     pytest.warns(UserWarning, raise_user_warning, "warning")
15 +     with pytest.warns(UserWarning):
16 +         raise_user_warning("warning")
17 | def test_error_assign():
   |
note: This is an unsafe fix and may change runtime behavior
```

An assignment keeps the callable’s result inside the new `with` statement.

```py
def test_error_assign():
    # snapshot: pytest-legacy-callable-form
    s = pytest.warns(UserWarning, raise_user_warning, "warning")
    print(s)
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.warns()`
  --> src/mdtest_snippet.py:18:9
   |
18 |     s = pytest.warns(UserWarning, raise_user_warning, "warning")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.warns()` as a context-manager
   |
17 |     # snapshot: pytest-legacy-callable-form
   -     s = pytest.warns(UserWarning, raise_user_warning, "warning")
18 +     with pytest.warns(UserWarning):
19 +         s = raise_user_warning("warning")
20 |     print(s)
   |
note: This is an unsafe fix and may change runtime behavior
```

A supplied lambda is called inside the context manager too.

```py
def test_error_lambda():
    # snapshot: pytest-legacy-callable-form
    pytest.warns(UserWarning, lambda: warnings.warn("", UserWarning))
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.warns()`
  --> src/mdtest_snippet.py:22:5
   |
22 |     pytest.warns(UserWarning, lambda: warnings.warn("", UserWarning))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.warns()` as a context-manager
   |
21 |     # snapshot: pytest-legacy-callable-form
   -     pytest.warns(UserWarning, lambda: warnings.warn("", UserWarning))
22 +     with pytest.warns(UserWarning):
23 +         (lambda: warnings.warn("", UserWarning))()
   |
note: This is an unsafe fix and may change runtime behavior
```

## Callable form of pytest.deprecated_call

```toml
target-version = "py315"
lint.select = ["RUF061"]
```

The context-manager form of `pytest.deprecated_call` is accepted.

```py
import warnings
import pytest


def raise_deprecation_warning(s):
    warnings.warn(s, DeprecationWarning)
    return s


def test_ok():
    with pytest.deprecated_call():
        raise_deprecation_warning("")
```

A directly supplied deprecated callable is moved into the context manager.

```py
def test_error_trivial():
    # snapshot: pytest-legacy-callable-form
    pytest.deprecated_call(raise_deprecation_warning, "deprecated")
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.deprecated_call()`
  --> src/mdtest_snippet.py:15:5
   |
15 |     pytest.deprecated_call(raise_deprecation_warning, "deprecated")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.deprecated_call()` as a context-manager
   |
14 |     # snapshot: pytest-legacy-callable-form
   -     pytest.deprecated_call(raise_deprecation_warning, "deprecated")
15 +     with pytest.deprecated_call():
16 +         raise_deprecation_warning("deprecated")
17 | def test_error_assign():
   |
note: This is an unsafe fix and may change runtime behavior
```

An assigned result remains available after the rewritten call.

```py
def test_error_assign():
    # snapshot: pytest-legacy-callable-form
    s = pytest.deprecated_call(raise_deprecation_warning, "deprecated")
    print(s)
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.deprecated_call()`
  --> src/mdtest_snippet.py:18:9
   |
18 |     s = pytest.deprecated_call(raise_deprecation_warning, "deprecated")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.deprecated_call()` as a context-manager
   |
17 |     # snapshot: pytest-legacy-callable-form
   -     s = pytest.deprecated_call(raise_deprecation_warning, "deprecated")
18 +     with pytest.deprecated_call():
19 +         s = raise_deprecation_warning("deprecated")
20 |     print(s)
   |
note: This is an unsafe fix and may change runtime behavior
```

The same rewrite handles a lambda that emits a deprecation warning.

```py
def test_error_lambda():
    # snapshot: pytest-legacy-callable-form
    pytest.deprecated_call(lambda: warnings.warn("", DeprecationWarning))
```

```snapshot
error[RUF061]: Use context-manager form of `pytest.deprecated_call()`
  --> src/mdtest_snippet.py:22:5
   |
22 |     pytest.deprecated_call(lambda: warnings.warn("", DeprecationWarning))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `pytest.deprecated_call()` as a context-manager
   |
21 |     # snapshot: pytest-legacy-callable-form
   -     pytest.deprecated_call(lambda: warnings.warn("", DeprecationWarning))
22 +     with pytest.deprecated_call():
23 +         (lambda: warnings.warn("", DeprecationWarning))()
   |
note: This is an unsafe fix and may change runtime behavior
```
