# `too-many-statements` (`PLR0915`)

```toml
target-version = "py315"
lint.select = ["PLR0915"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Default statement limit

The default limit is fifty statements. A function containing only `return` is accepted, while the
async function contains fifty-one calls and is reported.

```py
def f():  # OK
    return


# snapshot: too-many-statements
async def f():  # Too many statements (51/50)
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
```

```snapshot
error[PLR0915]: Too many statements (51 > 50)
 --> src/mdtest_snippet.py:6:11
  |
6 | async def f():  # Too many statements (51/50)
  |           ^
```

## Configured statement limit

```toml
target-version = "py315"
lint.select = ["PLR0915"]
lint.pylint.max-statements = 1
```

With the statement limit set to one, a function containing only `pass` is accepted.

```py
def f(x):
    pass
```

An outer function containing a nested function definition exceeds that limit.

```py
# snapshot: too-many-statements
def f(x):
    def g(x):
        pass
```

```snapshot
error[PLR0915]: Too many statements (2 > 1)
 --> src/mdtest_snippet.py:4:5
  |
4 | def f(x):
  |     ^
```
