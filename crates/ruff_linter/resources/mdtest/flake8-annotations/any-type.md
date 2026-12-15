# `any-type` (`ANN401`)

```toml
target-version = "py315"
lint.select = ["ANN401"]
lint.flake8-annotations.allow-star-arg-any = true
```

## Allowing `Any` in variadic parameters

With `allow-star-arg-any`, `Any` is allowed for `*args` and `**kwargs`. It is still reported on
ordinary parameter annotations and return annotations, for both functions and methods.

```py
from typing import Any


def foo(a: int, *args: str, **kwargs: str) -> int:
    pass

```

```py
def foo(a: Any, *args: str, **kwargs: str) -> int:  # snapshot: any-type
    pass

```

```snapshot
error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `a`
 --> src/mdtest_snippet.py:7:12
  |
7 | def foo(a: Any, *args: str, **kwargs: str) -> int:  # snapshot: any-type
  |            ^^^
```

```py
def foo(a: int, *args: str, **kwargs: str) -> Any:  # snapshot: any-type
    pass

```

```snapshot
error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `foo`
  --> src/mdtest_snippet.py:10:47
   |
10 | def foo(a: int, *args: str, **kwargs: str) -> Any:  # snapshot: any-type
   |                                               ^^^
```

```py
def foo(a: int, *args: Any, **kwargs: Any) -> int:
    pass


def foo(a: int, *args: Any, **kwargs: str) -> int:
    pass


def foo(a: int, *args: str, **kwargs: Any) -> int:
    pass

```

```py
class Bar:
    def foo_method(self, a: int, *params: str, **options: str) -> int:
        pass

    # snapshot: any-type
    def foo_method(self, a: Any, *params: str, **options: str) -> int:
        pass

    # snapshot: any-type
    def foo_method(self, a: int, *params: str, **options: str) -> Any:
        pass

    def foo_method(self, a: int, *params: Any, **options: Any) -> int:
        pass

    def foo_method(self, a: int, *params: Any, **options: str) -> int:
        pass

    def foo_method(self, a: int, *params: str, **options: Any) -> int:
        pass

```

```snapshot
error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `a`
  --> src/mdtest_snippet.py:29:29
   |
29 |     def foo_method(self, a: Any, *params: str, **options: str) -> int:
   |                             ^^^


error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `foo_method`
  --> src/mdtest_snippet.py:33:67
   |
33 |     def foo_method(self, a: int, *params: str, **options: str) -> Any:
   |                                                                   ^^^
```

## Quoted annotations with escapes

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003", "ANN201", "ANN202", "ANN204", "ANN205", "ANN206", "ANN401"]
```

Ruff handles a quoted annotation containing an escaped nested string without a stack overflow. It still reports the missing return annotation and the dynamically typed parameter ([#14695](https://github.com/astral-sh/ruff/issues/14695)).

<!-- fmt:off -->

```py
# snapshot: missing-return-annotation-for-public-function
# snapshot: any-type
def quoted_escape(x: "'in\x74'"): pass
```

```snapshot
error[ANN201]: Missing return type annotation for public function `quoted_escape`
 --> src/mdtest_snippet.py:3:5
  |
3 | def quoted_escape(x: "'in\x74'"): pass
  |     ^^^^^^^^^^^^^
help: Add return type annotation: `None`
  |
2 | # snapshot: any-type
  - def quoted_escape(x: "'in\x74'"): pass
3 + def quoted_escape(x: "'in\x74'") -> None: pass
  |
note: This is an unsafe fix and may change runtime behavior


error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `x`
 --> src/mdtest_snippet.py:3:22
  |
3 | def quoted_escape(x: "'in\x74'"): pass
  |                      ^^^^^^^^^^
```

<!-- fmt:on -->
