# Ignoring fully untyped signatures

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003", "ANN201", "ANN202", "ANN204", "ANN205", "ANN206", "ANN401"]
lint.flake8-annotations.ignore-fully-untyped = true
```

## Functions

Fully untyped and fully annotated functions are accepted. Once a signature has an annotation, Ruff reports any missing parameter and return annotations.

```py
def ok_fully_untyped_1(a, b):
    pass


def ok_fully_untyped_2():
    pass


def ok_fully_typed_1(a: int, b: int) -> int:
    pass


def ok_fully_typed_2() -> int:
    pass


def ok_fully_typed_3(a: int, *args: str, **kwargs: str) -> int:
    pass


# snapshot: missing-return-annotation-for-public-function
# snapshot: unannotated-parameter
def error_partially_typed_1(a: int, b):
    pass


# error: 37 [unannotated-parameter] "Missing type annotation for function parameter `b`"
def error_partially_typed_2(a: int, b) -> int:
    pass


# error: 5 [missing-return-annotation-for-public-function] "Missing return type annotation for public function `error_partially_typed_3`"
def error_partially_typed_3(a: int, b: int):
    pass
```

```snapshot
error[ANN201]: Missing return type annotation for public function `error_partially_typed_1`
  --> src/mdtest_snippet.py:23:5
   |
23 | def error_partially_typed_1(a: int, b):
   |     ^^^^^^^^^^^^^^^^^^^^^^^
help: Add return type annotation: `None`
   |
22 | # snapshot: unannotated-parameter
   - def error_partially_typed_1(a: int, b):
23 + def error_partially_typed_1(a: int, b) -> None:
24 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[ANN001]: Missing type annotation for function parameter `b`
  --> src/mdtest_snippet.py:23:37
   |
23 | def error_partially_typed_1(a: int, b):
   |                                     ^
```

## Methods

An unannotated `self` does not make a method partially typed, but an explicit annotation on `self` does.

```py
class X:
    def ok_untyped_method_with_arg(self, a):
        pass

    def ok_untyped_method(self):
        pass

    # snapshot: missing-return-annotation-for-public-function
    def error_typed_self(self: X):
        pass
```

```snapshot
error[ANN201]: Missing return type annotation for public function `error_typed_self`
 --> src/mdtest_snippet.py:9:9
  |
9 |     def error_typed_self(self: X):
  |         ^^^^^^^^^^^^^^^^
help: Add return type annotation: `None`
   |
8  |     # snapshot: missing-return-annotation-for-public-function
   -     def error_typed_self(self: X):
9  +     def error_typed_self(self: X) -> None:
10 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```
