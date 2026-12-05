# `non-pep604-annotation-optional` (`UP045`)

```toml
target-version = "py315"
lint.select = ["UP045"]
```

## Optional annotations

Ruff replaces supported `typing.Optional[T]` annotations with `T | None`. The invalid arguments and
runtime expression shown below are reported without a fix.

```py
import typing
from typing import Optional


# snapshot: non-pep604-annotation-optional
def f(x: Optional[str]) -> None: ...
```

```snapshot
error[UP045]: Use `X | None` for type annotations
 --> src/mdtest_snippet.py:6:10
  |
6 | def f(x: Optional[str]) -> None: ...
  |          ^^^^^^^^^^^^^
help: Convert to `X | None`
  |
5 | # snapshot: non-pep604-annotation-optional
  - def f(x: Optional[str]) -> None: ...
6 + def f(x: str | None) -> None: ...
7 | # snapshot: non-pep604-annotation-optional
  |
```

Qualified references are converted as well.

```py
# snapshot: non-pep604-annotation-optional
def f(x: typing.Optional[str]) -> None: ...
```

```snapshot
error[UP045]: Use `X | None` for type annotations
 --> src/mdtest_snippet.py:8:10
  |
8 | def f(x: typing.Optional[str]) -> None: ...
  |          ^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
  |
7 | # snapshot: non-pep604-annotation-optional
  - def f(x: typing.Optional[str]) -> None: ...
8 + def f(x: str | None) -> None: ...
9 | def f() -> None:
  |
```

An annotation can be fixed; a runtime expression is reported without a fix.

```py
def f() -> None:
    # snapshot: non-pep604-annotation-optional
    x: Optional[str]
    # snapshot: non-pep604-annotation-optional
    x = Optional[str]
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:11:8
   |
11 |     x: Optional[str]
   |        ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
10 |     # snapshot: non-pep604-annotation-optional
   -     x: Optional[str]
11 +     x: str | None
12 |     # snapshot: non-pep604-annotation-optional
   |


error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:13:9
   |
13 |     x = Optional[str]
   |         ^^^^^^^^^^^^^
help: Convert to `X | None`
```

An `Optional` nested inside another annotation is converted.

```py
# snapshot: non-pep604-annotation-optional
def f(x: list[Optional[int]]) -> None: ...
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:15:15
   |
15 | def f(x: list[Optional[int]]) -> None: ...
   |               ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
14 | # snapshot: non-pep604-annotation-optional
   - def f(x: list[Optional[int]]) -> None: ...
15 + def f(x: list[int | None]) -> None: ...
16 | # snapshot: non-pep604-annotation-optional
   |
```

Invalid slice arguments and argument counts have no fix.

```py
# snapshot: non-pep604-annotation-optional
def f(x: Optional[int:float]) -> None: ...
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:17:10
   |
17 | def f(x: Optional[int:float]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
```

```py
# snapshot: non-pep604-annotation-optional
def f(x: Optional[str, int:float]) -> None: ...
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:19:10
   |
19 | def f(x: Optional[str, int:float]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
```

```py
# snapshot: non-pep604-annotation-optional
def f(x: Optional[int, float]) -> None: ...
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:21:10
   |
21 | def f(x: Optional[int, float]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
```

