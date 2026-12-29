# `too-many-return-statements` (`PLR0911`)

```toml
target-version = "py315"
lint.select = ["PLR0911"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Default return limit

The default limit is six return statements. This function contains eleven.

```py
"""
https://github.com/PyCQA/pylint/blob/69eca9b3f9856c3033957b769358803ee48e8e47/tests/functional/t/too/too_many_return_statements.py
"""


# snapshot: too-many-return-statements
def stupid_function(arg):  # [too-many-return-statements]
    if arg == 1:
        return 1
    if arg == 2:
        return 2
    if arg == 3:
        return 3
    if arg == 4:
        return 4
    if arg == 5:
        return 5
    if arg == 6:
        return 6
    if arg == 7:
        return 7
    if arg == 8:
        return 8
    if arg == 9:
        return 9
    if arg == 10:
        return 10
    return None
```

```snapshot
error[PLR0911]: Too many return statements (11 > 6)
 --> src/mdtest_snippet.py:7:5
  |
7 | def stupid_function(arg):  # [too-many-return-statements]
  |     ^^^^^^^^^^^^^^^
```

Yield expressions do not count as return statements.

```py
def many_yield(text):
    """Not a problem"""
    if text:
        yield f"    line 1: {text}\n"
        yield "    line 2\n"
        yield "    line 3\n"
        yield "    line 4\n"
        yield "    line 5\n"
    else:
        yield "    line 6\n"
        yield "    line 7\n"
        yield "    line 8\n"
        yield "    line 9\n"
        yield "    line 10\n"
```

## Configured return limit

```toml
target-version = "py315"
lint.select = ["PLR0911"]
lint.pylint.max-returns = 1
```

A limit of one reports a function containing two return statements.

```py
# snapshot: too-many-return-statements
def f(x):  # Too many return statements (2/1)
    if x == 1:
        return
    if x == 2:
        return
```

```snapshot
error[PLR0911]: Too many return statements (2 > 1)
 --> src/mdtest_snippet.py:2:5
  |
2 | def f(x):  # Too many return statements (2/1)
  |     ^
```
