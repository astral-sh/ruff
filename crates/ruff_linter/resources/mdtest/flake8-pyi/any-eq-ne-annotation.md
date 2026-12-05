# `any-eq-ne-annotation` (`PYI032`)

```toml
target-version = "py315"
lint.select = ["PYI032"]
```

## Equality methods

The second parameter of `__eq__` and `__ne__` uses `object` rather than `Any`. The fix preserves the
return annotation.

```pyi
from typing import Any
import typing

class Bad:
    # snapshot: any-eq-ne-annotation
    def __eq__(self, other: Any) -> bool: ...  # PYI032
    # snapshot: any-eq-ne-annotation
    def __ne__(self, other: typing.Any) -> typing.Any: ...  # PYI032
```

```snapshot
error[PYI032]: Prefer `object` to `Any` for the second parameter to `__eq__`
 --> src/mdtest_snippet.pyi:6:29
  |
6 |     def __eq__(self, other: Any) -> bool: ...  # PYI032
  |                             ^^^
help: Replace with `object`
  |
5 |     # snapshot: any-eq-ne-annotation
  -     def __eq__(self, other: Any) -> bool: ...  # PYI032
6 +     def __eq__(self, other: object) -> bool: ...  # PYI032
7 |     # snapshot: any-eq-ne-annotation
  |


error[PYI032]: Prefer `object` to `Any` for the second parameter to `__ne__`
 --> src/mdtest_snippet.pyi:8:29
  |
8 |     def __ne__(self, other: typing.Any) -> typing.Any: ...  # PYI032
  |                             ^^^^^^^^^^
help: Replace with `object`
  |
7 |     # snapshot: any-eq-ne-annotation
  -     def __ne__(self, other: typing.Any) -> typing.Any: ...  # PYI032
8 +     def __ne__(self, other: object) -> typing.Any: ...  # PYI032
9 | class Good:
  |
```

Object annotations, unusual signatures, and methods without that parameter are accepted.

```pyi
class Good:
    def __eq__(self, other: object) -> bool: ...
    def __ne__(self, obj: object) -> int: ...

class WeirdButFine:
    def __eq__(self, other: Any, strange_extra_arg: list[str]) -> Any: ...
    def __ne__(self, *, kw_only_other: Any) -> bool: ...

class Unannotated:
    def __eq__(self) -> Any: ...
    def __ne__(self) -> bool: ...
```

Quoted annotations are replaced by the unquoted `object` name too.

```pyi
class BadStringized:
    # snapshot: any-eq-ne-annotation
    def __eq__(self, other: "Any") -> bool: ...  # PYI032
    # snapshot: any-eq-ne-annotation
    def __ne__(self, other: "Any") -> bool: ...  # PYI032
```

```snapshot
error[PYI032]: Prefer `object` to `Any` for the second parameter to `__eq__`
  --> src/mdtest_snippet.pyi:22:29
   |
22 |     def __eq__(self, other: "Any") -> bool: ...  # PYI032
   |                             ^^^^^
help: Replace with `object`
   |
21 |     # snapshot: any-eq-ne-annotation
   -     def __eq__(self, other: "Any") -> bool: ...  # PYI032
22 +     def __eq__(self, other: object) -> bool: ...  # PYI032
23 |     # snapshot: any-eq-ne-annotation
   |


error[PYI032]: Prefer `object` to `Any` for the second parameter to `__ne__`
  --> src/mdtest_snippet.pyi:24:29
   |
24 |     def __ne__(self, other: "Any") -> bool: ...  # PYI032
   |                             ^^^^^
help: Replace with `object`
   |
23 |     # snapshot: any-eq-ne-annotation
   -     def __ne__(self, other: "Any") -> bool: ...  # PYI032
24 +     def __ne__(self, other: object) -> bool: ...  # PYI032
   |
```

## Equality parameters in Python source

The second parameter of `__eq__` or `__ne__` should use `object` rather than `Any`, including
qualified and quoted annotations. Ruff accepts other signatures and existing `object` annotations.

```py
from typing import Any
import typing


class Bad:
    # snapshot: any-eq-ne-annotation
    def __eq__(self, other: Any) -> bool: ...  # PYI032
    # snapshot: any-eq-ne-annotation
    def __ne__(self, other: typing.Any) -> typing.Any: ...  # PYI032


class Good:
    def __eq__(self, other: object) -> bool: ...

    def __ne__(self, obj: object) -> int: ...


class WeirdButFine:
    def __eq__(self, other: Any, strange_extra_arg: list[str]) -> Any: ...
    def __ne__(self, *, kw_only_other: Any) -> bool: ...


class Unannotated:
    def __eq__(self) -> Any: ...
    def __ne__(self) -> bool: ...


class BadStringized:
    # snapshot: any-eq-ne-annotation
    def __eq__(self, other: "Any") -> bool: ...  # PYI032
    # snapshot: any-eq-ne-annotation
    def __ne__(self, other: "Any") -> bool: ...  # PYI032
```

```snapshot
error[PYI032]: Prefer `object` to `Any` for the second parameter to `__eq__`
 --> src/mdtest_snippet.py:7:29
  |
7 |     def __eq__(self, other: Any) -> bool: ...  # PYI032
  |                             ^^^
help: Replace with `object`
  |
6 |     # snapshot: any-eq-ne-annotation
  -     def __eq__(self, other: Any) -> bool: ...  # PYI032
7 +     def __eq__(self, other: object) -> bool: ...  # PYI032
8 |     # snapshot: any-eq-ne-annotation
  |


error[PYI032]: Prefer `object` to `Any` for the second parameter to `__ne__`
 --> src/mdtest_snippet.py:9:29
  |
9 |     def __ne__(self, other: typing.Any) -> typing.Any: ...  # PYI032
  |                             ^^^^^^^^^^
help: Replace with `object`
   |
8  |     # snapshot: any-eq-ne-annotation
   -     def __ne__(self, other: typing.Any) -> typing.Any: ...  # PYI032
9  +     def __ne__(self, other: object) -> typing.Any: ...  # PYI032
10 |
   |


error[PYI032]: Prefer `object` to `Any` for the second parameter to `__eq__`
  --> src/mdtest_snippet.py:30:29
   |
30 |     def __eq__(self, other: "Any") -> bool: ...  # PYI032
   |                             ^^^^^
help: Replace with `object`
   |
29 |     # snapshot: any-eq-ne-annotation
   -     def __eq__(self, other: "Any") -> bool: ...  # PYI032
30 +     def __eq__(self, other: object) -> bool: ...  # PYI032
31 |     # snapshot: any-eq-ne-annotation
   |


error[PYI032]: Prefer `object` to `Any` for the second parameter to `__ne__`
  --> src/mdtest_snippet.py:32:29
   |
32 |     def __ne__(self, other: "Any") -> bool: ...  # PYI032
   |                             ^^^^^
help: Replace with `object`
   |
31 |     # snapshot: any-eq-ne-annotation
   -     def __ne__(self, other: "Any") -> bool: ...  # PYI032
32 +     def __ne__(self, other: object) -> bool: ...  # PYI032
   |
```
