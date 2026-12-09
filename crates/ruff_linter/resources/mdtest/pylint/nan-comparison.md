# `nan-comparison` (`PLW0177`)

```toml
target-version = "py315"
lint.select = ["PLW0177"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Recognizing NaN values

NaN does not compare equal to itself. Ruff recommends `math.isnan` for a comparison to a builtin
floating-point NaN.

```py
import math
from math import nan as bad_val
import numpy as np
from numpy import nan as npy_nan


x = float("nan")
y = np.NaN

# snapshot: nan-comparison
if x == float("nan"):
    pass
```

```snapshot
error[PLW0177]: Comparing against a NaN value; use `math.isnan` instead
  --> src/mdtest_snippet.py:11:9
   |
11 | if x == float("nan"):
   |         ^^^^^^^^^^^^
```

The spelling of `nan` in the string passed to `float` is case-insensitive.

```py
# error: 9 [nan-comparison] "Comparing against a NaN value; use `math.isnan` instead"
if x == float("NaN"):
    pass

# error: 9 [nan-comparison] "Comparing against a NaN value; use `math.isnan` instead"
if x == float("NAN"):
    pass

# error: 9 [nan-comparison] "Comparing against a NaN value; use `math.isnan` instead"
if x == float("Nan"):
    pass
```

The same recommendation applies to `math.nan` and an imported alias.

```py
# snapshot: nan-comparison
if x == math.nan:
    pass

# snapshot: nan-comparison
if x == bad_val:
    pass
```

```snapshot
error[PLW0177]: Comparing against a NaN value; use `math.isnan` instead
  --> src/mdtest_snippet.py:25:9
   |
25 | if x == math.nan:
   |         ^^^^^^^^


error[PLW0177]: Comparing against a NaN value; use `math.isnan` instead
  --> src/mdtest_snippet.py:29:9
   |
29 | if x == bad_val:
   |         ^^^^^^^
```

NumPy NaN constants and aliases use the NumPy-specific `np.isnan` recommendation.

```py
# snapshot: nan-comparison
if y == np.NaN:
    pass

# error: 9 [nan-comparison] "Comparing against a NaN value; use `np.isnan` instead"
if y == np.NAN:
    pass

# error: 9 [nan-comparison] "Comparing against a NaN value; use `np.isnan` instead"
if y == np.nan:
    pass

# snapshot: nan-comparison
if y == npy_nan:
    pass
```

```snapshot
error[PLW0177]: Comparing against a NaN value; use `np.isnan` instead
  --> src/mdtest_snippet.py:32:9
   |
32 | if y == np.NaN:
   |         ^^^^^^


error[PLW0177]: Comparing against a NaN value; use `np.isnan` instead
  --> src/mdtest_snippet.py:44:9
   |
44 | if y == npy_nan:
   |         ^^^^^^^
```

An explicitly qualified `builtins.float` call is recognized.

```py
import builtins

# snapshot: nan-comparison
if x == builtins.float("nan"):
    pass
```

```snapshot
error[PLW0177]: Comparing against a NaN value; use `math.isnan` instead
  --> src/mdtest_snippet.py:49:9
   |
49 | if x == builtins.float("nan"):
   |         ^^^^^^^^^^^^^^^^^^^^^
```

Value patterns for NumPy and `math` NaN constants are reported; class and capture patterns are not
treated as NaN comparisons ([#16374](https://github.com/astral-sh/ruff/issues/16374)).

```py
match number:
    # snapshot: nan-comparison
    case np.nan:
        ...
    # snapshot: nan-comparison
    case math.nan:
        ...

    case np.nan():
        ...
    case math.nan():
        ...
    case float("nan"):
        ...
    case npy_nan:
        ...
```

```snapshot
error[PLW0177]: Comparing against a NaN value; use `np.isnan` instead
  --> src/mdtest_snippet.py:53:10
   |
53 |     case np.nan:
   |          ^^^^^^


error[PLW0177]: Comparing against a NaN value; use `math.isnan` instead
  --> src/mdtest_snippet.py:56:10
   |
56 |     case math.nan:
   |          ^^^^^^^^
```

Calling an `isnan` function is accepted. Comparisons with ordinary numbers, infinity, strings, or
other float inputs are not reported.

```py
# OK
if math.isnan(x):
    pass

# OK
if np.isnan(y):
    pass

# OK
if x == 0:
    pass

# OK
if x == float("32"):
    pass

# OK
if x == float(42):
    pass

# OK
if y == np.inf:
    pass

# OK
if x == "nan":
    pass
```

Signed NaN strings with surrounding Unicode or escaped whitespace are recognized
([#18596](https://github.com/astral-sh/ruff/issues/18596)).

```py
# snapshot: nan-comparison
assert x == float("-NaN ")
# error: 13 [nan-comparison] "Comparing against a NaN value; use `math.isnan` instead"
assert x == float(" \n+nan   \t")
```

```snapshot
error[PLW0177]: Comparing against a NaN value; use `math.isnan` instead
  --> src/mdtest_snippet.py:95:13
   |
95 | assert x == float("-NaN ")
   |             ^^^^^^^^^^^^^^
```
