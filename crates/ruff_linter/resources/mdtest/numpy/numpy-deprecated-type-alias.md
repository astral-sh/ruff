# `numpy-deprecated-type-alias` (`NPY001`)

```toml
target-version = "py315"
lint.select = ["NPY001"]
```

## Deprecated aliases

NumPy’s deprecated scalar aliases are replaced safely with the corresponding Python builtins.

```py
import numpy as npy
import numpy as np
import numpy

# snapshot: numpy-deprecated-type-alias
npy.float
# snapshot: numpy-deprecated-type-alias
npy.int
```

```snapshot
error[NPY001]: Type alias `np.float` is deprecated, replace with builtin type
 --> src/mdtest_snippet.py:6:1
  |
6 | npy.float
  | ^^^^^^^^^
help: Replace `np.float` with builtin type
  |
5 | # snapshot: numpy-deprecated-type-alias
  - npy.float
6 + float
7 | # snapshot: numpy-deprecated-type-alias
  |


error[NPY001]: Type alias `np.int` is deprecated, replace with builtin type
 --> src/mdtest_snippet.py:8:1
  |
8 | npy.int
  | ^^^^^^^
help: Replace `np.int` with builtin type
  |
7 | # snapshot: numpy-deprecated-type-alias
  - npy.int
8 + int
9 | # snapshot: numpy-deprecated-type-alias
  |
```

The replacement applies in a comparison too.

```py
# snapshot: numpy-deprecated-type-alias
if dtype == np.object:
    ...
```

```snapshot
error[NPY001]: Type alias `np.object` is deprecated, replace with builtin type
  --> src/mdtest_snippet.py:10:13
   |
10 | if dtype == np.object:
   |             ^^^^^^^^^
help: Replace `np.object` with builtin type
   |
9  | # snapshot: numpy-deprecated-type-alias
   - if dtype == np.object:
10 + if dtype == object:
11 |     ...
   |
```

Only the deprecated names in this sequence are replaced; the concrete NumPy byte and integer-width types remain unchanged.

```py
# snapshot: numpy-deprecated-type-alias
# snapshot: numpy-deprecated-type-alias
result = result.select_dtypes([np.byte, np.ubyte, np.short, np.ushort, np.int, np.complex])
```

```snapshot
error[NPY001]: Type alias `np.int` is deprecated, replace with builtin type
  --> src/mdtest_snippet.py:14:72
   |
14 | result = result.select_dtypes([np.byte, np.ubyte, np.short, np.ushort, np.int, np.complex])
   |                                                                        ^^^^^^
help: Replace `np.int` with builtin type
   |
13 | # snapshot: numpy-deprecated-type-alias
   - result = result.select_dtypes([np.byte, np.ubyte, np.short, np.ushort, np.int, np.complex])
14 + result = result.select_dtypes([np.byte, np.ubyte, np.short, np.ushort, int, np.complex])
15 | pdf = pd.DataFrame(
   |


error[NPY001]: Type alias `np.complex` is deprecated, replace with builtin type
  --> src/mdtest_snippet.py:14:80
   |
14 | result = result.select_dtypes([np.byte, np.ubyte, np.short, np.ushort, np.int, np.complex])
   |                                                                                ^^^^^^^^^^
help: Replace `np.complex` with builtin type
   |
13 | # snapshot: numpy-deprecated-type-alias
   - result = result.select_dtypes([np.byte, np.ubyte, np.short, np.ushort, np.int, np.complex])
14 + result = result.select_dtypes([np.byte, np.ubyte, np.short, np.ushort, np.int, complex])
15 | pdf = pd.DataFrame(
   |
```

An alias used as a keyword argument is replaced in place.

```py
pdf = pd.DataFrame(
    data=[[1, 2, 3]],
    columns=["a", "b", "c"],
    # snapshot: numpy-deprecated-type-alias
    dtype=numpy.object,
)
```

```snapshot
error[NPY001]: Type alias `np.object` is deprecated, replace with builtin type
  --> src/mdtest_snippet.py:19:11
   |
19 |     dtype=numpy.object,
   |           ^^^^^^^^^^^^
help: Replace `np.object` with builtin type
   |
18 |     # snapshot: numpy-deprecated-type-alias
   -     dtype=numpy.object,
19 +     dtype=object,
20 | )
   |
```

The same replacement applies inside a method argument.

```py
# snapshot: numpy-deprecated-type-alias
_ = arr.astype(np.int)
```

```snapshot
error[NPY001]: Type alias `np.int` is deprecated, replace with builtin type
  --> src/mdtest_snippet.py:22:16
   |
22 | _ = arr.astype(np.int)
   |                ^^^^^^
help: Replace `np.int` with builtin type
   |
21 | # snapshot: numpy-deprecated-type-alias
   - _ = arr.astype(np.int)
22 + _ = arr.astype(int)
23 | from numpy import float
   |
```

A directly imported alias may need to refer to the builtin explicitly to avoid rebinding the imported name ([#6952](https://github.com/astral-sh/ruff/issues/6952)).

```py
from numpy import float

# snapshot: numpy-deprecated-type-alias
float(1)

```

```snapshot
error[NPY001]: Type alias `np.float` is deprecated, replace with builtin type
  --> src/mdtest_snippet.py:26:1
   |
26 | float(1)
   | ^^^^^
help: Replace `np.float` with builtin type
   |
23 | from numpy import float
24 + import builtins
25 |
26 | # snapshot: numpy-deprecated-type-alias
   - float(1)
27 + builtins.float(1)
   |
```
