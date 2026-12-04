# Annotation defaults

```toml
target-version = "py315"
lint.select = ["ANN001", "ANN002", "ANN003", "ANN201", "ANN202", "ANN204", "ANN205", "ANN206", "ANN401"]
```

## Missing annotations

A function can be reported for its missing return annotation and unannotated parameters at the same time. The suggested return annotation is `None` when the body only contains `pass`.

```py
# snapshot: missing-return-annotation-for-public-function
# error: 9 [unannotated-parameter] "Missing type annotation for function parameter `a`"
# error: 12 [unannotated-parameter] "Missing type annotation for function parameter `b`"
def foo(a, b):
    pass
```

```snapshot
error[ANN201]: Missing return type annotation for public function `foo`
 --> src/mdtest_snippet.py:4:5
  |
4 | def foo(a, b):
  |     ^^^
help: Add return type annotation: `None`
  |
3 | # error: 12 [unannotated-parameter] "Missing type annotation for function parameter `b`"
  - def foo(a, b):
4 + def foo(a, b) -> None:
5 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 5 [missing-return-annotation-for-public-function] "Missing return type annotation for public function `foo`"
# error: 17 [unannotated-parameter] "Missing type annotation for function parameter `b`"
def foo(a: int, b):
    pass
```

```py
def foo(a: int, *args: str, **kwargs: str) -> int:
    pass
```

## `Any` in function signatures

`Any` is reported in parameters, return annotations, and variadic parameters. An annotated variadic parameter does not suppress a diagnostic on the other one.

```py
from typing import Any
```

```py
# snapshot: any-type
def foo(a: Any, *args: str, **kwargs: str) -> int:
    pass
```

```snapshot
error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `a`
 --> src/mdtest_snippet.py:3:12
  |
3 | def foo(a: Any, *args: str, **kwargs: str) -> int:
  |            ^^^
```

```py
# snapshot: any-type
def foo(a: int, *args: str, **kwargs: str) -> Any:
    pass
```

```snapshot
error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `foo`
 --> src/mdtest_snippet.py:6:47
  |
6 | def foo(a: int, *args: str, **kwargs: str) -> Any:
  |                                               ^^^
```

```py
# snapshot: any-type
# snapshot: any-type
def foo(a: int, *args: Any, **kwargs: Any) -> int:
    pass
```

```snapshot
error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `*args`
  --> src/mdtest_snippet.py:10:24
   |
10 | def foo(a: int, *args: Any, **kwargs: Any) -> int:
   |                        ^^^


error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `**kwargs`
  --> src/mdtest_snippet.py:10:39
   |
10 | def foo(a: int, *args: Any, **kwargs: Any) -> int:
   |                                       ^^^
```

```py
# error: 24 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `*args`"
def foo(a: int, *args: Any, **kwargs: str) -> int:
    pass
```

```py
# error: 39 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `**kwargs`"
def foo(a: int, *args: str, **kwargs: Any) -> int:
    pass
```

## Methods and overrides

Methods may omit the annotation on `self` or `cls`. Ordinary methods report `Any` just like functions; methods decorated with `override` accept it. Positional-only `self` is also accepted.

```py
from typing import Any, Type
from typing_extensions import override
```

