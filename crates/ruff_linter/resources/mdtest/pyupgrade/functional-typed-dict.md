# `functional-typed-dict` (`UP013`)

```toml
target-version = "py315"
lint.select = ["UP013"]
```

## Class keywords

The conversion preserves `closed` as a class keyword.

```py
from typing import TypedDict

Closed = TypedDict("Closed", {}, closed=True)  # snapshot: functional-typed-dict
```

```snapshot
error[UP013]: Convert `Closed` from `TypedDict` functional to class syntax
 --> src/mdtest_snippet.py:3:1
  |
3 | Closed = TypedDict("Closed", {}, closed=True)  # snapshot: functional-typed-dict
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `Closed` to class syntax
  |
2 |
  - Closed = TypedDict("Closed", {}, closed=True)  # snapshot: functional-typed-dict
3 + class Closed(TypedDict, closed=True):
4 +     pass  # snapshot: functional-typed-dict
5 | # snapshot: functional-typed-dict
  |
```

The conversion also preserves `extra_items` as a class keyword.

```py
# snapshot: functional-typed-dict
ExtraItems = TypedDict("ExtraItems", {}, extra_items=str)
```

```snapshot
error[UP013]: Convert `ExtraItems` from `TypedDict` functional to class syntax
 --> src/mdtest_snippet.py:5:1
  |
5 | ExtraItems = TypedDict("ExtraItems", {}, extra_items=str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `ExtraItems` to class syntax
  |
4 | # snapshot: functional-typed-dict
  - ExtraItems = TypedDict("ExtraItems", {}, extra_items=str)
5 + class ExtraItems(TypedDict, extra_items=str):
6 +     pass
  |
```

## Functional forms and fields

Ruff converts supported functional `TypedDict` declarations into class definitions. Ordinary
conversions are safe; a conversion that removes a comment is unsafe.

```py
from typing import TypedDict, NotRequired, Literal
import typing

# snapshot: functional-typed-dict
MyType = TypedDict("MyType", {"a": int, "b": str})
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
 --> src/mdtest_snippet.py:5:1
  |
5 | MyType = TypedDict("MyType", {"a": int, "b": str})
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
  |
4 | # snapshot: functional-typed-dict
  - MyType = TypedDict("MyType", {"a": int, "b": str})
5 + class MyType(TypedDict):
6 +     a: int
7 +     b: str
8 | # snapshot: functional-typed-dict
  |
```

Field definitions can be supplied by a `dict` call or as keyword arguments.

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", dict(a=int, b=str))
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
 --> src/mdtest_snippet.py:7:1
  |
7 | MyType = TypedDict("MyType", dict(a=int, b=str))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
6  | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", dict(a=int, b=str))
7  + class MyType(TypedDict):
8  +     a: int
9  +     b: str
10 | # snapshot: functional-typed-dict
   |
```

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", a=int, b=str)
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
 --> src/mdtest_snippet.py:9:1
  |
9 | MyType = TypedDict("MyType", a=int, b=str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
8  | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", a=int, b=str)
9  + class MyType(TypedDict):
10 +     a: int
11 +     b: str
12 | # snapshot: functional-typed-dict
   |
```

A declaration with no fields produces an empty class body.

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType")
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:11:1
   |
11 | MyType = TypedDict("MyType")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
10 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType")
11 + class MyType(TypedDict):
12 +     pass
13 | # snapshot: functional-typed-dict
   |
```

String annotations retain their spelling in the generated class.

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", {"a": "hello"})
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", a="hello")
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:13:1
   |
13 | MyType = TypedDict("MyType", {"a": "hello"})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
12 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", {"a": "hello"})
13 + class MyType(TypedDict):
14 +     a: "hello"
15 | # snapshot: functional-typed-dict
   |


error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:15:1
   |
15 | MyType = TypedDict("MyType", a="hello")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
14 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", a="hello")
15 + class MyType(TypedDict):
16 +     a: "hello"
17 | # snapshot: functional-typed-dict
   |
```

`NotRequired` remains in the field annotation.

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", {"a": NotRequired[dict]})
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:17:1
   |
17 | MyType = TypedDict("MyType", {"a": NotRequired[dict]})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
16 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", {"a": NotRequired[dict]})
17 + class MyType(TypedDict):
18 +     a: NotRequired[dict]
19 | # snapshot: functional-typed-dict
   |
```

The `total` option becomes a class keyword.

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", {"x": int, "y": int}, total=False)
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:19:1
   |
19 | MyType = TypedDict("MyType", {"x": int, "y": int}, total=False)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
18 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", {"x": int, "y": int}, total=False)
19 + class MyType(TypedDict, total=False):
20 +     x: int
21 +     y: int
22 | # snapshot: functional-typed-dict
   |
```

`Literal` annotations remain intact too.

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", {"key": Literal["value"]})
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:21:1
   |
21 | MyType = TypedDict("MyType", {"key": Literal["value"]})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
20 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", {"key": Literal["value"]})
21 + class MyType(TypedDict):
22 +     key: Literal["value"]
23 | # snapshot: functional-typed-dict
   |
```

A qualified `typing.TypedDict` reference is preserved in the class base.

```py
# snapshot: functional-typed-dict
MyType = typing.TypedDict("MyType", {"key": int})
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:23:1
   |
23 | MyType = typing.TypedDict("MyType", {"key": int})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
22 | # snapshot: functional-typed-dict
   - MyType = typing.TypedDict("MyType", {"key": int})
23 + class MyType(typing.TypedDict):
24 +     key: int
25 | MyType = TypedDict("MyType", {"in": int, "x-y": int})
   |
```

Invalid field identifiers and unpacked fields are not converted.

```py
MyType = TypedDict("MyType", {"in": int, "x-y": int})

c = {"c": float}
MyType = TypedDict("MyType", {"a": int, "b": str, **c})
```

Empty dictionary displays and calls also produce an empty class body.

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", {})
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:29:1
   |
29 | MyType = TypedDict("MyType", {})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
28 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", {})
29 + class MyType(TypedDict):
30 +     pass
31 | # snapshot: functional-typed-dict
   |
```

```py
# snapshot: functional-typed-dict
MyType = TypedDict("MyType", dict())
```

```snapshot
error[UP013]: Convert `MyType` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:31:1
   |
31 | MyType = TypedDict("MyType", dict())
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert `MyType` to class syntax
   |
30 | # snapshot: functional-typed-dict
   - MyType = TypedDict("MyType", dict())
31 + class MyType(TypedDict):
32 +     pass
33 |
   |
```

An inline comment within the field dictionary is discarded, making this fix unsafe.

<!-- fmt:off -->

```py

# snapshot: functional-typed-dict
X = TypedDict("X", {
    "some_config": int,  # important
})
```

```snapshot
error[UP013]: Convert `X` from `TypedDict` functional to class syntax
  --> src/mdtest_snippet.py:34:1
   |
34 | / X = TypedDict("X", {
35 | |     "some_config": int,  # important
36 | | })
   | |__^
help: Convert `X` to class syntax
   |
33 | # snapshot: functional-typed-dict
   - X = TypedDict("X", {
   -     "some_config": int,  # important
   - })
34 + class X(TypedDict):
35 +     some_config: int
36 | WithPrivate = TypedDict("WithPrivate", {"__x": int})
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Private and dunder field names are not converted.

```py
WithPrivate = TypedDict("WithPrivate", {"__x": int})

WithDunder = TypedDict("WithDunder", {"__x__": int})
```
