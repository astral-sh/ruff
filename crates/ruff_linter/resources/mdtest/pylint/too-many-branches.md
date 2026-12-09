# `too-many-branches` (`PLR0912`)

```toml
target-version = "py315"
lint.select = ["PLR0912"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Default branch limit

The default limit is 12 branches. This function exceeds it with 13 branches across conditionals,
exception handlers and a loop.

```py
"""
Test for too many branches.
Taken from the pylint source 2023-02-03
"""

from contextlib import suppress


# pylint: disable=using-constant-test
# snapshot: too-many-branches
def wrong():  # [too-many-branches]
    """Has too many branches."""
    if 1:
        pass
    elif 1:
        pass
    elif 1:
        pass
    elif 1:
        pass
    elif 1:
        pass
    elif 1:
        pass
    try:
        pass
    except Exception:
        pass
    finally:
        pass
    if 2:
        pass
    while True:
        pass
    if 1:
        pass
    elif 2:
        pass
    elif 3:
        pass
```

```snapshot
error[PLR0912]: Too many branches (13 > 12)
  --> src/mdtest_snippet.py:11:5
   |
11 | def wrong():  # [too-many-branches]
   |     ^^^^^
```

Branches inside a nested function are counted separately, so they do not make the outer function
exceed the limit.

```py
def good():
    """Too many branches only if we take
    into consideration the nested functions.
    """

    def nested_1():
        """empty"""
        if 1:
            pass
        elif 2:
            pass
        elif 3:
            pass
        elif 4:
            pass

    nested_1()
    try:
        pass
    finally:
        pass
    try:
        pass
    except Exception:
        pass
    finally:
        pass
    if 1:
        pass
    elif 2:
        pass
    elif 3:
        pass
    elif 4:
        pass
    elif 5:
        pass
    elif 6:
        pass
    elif 7:
        pass
```

Branches inside a `with` statement still count toward the enclosing function.

```py
# snapshot: too-many-branches
def with_statement_wrong():
    """statements inside the with statement should get counted"""
    with suppress(Exception):
        if 1:
            pass
        elif 1:
            pass
        elif 1:
            pass
        elif 1:
            pass
        elif 1:
            pass
        elif 1:
            pass
        try:
            pass
        except Exception:
            pass
        finally:
            pass
        if 2:
            pass
        while True:
            pass
        if 1:
            pass
        elif 2:
            pass
        elif 3:
            pass
```

```snapshot
error[PLR0912]: Too many branches (13 > 12)
  --> src/mdtest_snippet.py:83:5
   |
83 | def with_statement_wrong():
   |     ^^^^^^^^^^^^^^^^^^^^
```

## Configured branch limit

```toml
target-version = "py315"
lint.select = ["PLR0912"]
lint.pylint.max-branches = 1
```

With a limit of one, a single `if` branch is accepted.

```py
def f(x):
    if x:
        pass
```

An `if` and `else` exceed the limit.

```py
# snapshot: too-many-branches
def g(x):
    if x:
        pass
    else:
        pass

    def h(x):
        return
```

```snapshot
error[PLR0912]: Too many branches (2 > 1)
 --> src/mdtest_snippet.py:5:5
  |
5 | def g(x):
  |     ^
```

A nested function is checked independently.

```py
def g(x):
    # snapshot: too-many-branches
    def i(x):
        if x:
            pass
        else:
            pass
```

```snapshot
error[PLR0912]: Too many branches (2 > 1)
  --> src/mdtest_snippet.py:15:9
   |
15 |     def i(x):
   |         ^
```