```py
class Foo:
    def foo(self: "Foo", a: int, b: int) -> int:
        pass

    def foo(self, a: int, b: int) -> int:
        pass

    # error: 29 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `a`"
    def foo(self: "Foo", a: Any, *params: str, **options: str) -> int:
        pass

    # error: 67 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `foo`"
    def foo(self: "Foo", a: int, *params: str, **options: str) -> Any:
        pass

    # error: 43 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `*params`"
    # error: 59 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `**options`"
    def foo(self: "Foo", a: int, *params: Any, **options: Any) -> int:
        pass

    # error: 43 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `*params`"
    def foo(self: "Foo", a: int, *params: Any, **options: str) -> int:
        pass

    # error: 59 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `**options`"
    def foo(self: "Foo", a: int, *params: str, **options: Any) -> int:
        pass

    @override
    def foo(self: "Foo", a: Any, *params: str, **options: str) -> int:
        pass

    @override
    def foo(self: "Foo", a: int, *params: str, **options: str) -> Any:
        pass

    @override
    def foo(self: "Foo", a: int, *params: Any, **options: Any) -> int:
        pass

    @override
    def foo(self: "Foo", a: int, *params: Any, **options: str) -> int:
        pass

    @override
    def foo(self: "Foo", a: int, *params: str, **options: Any) -> int:
        pass

    @classmethod
    def foo(cls: Type["Foo"], a: int, b: int) -> int:
        pass

    @classmethod
    def foo(cls, a: int, b: int) -> int:
        pass

    def foo(self, /, a: int, b: int) -> int:
        pass
```

## Nested annotation expressions

Annotations without `Any` are accepted. If `Any` occurs inside a union, `Optional`, `Annotated`, or a quoted annotation, the diagnostic highlights the complete annotation expression.

```py
from typing import Annotated, Any, Optional, Union
```

```py
def f(*args: *tuple[int]) -> None: ...
def f(a: object) -> None: ...
def f(a: str | bytes) -> None: ...
def f(a: Union[str, bytes]) -> None: ...
def f(a: Optional[str]) -> None: ...
def f(a: Annotated[str, ...]) -> None: ...
def f(a: "Union[str, bytes]") -> None: ...
def f(a: int + int) -> None: ...
```

```py
# snapshot: any-type
def f(a: Any | int) -> None: ...
# error: 10 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `a`"
def f(a: int | Any) -> None: ...
# snapshot: any-type
def f(a: Union[str, bytes, Any]) -> None: ...
# error: 10 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `a`"
def f(a: Optional[Any]) -> None: ...
# error: 10 [any-type] "Dynamically typed expressions (typing.Any) are disallowed in `a`"
def f(a: Annotated[Any, ...]) -> None: ...
# snapshot: any-type
def f(a: "Union[str, bytes, Any]") -> None: ...
```

```snapshot
error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `a`
  --> src/mdtest_snippet.py:11:10
   |
11 | def f(a: Any | int) -> None: ...
   |          ^^^^^^^^^


error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `a`
  --> src/mdtest_snippet.py:15:10
   |
15 | def f(a: Union[str, bytes, Any]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^


error[ANN401]: Dynamically typed expressions (typing.Any) are disallowed in `a`
  --> src/mdtest_snippet.py:21:10
   |
21 | def f(a: "Union[str, bytes, Any]") -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^
```

## Initializer return annotations

An initializer without a return annotation receives an unsafe `-> None` fix, including decorated initializers and bodies that contain a debug f-string.

```py
class Foo:
    @decorator()
    # snapshot: missing-return-annotation-for-special-method
    def __init__(self: "Foo", foo: int):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__init__`
 --> src/mdtest_snippet.py:4:9
  |
4 |     def __init__(self: "Foo", foo: int):
  |         ^^^^^^^^
help: Add return type annotation: `None`
  |
3 |     # snapshot: missing-return-annotation-for-special-method
  -     def __init__(self: "Foo", foo: int):
4 +     def __init__(self: "Foo", foo: int) -> None:
5 |         ...
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7711
class Class:
    # snapshot: missing-return-annotation-for-special-method
    def __init__(self):
        print(f"{self.attr=}")
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__init__`
 --> src/mdtest_snippet.py:9:9
  |
9 |     def __init__(self):
  |         ^^^^^^^^
help: Add return type annotation: `None`
   |
8  |     # snapshot: missing-return-annotation-for-special-method
   -     def __init__(self):
9  +     def __init__(self) -> None:
10 |         print(f"{self.attr=}")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Quoted annotations with escapes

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