Multiline subscripts keep the inner union expression
([#7131](https://github.com/astral-sh/ruff/issues/7131)).

<!-- fmt:off -->

```py


class ServiceRefOrValue:
    # snapshot: non-pep604-annotation-optional
    service_specification: Optional[
        list[ServiceSpecificationRef]
        | list[ServiceSpecification]
    ] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:26:28
   |
26 |       service_specification: Optional[
   |  ____________________________^
27 | |         list[ServiceSpecificationRef]
28 | |         | list[ServiceSpecification]
29 | |     ] = None
   | |_____^
help: Convert to `X | None`
   |
25 |     # snapshot: non-pep604-annotation-optional
   -     service_specification: Optional[
   -         list[ServiceSpecificationRef]
   -         | list[ServiceSpecification]
   -     ] = None
26 +     service_specification: list[ServiceSpecificationRef] | list[ServiceSpecification] | None = None
27 | class ServiceRefOrValue:
   |
```

<!-- fmt:on -->

The fix inserts required spacing before a following keyword
([#7201](https://github.com/astral-sh/ruff/issues/7201)).

<!-- fmt:off -->

```py
class ServiceRefOrValue:
    # snapshot: non-pep604-annotation-optional
    service_specification: Optional[str]is not True = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:32:28
   |
32 |     service_specification: Optional[str]is not True = None
   |                            ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
31 |     # snapshot: non-pep604-annotation-optional
   -     service_specification: Optional[str]is not True = None
32 +     service_specification: str | None is not True = None
33 | # snapshot: non-pep604-annotation-optional
   |
```

<!-- fmt:on -->

`Optional[None]` is reported without a fix
([#18508](https://github.com/astral-sh/ruff/issues/18508)).

```py
# snapshot: non-pep604-annotation-optional
foo: Optional[None] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:34:6
   |
34 | foo: Optional[None] = None
   |      ^^^^^^^^^^^^^^
help: Convert to `X | None`
```

References to `NamedTuple` are excluded, including aliases and quoted annotations
([#18619](https://github.com/astral-sh/ruff/issues/18619)).

```py
from typing import NamedTuple, Optional

import typing_extensions
from typing_extensions import (
    NamedTuple as NamedTupleTE,
    Optional as OptionalTE,
)

a1: Optional[NamedTuple] = None
a2: typing.Optional[NamedTuple] = None
a3: OptionalTE[NamedTuple] = None
a4: typing_extensions.Optional[NamedTuple] = None
a5: Optional[typing.NamedTuple] = None
a6: typing.Optional[typing.NamedTuple] = None
a7: OptionalTE[typing.NamedTuple] = None
a8: typing_extensions.Optional[typing.NamedTuple] = None
a9: "Optional[NamedTuple]" = None
a10: Optional[NamedTupleTE] = None
```

Nested `Optional` expressions are each reported and flattened by the fix
([#19746](https://github.com/astral-sh/ruff/issues/19746)).

```py
# snapshot: non-pep604-annotation-optional
# snapshot: non-pep604-annotation-optional
nested_optional: Optional[Optional[str]] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:55:18
   |
55 | nested_optional: Optional[Optional[str]] = None
   |                  ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
54 | # snapshot: non-pep604-annotation-optional
   - nested_optional: Optional[Optional[str]] = None
55 + nested_optional: str | None = None
56 | # snapshot: non-pep604-annotation-optional
   |


error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:55:27
   |
55 | nested_optional: Optional[Optional[str]] = None
   |                           ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
54 | # snapshot: non-pep604-annotation-optional
   - nested_optional: Optional[Optional[str]] = None
55 + nested_optional: Optional[str | None] = None
56 | # snapshot: non-pep604-annotation-optional
   |
```

```py
# snapshot: non-pep604-annotation-optional
# snapshot: non-pep604-annotation-optional
nested_optional_typing: typing.Optional[Optional[int]] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:58:25
   |
58 | nested_optional_typing: typing.Optional[Optional[int]] = None
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
57 | # snapshot: non-pep604-annotation-optional
   - nested_optional_typing: typing.Optional[Optional[int]] = None
58 + nested_optional_typing: int | None = None
59 | # snapshot: non-pep604-annotation-optional
   |


error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:58:41
   |
58 | nested_optional_typing: typing.Optional[Optional[int]] = None
   |                                         ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
57 | # snapshot: non-pep604-annotation-optional
   - nested_optional_typing: typing.Optional[Optional[int]] = None
58 + nested_optional_typing: typing.Optional[int | None] = None
59 | # snapshot: non-pep604-annotation-optional
   |
```

```py
# snapshot: non-pep604-annotation-optional
# snapshot: non-pep604-annotation-optional
# snapshot: non-pep604-annotation-optional
triple_nested_optional: Optional[Optional[Optional[str]]] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:62:25
   |
62 | triple_nested_optional: Optional[Optional[Optional[str]]] = None
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
61 | # snapshot: non-pep604-annotation-optional
   - triple_nested_optional: Optional[Optional[Optional[str]]] = None
62 + triple_nested_optional: str | None = None
63 | # snapshot: non-pep604-annotation-optional
   |


error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:62:34
   |
62 | triple_nested_optional: Optional[Optional[Optional[str]]] = None
   |                                  ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
61 | # snapshot: non-pep604-annotation-optional
   - triple_nested_optional: Optional[Optional[Optional[str]]] = None
62 + triple_nested_optional: Optional[str | None] = None
63 | # snapshot: non-pep604-annotation-optional
   |


error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:62:43
   |
62 | triple_nested_optional: Optional[Optional[Optional[str]]] = None
   |                                           ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
61 | # snapshot: non-pep604-annotation-optional
   - triple_nested_optional: Optional[Optional[Optional[str]]] = None
62 + triple_nested_optional: Optional[Optional[str | None]] = None
63 | # snapshot: non-pep604-annotation-optional
   |
```

Removing an intervening comment makes the fix unsafe.

```py
# snapshot: non-pep604-annotation-optional
foo: Optional[
    int
    # text
] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:64:6
   |
64 |   foo: Optional[
   |  ______^
65 | |     int
66 | |     # text
67 | | ] = None
   | |_^
help: Convert to `X | None`
   |
63 | # snapshot: non-pep604-annotation-optional
   - foo: Optional[
   -     int
   -     # text
   - ] = None
64 + foo: int | None = None
65 | # snapshot: non-pep604-annotation-optional
   |
note: This is an unsafe fix and may change runtime behavior
```

Existing `None` members are not duplicated in the replacement union
([#23429](https://github.com/astral-sh/ruff/issues/23429)).

```py
# snapshot: non-pep604-annotation-optional
bar: None | Optional[None | int] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:69:13
   |
69 | bar: None | Optional[None | int] = None
   |             ^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
68 | # snapshot: non-pep604-annotation-optional
   - bar: None | Optional[None | int] = None
69 + bar: None | int | None = None
70 | # snapshot: non-pep604-annotation-optional
   |
```

```py
# snapshot: non-pep604-annotation-optional
bar: Optional[None | int] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:71:6
   |
71 | bar: Optional[None | int] = None
   |      ^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
70 | # snapshot: non-pep604-annotation-optional
   - bar: Optional[None | int] = None
71 + bar: int | None = None
72 | # snapshot: non-pep604-annotation-optional
   |
```

```py
# snapshot: non-pep604-annotation-optional
bar: Optional[int | None] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:73:6
   |
73 | bar: Optional[int | None] = None
   |      ^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
72 | # snapshot: non-pep604-annotation-optional
   - bar: Optional[int | None] = None
73 + bar: int | None = None
74 | # snapshot: non-pep604-annotation-optional
   |
```

```py
# snapshot: non-pep604-annotation-optional
bar: Optional[None | int | str] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:75:6
   |
75 | bar: Optional[None | int | str] = None
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
   |
74 | # snapshot: non-pep604-annotation-optional
   - bar: Optional[None | int | str] = None
75 + bar: int | str | None = None
76 | # snapshot: non-pep604-annotation-optional
   |
```

An argument containing only `None` members has no fix.

```py
# snapshot: non-pep604-annotation-optional
bar: Optional[None | None] = None
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:77:6
   |
77 | bar: Optional[None | None] = None
   |      ^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | None`
```

## Postponed annotations on Python 3.9

```toml
target-version = "py39"
lint.select = ["UP045"]
```

With postponed annotations enabled, Ruff can rewrite these annotations on Python 3.9. The fixes
are unsafe because they can change runtime behavior.

```py
"""
Regression test for https://github.com/astral-sh/ruff/issues/20096
"""

from __future__ import annotations

from typing import Optional, cast, TypeAlias


# snapshot: non-pep604-annotation-optional
x: Optional[str]  # UP045
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:11:4
   |
11 | x: Optional[str]  # UP045
   |    ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
10 | # snapshot: non-pep604-annotation-optional
   - x: Optional[str]  # UP045
11 + x: str | None  # UP045
12 | # snapshot: non-pep604-annotation-optional
   |
note: This is an unsafe fix and may change runtime behavior
```

Quoted annotations retain their quotes.

```py
# snapshot: non-pep604-annotation-optional
x: "Optional[str]"  # UP045
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:13:5
   |
13 | x: "Optional[str]"  # UP045
   |     ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
12 | # snapshot: non-pep604-annotation-optional
   - x: "Optional[str]"  # UP045
13 + x: "str | None"  # UP045
14 | # snapshot: non-pep604-annotation-optional
   |
note: This is an unsafe fix and may change runtime behavior
```

A quoted `cast` argument can be rewritten; an evaluated `cast` argument is not reported.

```py
# snapshot: non-pep604-annotation-optional
cast("Optional[str]", None)  # UP045
cast(Optional[str], None)  # okay, str | None is a runtime error
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:15:7
   |
15 | cast("Optional[str]", None)  # UP045
   |       ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
14 | # snapshot: non-pep604-annotation-optional
   - cast("Optional[str]", None)  # UP045
15 + cast("str | None", None)  # UP045
16 | cast(Optional[str], None)  # okay, str | None is a runtime error
   |
note: This is an unsafe fix and may change runtime behavior
```

The same distinction applies to type-alias values.

```py
# snapshot: non-pep604-annotation-optional
x: TypeAlias = "Optional[str]"  # UP045
x: TypeAlias = Optional[str]  # okay
```

```snapshot
error[UP045]: Use `X | None` for type annotations
  --> src/mdtest_snippet.py:18:17
   |
18 | x: TypeAlias = "Optional[str]"  # UP045
   |                 ^^^^^^^^^^^^^
help: Convert to `X | None`
   |
17 | # snapshot: non-pep604-annotation-optional
   - x: TypeAlias = "Optional[str]"  # UP045
18 + x: TypeAlias = "str | None"  # UP045
19 | x: TypeAlias = Optional[str]  # okay
   |
note: This is an unsafe fix and may change runtime behavior
```

Implicitly concatenated annotation strings remain unreported.

<!-- fmt:off -->

```py

# complex (implicitly concatenated) annotations
#
# TODO(brent) these aren't currently flagged by the rule but probably should
# be. From what I can tell, this isn't an issue in the rule itself but rather
# with our parsing of such annotations.
x: (
    "Optional"
    "["
    "str"
    "]"
)
cast((
    "Optional"
    "["
    "str"
    "]"
), None)
x: TypeAlias = (
    "Optional"
    "["
    "str"
    "]"
)

```

<!-- fmt:on -->
