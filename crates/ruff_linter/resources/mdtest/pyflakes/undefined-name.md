# `undefined-name` (`F821`)

## Module cache path in Python 3.14

```toml
target-version = "py314"
lint.select = ["F821"]
```

The import system defines `__cached__` in module scope before Python 3.15.

```py
print(__cached__)
```

## Module cache path in Python 3.15

```toml
target-version = "py315"
lint.select = ["F821"]
```

The import system no longer defines `__cached__` in Python 3.15, so `F821` reports uses without a
definition.

```py
print(__cached__)  # error: [undefined-name] "Undefined name `__cached__`"
```

## Notebook-only names in a Python module

```toml
target-version = "py315"
lint.select = ["F821"]
```

A normal Python module does not implicitly define IPython’s `display` helper.

```py
x = 1
# snapshot: undefined-name
display(x)
```

```snapshot
error[F821]: Undefined name `display`
 --> src/mdtest_snippet.py:3:1
  |
3 | display(x)
  | ^^^^^^^
```

## PythonFinalizationError before Python 3.13

```toml
target-version = "py312"
lint.select = ["F821"]
```

`PythonFinalizationError` is not a built-in name in Python 3.12.

```py
# snapshot: undefined-name
PythonFinalizationError
```

```snapshot
error[F821]: Undefined name `PythonFinalizationError`. Consider specifying `requires-python = ">= 3.13"` or `tool.ruff.target-version = "py313"` in your `pyproject.toml` file.
 --> src/mdtest_snippet.py:2:1
  |
2 | PythonFinalizationError
  | ^^^^^^^^^^^^^^^^^^^^^^^
```

## `no_type_check` decorators

`typing.no_type_check` does not suppress undefined-name diagnostics in quoted annotations on either a class or a function.

```toml
target-version = "py315"
lint.select = ["F821"]
```

```py
import typing


@typing.no_type_check
class C:
    # snapshot: undefined-name
    # snapshot: undefined-name
    def f(self, arg: "B") -> "S":
        # snapshot: undefined-name
        x: "B" = 1


@typing.no_type_check
# snapshot: undefined-name
# snapshot: undefined-name
def f(arg: "A") -> "R":
    # snapshot: undefined-name
    x: "A" = 1
```

```snapshot
error[F821]: Undefined name `B`
 --> src/mdtest_snippet.py:8:23
  |
8 |     def f(self, arg: "B") -> "S":
  |                       ^


error[F821]: Undefined name `S`
 --> src/mdtest_snippet.py:8:31
  |
8 |     def f(self, arg: "B") -> "S":
  |                               ^


error[F821]: Undefined name `B`
  --> src/mdtest_snippet.py:10:13
   |
10 |         x: "B" = 1
   |             ^


error[F821]: Undefined name `A`
  --> src/mdtest_snippet.py:16:13
   |
16 | def f(arg: "A") -> "R":
   |             ^


error[F821]: Undefined name `R`
  --> src/mdtest_snippet.py:16:21
   |
16 | def f(arg: "A") -> "R":
   |                     ^


error[F821]: Undefined name `A`
  --> src/mdtest_snippet.py:18:9
   |
18 |     x: "A" = 1
   |         ^
```
