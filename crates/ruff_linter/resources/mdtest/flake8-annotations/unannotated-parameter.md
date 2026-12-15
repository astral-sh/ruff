# `unannotated-parameter` (`ANN001`)

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003", "ANN201", "ANN202", "ANN204", "ANN205", "ANN206", "ANN401"]
```

## Missing parameter annotation

A parameter without a type annotation is reported even when the function’s other parameter and
return value are annotated.

```py
# Error
# snapshot: unannotated-parameter
def foo(a: int, b) -> int:
    pass

```

```snapshot
error[ANN001]: Missing type annotation for function parameter `b`
 --> src/mdtest_snippet.py:3:17
  |
3 | def foo(a: int, b) -> int:
  |                 ^
```

## A parameter on a `None`-returning function

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003", "ANN201", "ANN202", "ANN204", "ANN205", "ANN206", "ANN401"]
lint.flake8-annotations.suppress-none-returning = true
```

Suppressing the return annotation does not suppress a missing parameter annotation.

```py
# Error (on the argument, but not the return type)
# snapshot: unannotated-parameter
def foo(a):
    a = 2 + 2

```

```snapshot
error[ANN001]: Missing type annotation for function parameter `a`
 --> src/mdtest_snippet.py:3:9
  |
3 | def foo(a):
  |         ^
```

## Suppressing dummy arguments

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003"]
lint.flake8-annotations.suppress-dummy-args = true
```

With `suppress-dummy-args`, unannotated `_` parameters are accepted, including variadic parameters
and parameters on nested functions.

```py
"""Test case expected to be run with `suppress_dummy_args = True`."""

# OK
def foo(_) -> None:
    ...


# OK
def foo(*_) -> None:
    ...


# OK
def foo(**_) -> None:
    ...


# OK
def foo(a: int, _) -> None:
    ...


# OK
def foo() -> None:
    def bar(_) -> None:
        ...

```
