# `type-comparison` (`E721`)

```toml
target-version = "py315"
lint.select = ["E721"]
```

## Equality comparisons with types

Equality and inequality checks against a recognized type are reported. Use identity checks or
`isinstance` when those express the intended operation.

```py
# snapshot: type-comparison
if type(res) == type(42):
    pass
```

```snapshot
error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
 --> src/mdtest_snippet.py:2:4
  |
2 | if type(res) == type(42):
  |    ^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 4 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
if type(res) != type(""):
    pass
```

```py
# snapshot: type-comparison
if type(res) == memoryview:
    pass
```

```snapshot
error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
 --> src/mdtest_snippet.py:8:4
  |
8 | if type(res) == memoryview:
  |    ^^^^^^^^^^^^^^^^^^^^^^^
```

Comparisons against unrelated attributes, and identity checks against a type, are accepted.

```py
import types

if res == types.IntType:
    pass
import types

if type(res) is not types.ListType:
    pass
```

Two independent type comparisons in one assertion each receive a diagnostic.

```py
# snapshot: type-comparison
# snapshot: type-comparison
assert type(res) == type(False) or type(res) == type(None)
```

```snapshot
error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
  --> src/mdtest_snippet.py:20:8
   |
20 | assert type(res) == type(False) or type(res) == type(None)
   |        ^^^^^^^^^^^^^^^^^^^^^^^^


error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
  --> src/mdtest_snippet.py:20:36
   |
20 | assert type(res) == type(False) or type(res) == type(None)
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^
```

Different tuple and list spellings are still checked; explicit identity comparisons are accepted.

```py
# error: 8 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
assert type(res) == type([])
# error: 8 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
assert type(res) == type(())
# error: 8 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
assert type(res) == type((0,))
# error: 8 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
assert type(res) == type((0))
# error: 8 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
assert type(res) != type((1,))
assert type(res) is type((1,))
```

For a multiline comparison, the diagnostic highlights the entire expression.

```py
# snapshot: type-comparison
assert type(res) == type(
    [
        2,
    ]
)
```

```snapshot
error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
  --> src/mdtest_snippet.py:33:8
   |
33 |   assert type(res) == type(
   |  ________^
34 | |     [
35 | |         2,
36 | |     ]
37 | | )
   | |_^
```

Identity checks are accepted with unusual spacing, while an equality comparison highlights the
entire expression.

<!-- fmt:off -->

```py
assert type(res) is not type((1, ))
# snapshot: type-comparison
assert type(res) == type ([2, ])
```

```snapshot
error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
  --> src/mdtest_snippet.py:40:8
   |
40 | assert type(res) == type ([2, ])
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 8 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
assert type(res) == type( ( ) )
# error: 8 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
assert type(res) == type( (0, ) )
```

<!-- fmt:on -->

`isinstance` and identity checks are accepted. An equality check against the builtin `type` is
reported. A custom `types` import and its attributes are not recognized as builtin types.

```py
import types

if isinstance(res, int):
    pass
if isinstance(res, str):
    pass
if isinstance(res, types.MethodType):
    pass
if isinstance(res, memoryview):
    pass
if type(res) is type:
    pass
# error: 4 [type-comparison] "Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks"
if type(res) == type:
    pass


def func_histype(a, b, c):
    pass
```

```py
from . import custom_types as types

red = types.ColorTypeRED
red is types.ColorType.RED
```

## Identity comparisons in methods

These method bodies use `is`, so they are accepted even when a method or local function is named
`type`.

```py
class Foo:
    def asdf(self, value: str | None):
        if type(value) is str:
            ...


class Foo:
    def type(self):
        pass

    def asdf(self, value: str | None):
        if type(value) is str:
            ...


class Foo:
    def asdf(self, value: str | None):
        def type():
            pass

        # Okay
        if type(value) is str:
            ...
```

## NumPy dtype values and qualified builtin calls

Comparisons involving an attribute or call recognized as a NumPy dtype are accepted. A bare name
spelled `dtype` is not treated as a dtype value.

```py
import numpy as np

x.dtype == float

np.dtype(int) == float
```

```py
# snapshot: type-comparison
dtype == float
```

```snapshot
error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
 --> src/mdtest_snippet.py:7:1
  |
7 | dtype == float
  | ^^^^^^^^^^^^^^
```

A qualified `builtins.type` call is recognized as a type comparison.

```py
import builtins

# snapshot: type-comparison
if builtins.type(res) == memoryview:  # E721
    pass
```

```snapshot
error[E721]: Use `is` and `is not` for type comparisons, or `isinstance()` for isinstance checks
  --> src/mdtest_snippet.py:11:4
   |
11 | if builtins.type(res) == memoryview:  # E721
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Unrelated exception handlers

Exception handlers are not type comparisons. Python code inside a string literal is also ignored.

```py
try:
    pass
except:
    pass

try:
    pass
except Exception:
    pass
except:
    pass

try:
    pass
except:
    pass

fake_code = """"
try:
    do_something()
except:
    pass
"""

try:
    pass
except Exception:
    pass
```

## Comparing a custom function result

A relatively imported function whose name includes `type` is not a call to the builtin `type`.

```py
from . import compute_type

if compute_type(foo) == 5:
    pass
```
