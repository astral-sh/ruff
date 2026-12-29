# `exec` (`S102`)

```toml
target-version = "py315"
lint.select = ["S102"]
```

## Built-in calls

Calling the built-in `exec` function is reported both inside a function and at module scope.

```py
def fn():
    # snapshot: exec
    exec("x = 2")
```

```snapshot
error[S102]: Use of `exec` detected
 --> src/mdtest_snippet.py:3:5
  |
3 |     exec("x = 2")
  |     ^^^^
```

```py
# error: 1 [exec] "Use of `exec` detected"
exec("y = 3")
```

## Imported builtin

An explicit import from `builtins` still resolves to the builtin, while an import from another module is unrelated ([#15442](https://github.com/astral-sh/ruff/issues/15442)).

```py
def _():
    from builtins import exec

    # error: 5 [exec] "Use of `exec` detected"
    exec("")


def _():
    from builtin import exec

    exec("")  # ok
```
