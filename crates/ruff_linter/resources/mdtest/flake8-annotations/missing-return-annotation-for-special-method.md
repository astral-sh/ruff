# `missing-return-annotation-for-special-method` (`ANN204`)

```toml
target-version = "py315"
lint.select = ["ANN204"]
```

## Inferred return annotations

For these standard special methods, Ruff can suggest the conventional return annotation. The fix is
unsafe because adding an annotation can change runtime behavior.

<!-- fmt:off -->

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __str__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__str__`
 --> src/mdtest_snippet.py:3:9
  |
3 |     def __str__(self):
  |         ^^^^^^^
help: Add return type annotation: `str`
  |
2 |     # snapshot: missing-return-annotation-for-special-method
  -     def __str__(self):
3 +     def __str__(self) -> str:
4 |         ...
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __repr__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__repr__`
 --> src/mdtest_snippet.py:7:9
  |
7 |     def __repr__(self):
  |         ^^^^^^^^
help: Add return type annotation: `str`
  |
6 |     # snapshot: missing-return-annotation-for-special-method
  -     def __repr__(self):
7 +     def __repr__(self) -> str:
8 |         ...
  |
note: This is an unsafe fix and may change runtime behavior
```

Length methods conventionally return `int`.

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __len__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__len__`
  --> src/mdtest_snippet.py:11:9
   |
11 |     def __len__(self):
   |         ^^^^^^^
help: Add return type annotation: `int`
   |
10 |     # snapshot: missing-return-annotation-for-special-method
   -     def __len__(self):
11 +     def __len__(self) -> int:
12 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __length_hint__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__length_hint__`
  --> src/mdtest_snippet.py:15:9
   |
15 |     def __length_hint__(self):
   |         ^^^^^^^^^^^^^^^
help: Add return type annotation: `int`
   |
14 |     # snapshot: missing-return-annotation-for-special-method
   -     def __length_hint__(self):
15 +     def __length_hint__(self) -> int:
16 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Initialization and finalization methods conventionally return `None`.

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __init__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__init__`
  --> src/mdtest_snippet.py:19:9
   |
19 |     def __init__(self):
   |         ^^^^^^^^
help: Add return type annotation: `None`
   |
18 |     # snapshot: missing-return-annotation-for-special-method
   -     def __init__(self):
19 +     def __init__(self) -> None:
20 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __del__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__del__`
  --> src/mdtest_snippet.py:23:9
   |
23 |     def __del__(self):
   |         ^^^^^^^
help: Add return type annotation: `None`
   |
22 |     # snapshot: missing-return-annotation-for-special-method
   -     def __del__(self):
23 +     def __del__(self) -> None:
24 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Boolean, byte conversion, formatting, and membership methods return `bool`, `bytes`, or `str` as
appropriate.

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __bool__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__bool__`
  --> src/mdtest_snippet.py:27:9
   |
27 |     def __bool__(self):
   |         ^^^^^^^^
help: Add return type annotation: `bool`
   |
26 |     # snapshot: missing-return-annotation-for-special-method
   -     def __bool__(self):
27 +     def __bool__(self) -> bool:
28 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __bytes__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__bytes__`
  --> src/mdtest_snippet.py:31:9
   |
31 |     def __bytes__(self):
   |         ^^^^^^^^^
help: Add return type annotation: `bytes`
   |
30 |     # snapshot: missing-return-annotation-for-special-method
   -     def __bytes__(self):
31 +     def __bytes__(self) -> bytes:
32 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __format__(self, format_spec):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__format__`
  --> src/mdtest_snippet.py:35:9
   |
35 |     def __format__(self, format_spec):
   |         ^^^^^^^^^^
help: Add return type annotation: `str`
   |
34 |     # snapshot: missing-return-annotation-for-special-method
   -     def __format__(self, format_spec):
35 +     def __format__(self, format_spec) -> str:
36 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __contains__(self, item):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__contains__`
  --> src/mdtest_snippet.py:39:9
   |
39 |     def __contains__(self, item):
   |         ^^^^^^^^^^^^
help: Add return type annotation: `bool`
   |
38 |     # snapshot: missing-return-annotation-for-special-method
   -     def __contains__(self, item):
39 +     def __contains__(self, item) -> bool:
40 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Numeric conversion methods use the corresponding numeric type; `__index__` returns `int`.

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __complex__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__complex__`
  --> src/mdtest_snippet.py:43:9
   |
43 |     def __complex__(self):
   |         ^^^^^^^^^^^
help: Add return type annotation: `complex`
   |
42 |     # snapshot: missing-return-annotation-for-special-method
   -     def __complex__(self):
43 +     def __complex__(self) -> complex:
44 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __int__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__int__`
  --> src/mdtest_snippet.py:47:9
   |
47 |     def __int__(self):
   |         ^^^^^^^
help: Add return type annotation: `int`
   |
46 |     # snapshot: missing-return-annotation-for-special-method
   -     def __int__(self):
47 +     def __int__(self) -> int:
48 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __float__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__float__`
  --> src/mdtest_snippet.py:51:9
   |
51 |     def __float__(self):
   |         ^^^^^^^^^
help: Add return type annotation: `float`
   |
50 |     # snapshot: missing-return-annotation-for-special-method
   -     def __float__(self):
51 +     def __float__(self) -> float:
52 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Foo:
    # snapshot: missing-return-annotation-for-special-method
    def __index__(self):
        ...
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__index__`
  --> src/mdtest_snippet.py:55:9
   |
55 |     def __index__(self):
   |         ^^^^^^^^^
help: Add return type annotation: `int`
   |
54 |     # snapshot: missing-return-annotation-for-special-method
   -     def __index__(self):
55 +     def __index__(self) -> int:
56 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
