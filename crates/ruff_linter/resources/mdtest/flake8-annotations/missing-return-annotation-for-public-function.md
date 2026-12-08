# `missing-return-annotation-for-public-function` (`ANN201`)

```toml
target-version = "py315"
lint.select = ["ANN201", "ANN202", "ANN204", "ANN205", "ANN206"]
```

## Inferred `None` returns

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003", "ANN201", "ANN202", "ANN204", "ANN205", "ANN206", "ANN401"]
```

A public function without a return annotation is reported. If its body only contains `pass`, the
unsafe fix adds `-> None`, with or without annotated parameters.

```py
# Error
# snapshot: missing-return-annotation-for-public-function
def foo(a: int, b: int):
    pass

```

```snapshot
error[ANN201]: Missing return type annotation for public function `foo`
 --> src/mdtest_snippet.py:3:5
  |
3 | def foo(a: int, b: int):
  |     ^^^
help: Add return type annotation: `None`
  |
2 | # snapshot: missing-return-annotation-for-public-function
  - def foo(a: int, b: int):
3 + def foo(a: int, b: int) -> None:
4 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# Error
# snapshot: missing-return-annotation-for-public-function
def foo():
    pass

```

```snapshot
error[ANN201]: Missing return type annotation for public function `foo`
 --> src/mdtest_snippet.py:8:5
  |
8 | def foo():
  |     ^^^
help: Add return type annotation: `None`
  |
7 | # snapshot: missing-return-annotation-for-public-function
  - def foo():
8 + def foo() -> None:
9 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

A function with an explicit return annotation is accepted.

```py
# OK
def foo(a: int, b: int) -> int:
    pass


# OK
def foo() -> int:
    pass

```

## Overload implementations

An unannotated implementation is accepted after overload declarations for the same function.

```py
from typing import overload


@overload
def foo(i: int) -> "int":
    ...


@overload
def foo(i: "str") -> "str":
    ...


def foo(i):
    return i

```

A method with the same name as a module-level overload is not that overload’s implementation.

```py
@overload
def bar(i: int) -> "int":
    ...


@overload
def bar(i: "str") -> "str":
    ...


class X:
    # snapshot: missing-return-annotation-for-public-function
    def bar(i):
        return i

```

```snapshot
error[ANN201]: Missing return type annotation for public function `bar`
  --> src/mdtest_snippet.py:29:9
   |
29 |     def bar(i):
   |         ^^^
help: Add return type annotation
```

TODO(charlie): An intervening statement should cause the untyped implementation to be reported, as
it is in mypy.

```py
@overload
def baz(i: int) -> "int":
    ...


@overload
def baz(i: "str") -> "str":
    ...


x = 1


def baz(i):
    return i

```

## Nested overload declarations

An overload imported and declared inside a class also permits its unannotated implementation.

```py
class C:
    from typing import overload

    @overload
    def f(self, x: int, y: int) -> None:
        ...

    def f(self, x, y):
        pass

```

## A return value with `suppress-none-returning`

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003", "ANN201", "ANN202", "ANN204", "ANN205", "ANN206", "ANN401"]
lint.flake8-annotations.suppress-none-returning = true
```

The setting suppresses missing annotations for functions that return `None`, whether the return is
implicit, bare, explicit, or reached through branches. A value returned by a nested function does not
change the outer function’s return type.

```py
"""Test case expected to be run with `suppress_none_returning = True`."""

# OK
def foo():
    a = 2 + 2


# OK
def foo():
    return


# OK
def foo():
    return None

```

```py
# OK
def foo():
    a = 2 + 2
    if a == 4:
        return
    else:
        return


# OK
def foo():
    a = 2 + 2
    if a == 4:
        return None
    else:
        return

```

```py
# OK
def foo():
    def bar() -> bool:
        return True

    bar()

```

A function returning a value is reported. The unsafe fix adds the inferred return annotation.

```py
# Error
# snapshot: missing-return-annotation-for-public-function
def foo():
    return True

```

```snapshot
error[ANN201]: Missing return type annotation for public function `foo`
  --> src/mdtest_snippet.py:43:5
   |
43 | def foo():
   |     ^^^
help: Add return type annotation: `bool`
   |
42 | # snapshot: missing-return-annotation-for-public-function
   - def foo():
43 + def foo() -> bool:
44 |     return True
   |
note: This is an unsafe fix and may change runtime behavior
```

A branch returning a value and another returning `None` produce a union annotation.

```py
# Error
# snapshot: missing-return-annotation-for-public-function
def foo():
    a = 2 + 2
    if a == 4:
        return True
    else:
        return

```

```snapshot
error[ANN201]: Missing return type annotation for public function `foo`
  --> src/mdtest_snippet.py:48:5
   |
48 | def foo():
   |     ^^^
help: Add return type annotation: `bool | None`
   |
47 | # snapshot: missing-return-annotation-for-public-function
   - def foo():
48 + def foo() -> bool | None:
49 |     a = 2 + 2
   |
note: This is an unsafe fix and may change runtime behavior
```
