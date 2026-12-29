# Initializer return annotations with `mypy-init-return`

```toml
target-version = "py315"
lint.select = ["ANN201", "ANN202", "ANN204", "ANN205", "ANN206"]
lint.flake8-annotations.mypy-init-return = true
```

## Initializer methods

An initializer may omit `-> None` when at least one non-`self` parameter is annotated. An untyped initializer still receives an unsafe `-> None` fix.

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __init__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__init__`
 --> src/mdtest_snippet.py:3:9
  |
3 |     def __init__(self):
  |         ^^^^^^^^
help: Add return type annotation: `None`
  |
2 |     # snapshot: missing-return-annotation-for-special-method
  -     def __init__(self):
3 +     def __init__(self) -> None:
4 |         ...
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # error: 9 [missing-return-annotation-for-special-method] "Missing return type annotation for special method `__init__`"
    def __init__(self, foo):
        ...
```

```py
class Foo:
    def __init__(self, foo) -> None:
        ...
```

```py
class Foo:
    def __init__(self) -> None:
        ...
```

```py
class Foo:
    def __init__(self, foo: int):
        ...
```

```py
class Foo:
    def __init__(self, foo: int) -> None:
        ...
```

## Module-level `__init__`

A module-level function named `__init__` is a private function rather than an initializer method.

```py
# snapshot: missing-return-annotation-for-private-function
def __init__(self, foo: int):
    ...
```

```snapshot
error[ANN202]: Missing return type annotation for private function `__init__`
 --> src/mdtest_snippet.py:2:5
  |
2 | def __init__(self, foo: int):
  |     ^^^^^^^^
help: Add return type annotation: `None`
  |
1 | # snapshot: missing-return-annotation-for-private-function
  - def __init__(self, foo: int):
2 + def __init__(self, foo: int) -> None:
3 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```

## Untyped variadic parameters

An unannotated variadic parameter does not count as a typed parameter for `mypy-init-return`.

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __init__(self, *arg):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__init__`
 --> src/mdtest_snippet.py:3:9
  |
3 |     def __init__(self, *arg):
  |         ^^^^^^^^
help: Add return type annotation: `None`
  |
2 |     # snapshot: missing-return-annotation-for-special-method
  -     def __init__(self, *arg):
3 +     def __init__(self, *arg) -> None:
4 |         ...
  |
note: This is an unsafe fix and may change runtime behavior
```
