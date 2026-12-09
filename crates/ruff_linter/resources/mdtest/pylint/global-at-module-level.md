# `global-at-module-level` (`PLW0604`)

```toml
target-version = "py315"
lint.select = ["PLW0604"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Module and function scope

A `global` declaration is redundant at module scope.

```py
# snapshot: global-at-module-level
global price  # W0604

price = 25
```

```snapshot
error[PLW0604]: `global` at module level is redundant
 --> src/mdtest_snippet.py:2:1
  |
2 | global price  # W0604
  | ^^^^^^^^^^^^
```

The same applies inside a conditional at module scope.

```py
if True:
    # error: 5 [global-at-module-level] "`global` at module level is redundant"
    global X  # W0604
```

Inside a function, `global` can select the module binding and is accepted.

```py
def no_error():
    global price
    price = 30
```
