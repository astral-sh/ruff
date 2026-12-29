# `functional-named-tuple` (`UP014`)

```toml
target-version = "py315"
lint.select = ["UP014"]
```

## Functional declarations and fields

Ruff converts supported functional `NamedTuple` declarations into class definitions. The fix is safe
unless it removes a comment.

```py
from typing import NamedTuple
import typing

# snapshot: functional-named-tuple
MyType = NamedTuple("MyType", [("a", int), ("b", tuple[str, ...])])
```

```snapshot
error[UP014]: Convert `MyType` from `NamedTuple` functional to class syntax
 --> src/mdtest_snippet.py:5:1
  |
5 | MyType = NamedTuple("MyType", [("a", int), ("b", tuple[str, ...])])
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
  |
4 | # snapshot: functional-named-tuple
  - MyType = NamedTuple("MyType", [("a", int), ("b", tuple[str, ...])])
5 + class MyType(NamedTuple):
6 +     a: int
7 +     b: tuple[str, ...]
8 | # snapshot: functional-named-tuple
  |
```

A qualified `typing.NamedTuple` reference remains qualified in the class base.

```py
# snapshot: functional-named-tuple
MyType = typing.NamedTuple("MyType", [("a", int), ("b", str)])
```

```snapshot
error[UP014]: Convert `MyType` from `NamedTuple` functional to class syntax
 --> src/mdtest_snippet.py:7:1
  |
7 | MyType = typing.NamedTuple("MyType", [("a", int), ("b", str)])
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
6  | # snapshot: functional-named-tuple
   - MyType = typing.NamedTuple("MyType", [("a", int), ("b", str)])
7  + class MyType(typing.NamedTuple):
8  +     a: int
9  +     b: str
10 | MyType = NamedTuple("MyType", [("x-y", int), ("b", tuple[str, ...])])
   |
```

An invalid field identifier is not converted.

```py
MyType = NamedTuple("MyType", [("x-y", int), ("b", tuple[str, ...])])
```

Omitted and empty field lists generate a class body containing `pass`.

```py
# snapshot: functional-named-tuple
MyType = typing.NamedTuple("MyType")
```

```snapshot
error[UP014]: Convert `MyType` from `NamedTuple` functional to class syntax
  --> src/mdtest_snippet.py:10:1
   |
10 | MyType = typing.NamedTuple("MyType")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
9  | # snapshot: functional-named-tuple
   - MyType = typing.NamedTuple("MyType")
10 + class MyType(typing.NamedTuple):
11 +     pass
12 | # snapshot: functional-named-tuple
   |
```

```py
# snapshot: functional-named-tuple
MyType = typing.NamedTuple("MyType", [])
```

```snapshot
error[UP014]: Convert `MyType` from `NamedTuple` functional to class syntax
  --> src/mdtest_snippet.py:12:1
   |
12 | MyType = typing.NamedTuple("MyType", [])
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
11 | # snapshot: functional-named-tuple
   - MyType = typing.NamedTuple("MyType", [])
12 + class MyType(typing.NamedTuple):
13 +     pass
14 | # snapshot: functional-named-tuple
   |
```

Fields can also be supplied as keyword arguments.

```py
# snapshot: functional-named-tuple
MyType = typing.NamedTuple("MyType", a=int, b=tuple[str, ...])
```

```snapshot
error[UP014]: Convert `MyType` from `NamedTuple` functional to class syntax
  --> src/mdtest_snippet.py:14:1
   |
14 | MyType = typing.NamedTuple("MyType", a=int, b=tuple[str, ...])
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
13 | # snapshot: functional-named-tuple
   - MyType = typing.NamedTuple("MyType", a=int, b=tuple[str, ...])
14 + class MyType(typing.NamedTuple):
15 +     a: int
16 +     b: tuple[str, ...]
17 | MyType = typing.NamedTuple("MyType", [("a", int)], [("b", str)])
   |
```

Unsupported positional and keyword combinations are not converted.

```py
MyType = typing.NamedTuple("MyType", [("a", int)], [("b", str)])
MyType = typing.NamedTuple("MyType", [("a", int)], b=str)
MyType = typing.NamedTuple(typename="MyType", a=int, b=str)
```

A starred annotation in the field list is not converted
([#8402](https://github.com/astral-sh/ruff/issues/8402#issuecomment-1788787357)).

```py
S3File = NamedTuple(
    "S3File",
    [
        ("dataHPK", *str),
    ],
)
```

Removing a comment from the field list makes the fix unsafe.

<!-- fmt:off -->

```py

# snapshot: functional-named-tuple
X = NamedTuple("X", [
    ("some_config", int),  # important
])


```

```snapshot
error[UP014]: Convert `X` from `NamedTuple` functional to class syntax
  --> src/mdtest_snippet.py:26:1
   |
26 | / X = NamedTuple("X", [
27 | |     ("some_config", int),  # important
28 | | ])
   | |__^
help: Convert `X` to class syntax
   |
25 | # snapshot: functional-named-tuple
   - X = NamedTuple("X", [
   -     ("some_config", int),  # important
   - ])
26 + class X(NamedTuple):
27 +     some_config: int
28 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
