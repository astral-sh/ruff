# `numpy2-deprecation` (`NPY201`)

```toml
target-version = "py315"
lint.select = ["NPY201"]
```

## Removed members and type aliases

NumPy 2.0 removes members from its main namespace. For `add_docstring`, Ruff inserts an import
from `numpy.lib` at module scope even though the deprecated access is inside a function.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.add_docstring
```

```snapshot
error[NPY201]: `np.add_docstring` will be removed in NumPy 2.0. Use `numpy.lib.add_docstring` instead.
 --> src/mdtest_snippet.py:5:5
  |
5 |     np.add_docstring
  |     ^^^^^^^^^^^^^^^^
help: Replace with `numpy.lib.add_docstring`
  |
1 + from numpy.lib import add_docstring
2 | def func():
3 |     import numpy as np
4 |
5 |     # snapshot: numpy2-deprecation
  -     np.add_docstring
6 +     add_docstring
7 | def func():
  |
```

Another member moved to the same module, while internal APIs and conversions requiring a dtype
need manual migration.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.add_newdoc

    # snapshot: numpy2-deprecation
    np.add_newdoc_ufunc

    # snapshot: numpy2-deprecation
    np.asfarray([1, 2, 3])
```

```snapshot
error[NPY201]: `np.add_newdoc` will be removed in NumPy 2.0. Use `numpy.lib.add_newdoc` instead.
  --> src/mdtest_snippet.py:10:5
   |
10 |     np.add_newdoc
   |     ^^^^^^^^^^^^^
help: Replace with `numpy.lib.add_newdoc`
   |
1  + from numpy.lib import add_newdoc
2  | def func():
--------------------------------------------------------------------------------
10 |     # snapshot: numpy2-deprecation
   -     np.add_newdoc
11 +     add_newdoc
12 |
   |


error[NPY201]: `np.add_newdoc_ufunc` will be removed in NumPy 2.0. `add_newdoc_ufunc` is an internal function.
  --> src/mdtest_snippet.py:13:5
   |
13 |     np.add_newdoc_ufunc
   |     ^^^^^^^^^^^^^^^^^^^


error[NPY201]: `np.asfarray` will be removed in NumPy 2.0. Use `np.asarray` with a `float` dtype instead.
  --> src/mdtest_snippet.py:16:5
   |
16 |     np.asfarray([1, 2, 3])
   |     ^^^^^^^^^^^
```

The replacement for `byte_bounds` is available only in NumPy 2.0, so its import fix is unsafe.
`cast` requires a manual rewrite.

<!-- fmt:off -->

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.byte_bounds(np.array([1,2,3]))

    # snapshot: numpy2-deprecation
    np.cast
```

<!-- fmt:on -->

```snapshot
error[NPY201]: `np.byte_bounds` will be removed in NumPy 2.0. Use `numpy.lib.array_utils.byte_bounds` on NumPy 2.0, or ignore this warning on earlier versions.
  --> src/mdtest_snippet.py:21:5
   |
21 |     np.byte_bounds(np.array([1,2,3]))
   |     ^^^^^^^^^^^^^^
help: Replace with `numpy.lib.array_utils.byte_bounds` (requires NumPy 2.0 or greater)
   |
1  + from numpy.lib.array_utils import byte_bounds
2  | def func():
--------------------------------------------------------------------------------
21 |     # snapshot: numpy2-deprecation
   -     np.byte_bounds(np.array([1,2,3]))
22 +     byte_bounds(np.array([1,2,3]))
23 |
   |
note: This is an unsafe fix and may change runtime behavior


error[NPY201]: `np.cast` will be removed in NumPy 2.0. Use `np.asarray(arr, dtype=dtype)` instead.
  --> src/mdtest_snippet.py:24:5
   |
24 |     np.cast
   |     ^^^^^^^
```

Deprecated complex dtype aliases are renamed within NumPy. The removed compatibility module
instead reports that Python 2 is no longer supported.

<!-- fmt:off -->

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.cfloat(12+34j)

    # snapshot: numpy2-deprecation
    np.clongfloat(12 + 34j)

    # snapshot: numpy2-deprecation
    np.compat

    # snapshot: numpy2-deprecation
    np.complex_(12 + 34j)
```

<!-- fmt:on -->

```snapshot
error[NPY201]: `np.cfloat` will be removed in NumPy 2.0. Use `numpy.complex128` instead.
  --> src/mdtest_snippet.py:29:5
   |
29 |     np.cfloat(12+34j)
   |     ^^^^^^^^^
help: Replace with `numpy.complex128`
   |
28 |     # snapshot: numpy2-deprecation
   -     np.cfloat(12+34j)
29 +     np.complex128(12+34j)
30 |
   |


error[NPY201]: `np.clongfloat` will be removed in NumPy 2.0. Use `numpy.clongdouble` instead.
  --> src/mdtest_snippet.py:32:5
   |
32 |     np.clongfloat(12 + 34j)
   |     ^^^^^^^^^^^^^
help: Replace with `numpy.clongdouble`
   |
31 |     # snapshot: numpy2-deprecation
   -     np.clongfloat(12 + 34j)
32 +     np.clongdouble(12 + 34j)
33 |
   |


error[NPY201]: `np.compat` will be removed in NumPy 2.0. Python 2 is no longer supported.
  --> src/mdtest_snippet.py:35:5
   |
35 |     np.compat
   |     ^^^^^^^^^


error[NPY201]: `np.complex_` will be removed in NumPy 2.0. Use `numpy.complex128` instead.
  --> src/mdtest_snippet.py:38:5
   |
38 |     np.complex_(12 + 34j)
   |     ^^^^^^^^^^^
help: Replace with `numpy.complex128`
   |
37 |     # snapshot: numpy2-deprecation
   -     np.complex_(12 + 34j)
38 +     np.complex128(12 + 34j)
39 | def func():
   |
```

`DataSource` moves to a submodule; its fix adds an import despite the same name appearing in a
later compatibility fallback. Deprecation helpers require a manual warning or decorator instead.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.DataSource

    # snapshot: numpy2-deprecation
    np.deprecate

    # snapshot: numpy2-deprecation
    np.deprecate_with_doc
```

```snapshot
error[NPY201]: `np.DataSource` will be removed in NumPy 2.0. Use `numpy.lib.npyio.DataSource` instead.
  --> src/mdtest_snippet.py:43:5
   |
43 |     np.DataSource
   |     ^^^^^^^^^^^^^
help: Replace with `numpy.lib.npyio.DataSource`
   |
1  + from numpy.lib.npyio import DataSource
2  | def func():
--------------------------------------------------------------------------------
43 |     # snapshot: numpy2-deprecation
   -     np.DataSource
44 +     DataSource
45 |
   |


error[NPY201]: `np.deprecate` will be removed in NumPy 2.0. Emit `DeprecationWarning` with `warnings.warn` directly, or use `typing.deprecated`.
  --> src/mdtest_snippet.py:46:5
   |
46 |     np.deprecate
   |     ^^^^^^^^^^^^


error[NPY201]: `np.deprecate_with_doc` will be removed in NumPy 2.0. Emit `DeprecationWarning` with `warnings.warn` directly, or use `typing.deprecated`.
  --> src/mdtest_snippet.py:49:5
   |
49 |     np.deprecate_with_doc
   |     ^^^^^^^^^^^^^^^^^^^^^
```

Display, transpose, and type-promotion APIs receive migration guidance. An API without a
replacement is reported without a fix.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.disp(10)

    # snapshot: numpy2-deprecation
    np.fastCopyAndTranspose

    # snapshot: numpy2-deprecation
    np.find_common_type

    # snapshot: numpy2-deprecation
    np.get_array_wrap
```

```snapshot
error[NPY201]: `np.disp` will be removed in NumPy 2.0. Use a dedicated print function instead.
  --> src/mdtest_snippet.py:54:5
   |
54 |     np.disp(10)
   |     ^^^^^^^


error[NPY201]: `np.fastCopyAndTranspose` will be removed in NumPy 2.0. Use `arr.T.copy()` instead.
  --> src/mdtest_snippet.py:57:5
   |
57 |     np.fastCopyAndTranspose
   |     ^^^^^^^^^^^^^^^^^^^^^^^


error[NPY201]: `np.find_common_type` will be removed in NumPy 2.0. Use `numpy.promote_types` or `numpy.result_type` instead. To achieve semantics for the `scalar_types` argument, use `numpy.result_type` and pass the Python values `0`, `0.0`, or `0j`.
  --> src/mdtest_snippet.py:60:5
   |
60 |     np.find_common_type
   |     ^^^^^^^^^^^^^^^^^^^


error[NPY201]: `np.get_array_wrap` will be removed without replacement in NumPy 2.0
  --> src/mdtest_snippet.py:63:5
   |
63 |     np.get_array_wrap
   |     ^^^^^^^^^^^^^^^^^
```

The floating dtype and infinity aliases have supported NumPy replacements. The old error-state
getter requires the `errstate` context manager.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.float_

    # snapshot: numpy2-deprecation
    np.geterrobj

    # snapshot: numpy2-deprecation
    np.Inf

    # snapshot: numpy2-deprecation
    np.Infinity

    # snapshot: numpy2-deprecation
    np.infty
```

```snapshot
error[NPY201]: `np.float_` will be removed in NumPy 2.0. Use `numpy.float64` instead.
  --> src/mdtest_snippet.py:68:5
   |
68 |     np.float_
   |     ^^^^^^^^^
help: Replace with `numpy.float64`
   |
67 |     # snapshot: numpy2-deprecation
   -     np.float_
68 +     np.float64
69 |
   |


error[NPY201]: `np.geterrobj` will be removed in NumPy 2.0. Use the `np.errstate` context manager instead.
  --> src/mdtest_snippet.py:71:5
   |
71 |     np.geterrobj
   |     ^^^^^^^^^^^^


error[NPY201]: `np.Inf` will be removed in NumPy 2.0. Use `numpy.inf` instead.
  --> src/mdtest_snippet.py:74:5
   |
74 |     np.Inf
   |     ^^^^^^
help: Replace with `numpy.inf`
   |
73 |     # snapshot: numpy2-deprecation
   -     np.Inf
74 +     np.inf
75 |
   |


error[NPY201]: `np.Infinity` will be removed in NumPy 2.0. Use `numpy.inf` instead.
  --> src/mdtest_snippet.py:77:5
   |
77 |     np.Infinity
   |     ^^^^^^^^^^^
help: Replace with `numpy.inf`
   |
76 |     # snapshot: numpy2-deprecation
   -     np.Infinity
77 +     np.inf
78 |
   |


error[NPY201]: `np.infty` will be removed in NumPy 2.0. Use `numpy.inf` instead.
  --> src/mdtest_snippet.py:80:5
   |
80 |     np.infty
   |     ^^^^^^^^
help: Replace with `numpy.inf`
   |
79 |     # snapshot: numpy2-deprecation
   -     np.infty
80 +     np.inf
81 | def func():
   |
```

Some scalar-type queries have no replacement. `issubclass_` can use the Python builtin, while
other aliases still resolve to NumPy.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.issctype

    # snapshot: numpy2-deprecation
    np.issubclass_(np.int32, np.integer)

    # snapshot: numpy2-deprecation
    np.issubsctype

    # snapshot: numpy2-deprecation
    np.mat

    # snapshot: numpy2-deprecation
    np.maximum_sctype
```

```snapshot
error[NPY201]: `np.issctype` will be removed without replacement in NumPy 2.0
  --> src/mdtest_snippet.py:85:5
   |
85 |     np.issctype
   |     ^^^^^^^^^^^


error[NPY201]: `np.issubclass_` will be removed in NumPy 2.0. Use `issubclass` instead.
  --> src/mdtest_snippet.py:88:5
   |
88 |     np.issubclass_(np.int32, np.integer)
   |     ^^^^^^^^^^^^^^
help: Replace with `issubclass`
   |
87 |     # snapshot: numpy2-deprecation
   -     np.issubclass_(np.int32, np.integer)
88 +     issubclass(np.int32, np.integer)
89 |
   |


error[NPY201]: `np.issubsctype` will be removed in NumPy 2.0. Use `numpy.issubdtype` instead.
  --> src/mdtest_snippet.py:91:5
   |
91 |     np.issubsctype
   |     ^^^^^^^^^^^^^^
help: Replace with `numpy.issubdtype`
   |
90 |     # snapshot: numpy2-deprecation
   -     np.issubsctype
91 +     np.issubdtype
92 |
   |


error[NPY201]: `np.mat` will be removed in NumPy 2.0. Use `numpy.asmatrix` instead.
  --> src/mdtest_snippet.py:94:5
   |
94 |     np.mat
   |     ^^^^^^
help: Replace with `numpy.asmatrix`
   |
93 |     # snapshot: numpy2-deprecation
   -     np.mat
94 +     np.asmatrix
95 |
   |


error[NPY201]: `np.maximum_sctype` will be removed without replacement in NumPy 2.0
  --> src/mdtest_snippet.py:97:5
   |
97 |     np.maximum_sctype
   |     ^^^^^^^^^^^^^^^^^
```

NaN aliases are renamed, while `nbytes` requires a manual dtype property lookup. Negative
constants are replaced by an expression or a literal.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.NaN

    # snapshot: numpy2-deprecation
    np.nbytes[np.int64]

    # snapshot: numpy2-deprecation
    np.NINF

    # snapshot: numpy2-deprecation
    np.NZERO
```

```snapshot
error[NPY201]: `np.NaN` will be removed in NumPy 2.0. Use `numpy.nan` instead.
   --> src/mdtest_snippet.py:102:5
    |
102 |     np.NaN
    |     ^^^^^^
help: Replace with `numpy.nan`
    |
101 |     # snapshot: numpy2-deprecation
    -     np.NaN
102 +     np.nan
103 |
    |


error[NPY201]: `np.nbytes` will be removed in NumPy 2.0. Use `np.dtype(<dtype>).itemsize` instead.
   --> src/mdtest_snippet.py:105:5
    |
105 |     np.nbytes[np.int64]
    |     ^^^^^^^^^


error[NPY201]: `np.NINF` will be removed in NumPy 2.0. Use `-np.inf` instead.
   --> src/mdtest_snippet.py:108:5
    |
108 |     np.NINF
    |     ^^^^^^^
help: Replace with `-np.inf`
    |
107 |     # snapshot: numpy2-deprecation
    -     np.NINF
108 +     -np.inf
109 |
    |


error[NPY201]: `np.NZERO` will be removed in NumPy 2.0. Use `-0.0` instead.
   --> src/mdtest_snippet.py:111:5
    |
111 |     np.NZERO
    |     ^^^^^^^^
help: Replace with `-0.0`
    |
110 |     # snapshot: numpy2-deprecation
    -     np.NZERO
111 +     -0.0
112 | def func():
    |
```

Long dtype aliases and another NaN spelling have supported replacements; `lookfor` directs the
reader to NumPy’s documentation.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.longcomplex(12 + 34j)

    # snapshot: numpy2-deprecation
    np.longfloat(12 + 34j)

    # snapshot: numpy2-deprecation
    np.lookfor

    # snapshot: numpy2-deprecation
    np.NAN
```

```snapshot
error[NPY201]: `np.longcomplex` will be removed in NumPy 2.0. Use `numpy.clongdouble` instead.
   --> src/mdtest_snippet.py:116:5
    |
116 |     np.longcomplex(12 + 34j)
    |     ^^^^^^^^^^^^^^
help: Replace with `numpy.clongdouble`
    |
115 |     # snapshot: numpy2-deprecation
    -     np.longcomplex(12 + 34j)
116 +     np.clongdouble(12 + 34j)
117 |
    |


error[NPY201]: `np.longfloat` will be removed in NumPy 2.0. Use `numpy.longdouble` instead.
   --> src/mdtest_snippet.py:119:5
    |
119 |     np.longfloat(12 + 34j)
    |     ^^^^^^^^^^^^
help: Replace with `numpy.longdouble`
    |
118 |     # snapshot: numpy2-deprecation
    -     np.longfloat(12 + 34j)
119 +     np.longdouble(12 + 34j)
120 |
    |


error[NPY201]: `np.lookfor` will be removed in NumPy 2.0. Search NumPy’s documentation directly.
   --> src/mdtest_snippet.py:122:5
    |
122 |     np.lookfor
    |     ^^^^^^^^^^


error[NPY201]: `np.NAN` will be removed in NumPy 2.0. Use `numpy.nan` instead.
   --> src/mdtest_snippet.py:125:5
    |
125 |     np.NAN
    |     ^^^^^^
help: Replace with `numpy.nan`
    |
124 |     # snapshot: numpy2-deprecation
    -     np.NAN
125 +     np.nan
126 | def func():
    |
```

A deprecated import inside an `ImportError` or `ModuleNotFoundError` fallback is left unchanged
when the `try` branch imports its supported replacement.

```py
def func():
    import numpy as np

    try:
        from numpy.lib.npyio import DataSource
    except ImportError:
        from numpy import DataSource

    DataSource("foo").abspath()  # fine (`except ImportError` branch)

    try:
        from numpy.rec import format_parser
        from numpy import clongdouble
    except ModuleNotFoundError:
        from numpy import format_parser
        from numpy import longcomplex as clongdouble

    format_parser("foo")  # fine (`except ModuleNotFoundError` branch)
    clongdouble(42)  # fine (`except ModuleNotFoundError` branch)
```

## More removed APIs and attribute fallbacks

Other removed members are also reported without a replacement.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.obj2sctype(int)
```

```snapshot
error[NPY201]: `np.obj2sctype` will be removed without replacement in NumPy 2.0
 --> src/mdtest_snippet.py:5:5
  |
5 |     np.obj2sctype(int)
  |     ^^^^^^^^^^^^^
```

Positive infinity is renamed within NumPy, while positive zero becomes a literal. The
record-reading helpers require manual replacements.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.PINF

    # snapshot: numpy2-deprecation
    np.PZERO

    # snapshot: numpy2-deprecation
    np.recfromcsv

    # snapshot: numpy2-deprecation
    np.recfromtxt
```

```snapshot
error[NPY201]: `np.PINF` will be removed in NumPy 2.0. Use `numpy.inf` instead.
  --> src/mdtest_snippet.py:10:5
   |
10 |     np.PINF
   |     ^^^^^^^
help: Replace with `numpy.inf`
   |
9  |     # snapshot: numpy2-deprecation
   -     np.PINF
10 +     np.inf
11 |
   |


error[NPY201]: `np.PZERO` will be removed in NumPy 2.0. Use `0.0` instead.
  --> src/mdtest_snippet.py:13:5
   |
13 |     np.PZERO
   |     ^^^^^^^^
help: Replace with `0.0`
   |
12 |     # snapshot: numpy2-deprecation
   -     np.PZERO
13 +     0.0
14 |
   |


error[NPY201]: `np.recfromcsv` will be removed in NumPy 2.0. Use `np.genfromtxt` with comma delimiter instead.
  --> src/mdtest_snippet.py:16:5
   |
16 |     np.recfromcsv
   |     ^^^^^^^^^^^^^


error[NPY201]: `np.recfromtxt` will be removed in NumPy 2.0. Use `np.genfromtxt` instead.
  --> src/mdtest_snippet.py:19:5
   |
19 |     np.recfromtxt
   |     ^^^^^^^^^^^^^
```

A supported NumPy alias can be renamed directly; a standard-library replacement receives a new
import.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.round_(12.34)

    # snapshot: numpy2-deprecation
    np.safe_eval
```

```snapshot
error[NPY201]: `np.round_` will be removed in NumPy 2.0. Use `numpy.round` instead.
  --> src/mdtest_snippet.py:24:5
   |
24 |     np.round_(12.34)
   |     ^^^^^^^^^
help: Replace with `numpy.round`
   |
23 |     # snapshot: numpy2-deprecation
   -     np.round_(12.34)
24 +     np.round(12.34)
25 |
   |


error[NPY201]: `np.safe_eval` will be removed in NumPy 2.0. Use `ast.literal_eval` instead.
  --> src/mdtest_snippet.py:27:5
   |
27 |     np.safe_eval
   |     ^^^^^^^^^^^^
help: Replace with `ast.literal_eval`
   |
1  + from ast import literal_eval
2  | def func():
--------------------------------------------------------------------------------
27 |     # snapshot: numpy2-deprecation
   -     np.safe_eval
28 +     literal_eval
29 | def func():
   |
```

Removed scalar-type and configuration APIs receive guidance or a no-replacement diagnostic.
`set_numeric_ops` is not reported by this rule.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.sctype2char

    # snapshot: numpy2-deprecation
    np.sctypes

    # snapshot: numpy2-deprecation
    np.seterrobj

    np.set_numeric_ops

    # snapshot: numpy2-deprecation
    np.set_string_function
```

```snapshot
error[NPY201]: `np.sctype2char` will be removed without replacement in NumPy 2.0
  --> src/mdtest_snippet.py:32:5
   |
32 |     np.sctype2char
   |     ^^^^^^^^^^^^^^


error[NPY201]: `np.sctypes` will be removed without replacement in NumPy 2.0
  --> src/mdtest_snippet.py:35:5
   |
35 |     np.sctypes
   |     ^^^^^^^^^^


error[NPY201]: `np.seterrobj` will be removed in NumPy 2.0. Use the `np.errstate` context manager instead.
  --> src/mdtest_snippet.py:38:5
   |
38 |     np.seterrobj
   |     ^^^^^^^^^^^^


error[NPY201]: `np.set_string_function` will be removed in NumPy 2.0. Use `np.set_printoptions` for custom printing of NumPy objects.
  --> src/mdtest_snippet.py:43:5
   |
43 |     np.set_string_function
   |     ^^^^^^^^^^^^^^^^^^^^^^
```

Other dtype, text, inspection, and tracing aliases can be renamed or imported from their supported
module.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.singlecomplex(12 + 1j)

    # snapshot: numpy2-deprecation
    np.string_("asdf")

    # snapshot: numpy2-deprecation
    np.source

    # snapshot: numpy2-deprecation
    np.tracemalloc_domain

    # snapshot: numpy2-deprecation
    np.unicode_("asf")
```

```snapshot
error[NPY201]: `np.singlecomplex` will be removed in NumPy 2.0. Use `numpy.complex64` instead.
  --> src/mdtest_snippet.py:48:5
   |
48 |     np.singlecomplex(12 + 1j)
   |     ^^^^^^^^^^^^^^^^
help: Replace with `numpy.complex64`
   |
47 |     # snapshot: numpy2-deprecation
   -     np.singlecomplex(12 + 1j)
48 +     np.complex64(12 + 1j)
49 |
   |


error[NPY201]: `np.string_` will be removed in NumPy 2.0. Use `numpy.bytes_` instead.
  --> src/mdtest_snippet.py:51:5
   |
51 |     np.string_("asdf")
   |     ^^^^^^^^^^
help: Replace with `numpy.bytes_`
   |
50 |     # snapshot: numpy2-deprecation
   -     np.string_("asdf")
51 +     np.bytes_("asdf")
52 |
   |


error[NPY201]: `np.source` will be removed in NumPy 2.0. Use `inspect.getsource` instead.
  --> src/mdtest_snippet.py:54:5
   |
54 |     np.source
   |     ^^^^^^^^^
help: Replace with `inspect.getsource`
   |
1  + from inspect import getsource
2  | def func():
--------------------------------------------------------------------------------
54 |     # snapshot: numpy2-deprecation
   -     np.source
55 +     getsource
56 |
   |


error[NPY201]: `np.tracemalloc_domain` will be removed in NumPy 2.0. Use `numpy.lib.tracemalloc_domain` instead.
  --> src/mdtest_snippet.py:57:5
   |
57 |     np.tracemalloc_domain
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `numpy.lib.tracemalloc_domain`
   |
1  + from numpy.lib import tracemalloc_domain
2  | def func():
--------------------------------------------------------------------------------
57 |     # snapshot: numpy2-deprecation
   -     np.tracemalloc_domain
58 +     tracemalloc_domain
59 |
   |


error[NPY201]: `np.unicode_` will be removed in NumPy 2.0. Use `numpy.str_` instead.
  --> src/mdtest_snippet.py:60:5
   |
60 |     np.unicode_("asf")
   |     ^^^^^^^^^^^
help: Replace with `numpy.str_`
   |
59 |     # snapshot: numpy2-deprecation
   -     np.unicode_("asf")
60 +     np.str_("asf")
61 | def func():
   |
```

Variable inspection requires a manual migration; array stacking, reductions, and products have
supported aliases.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.who()

    # snapshot: numpy2-deprecation
    np.row_stack(([1, 2], [3, 4]))

    # snapshot: numpy2-deprecation
    np.alltrue([True, True])

    # snapshot: numpy2-deprecation
    np.sometrue([True, False])

    # snapshot: numpy2-deprecation
    np.cumproduct([1, 2, 3])

    # snapshot: numpy2-deprecation
    np.product([1, 2, 3])
```

```snapshot
error[NPY201]: `np.who` will be removed in NumPy 2.0. Use an IDE variable explorer or `locals()` instead.
  --> src/mdtest_snippet.py:65:5
   |
65 |     np.who()
   |     ^^^^^^


error[NPY201]: `np.row_stack` will be removed in NumPy 2.0. Use `numpy.vstack` instead.
  --> src/mdtest_snippet.py:68:5
   |
68 |     np.row_stack(([1, 2], [3, 4]))
   |     ^^^^^^^^^^^^
help: Replace with `numpy.vstack`
   |
67 |     # snapshot: numpy2-deprecation
   -     np.row_stack(([1, 2], [3, 4]))
68 +     np.vstack(([1, 2], [3, 4]))
69 |
   |


error[NPY201]: `np.alltrue` will be removed in NumPy 2.0. Use `numpy.all` instead.
  --> src/mdtest_snippet.py:71:5
   |
71 |     np.alltrue([True, True])
   |     ^^^^^^^^^^
help: Replace with `numpy.all`
   |
70 |     # snapshot: numpy2-deprecation
   -     np.alltrue([True, True])
71 +     np.all([True, True])
72 |
   |


error[NPY201]: `np.sometrue` will be removed in NumPy 2.0. Use `numpy.any` instead.
  --> src/mdtest_snippet.py:74:5
   |
74 |     np.sometrue([True, False])
   |     ^^^^^^^^^^^
help: Replace with `numpy.any`
   |
73 |     # snapshot: numpy2-deprecation
   -     np.sometrue([True, False])
74 +     np.any([True, False])
75 |
   |


error[NPY201]: `np.cumproduct` will be removed in NumPy 2.0. Use `numpy.cumprod` instead.
  --> src/mdtest_snippet.py:77:5
   |
77 |     np.cumproduct([1, 2, 3])
   |     ^^^^^^^^^^^^^
help: Replace with `numpy.cumprod`
   |
76 |     # snapshot: numpy2-deprecation
   -     np.cumproduct([1, 2, 3])
77 +     np.cumprod([1, 2, 3])
78 |
   |


error[NPY201]: `np.product` will be removed in NumPy 2.0. Use `numpy.prod` instead.
  --> src/mdtest_snippet.py:80:5
   |
80 |     np.product([1, 2, 3])
   |     ^^^^^^^^^^
help: Replace with `numpy.prod`
   |
79 |     # snapshot: numpy2-deprecation
   -     np.product([1, 2, 3])
80 +     np.prod([1, 2, 3])
81 | def func():
   |
```

`trapezoid` is a NumPy 2.0-only replacement, so renaming `trapz` is unsafe. `in1d` requires a
manual migration that accounts for output shape.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.trapz([1, 2, 3])

    # snapshot: numpy2-deprecation
    np.in1d([1, 2], [1, 3, 5])
```

```snapshot
error[NPY201]: `np.trapz` will be removed in NumPy 2.0. Use `numpy.trapezoid` on NumPy 2.0, or ignore this warning on earlier versions.
  --> src/mdtest_snippet.py:85:5
   |
85 |     np.trapz([1, 2, 3])
   |     ^^^^^^^^
help: Replace with `numpy.trapezoid` (requires NumPy 2.0 or greater)
   |
84 |     # snapshot: numpy2-deprecation
   -     np.trapz([1, 2, 3])
85 +     np.trapezoid([1, 2, 3])
86 |
   |
note: This is an unsafe fix and may change runtime behavior


error[NPY201]: `np.in1d` will be removed in NumPy 2.0. Use `np.isin` instead. Unlike `np.in1d`, `np.isin` preserves the shape of its input, so `np.in1d(ar1, ar2)` is equivalent to `np.isin(ar1, ar2).ravel()`.
  --> src/mdtest_snippet.py:88:5
   |
88 |     np.in1d([1, 2], [1, 3, 5])
   |     ^^^^^^^
```

Exception classes move to `numpy.exceptions` and receive imports. The character-array comparison
resolves through the existing NumPy module alias.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.AxisError

    # snapshot: numpy2-deprecation
    np.ComplexWarning

    # snapshot: numpy2-deprecation
    np.compare_chararrays
```

```snapshot
error[NPY201]: `np.AxisError` will be removed in NumPy 2.0. Use `numpy.exceptions.AxisError` instead.
  --> src/mdtest_snippet.py:93:5
   |
93 |     np.AxisError
   |     ^^^^^^^^^^^^
help: Replace with `numpy.exceptions.AxisError`
   |
1  + from numpy.exceptions import AxisError
2  | def func():
--------------------------------------------------------------------------------
93 |     # snapshot: numpy2-deprecation
   -     np.AxisError
94 +     AxisError
95 |
   |


error[NPY201]: `np.ComplexWarning` will be removed in NumPy 2.0. Use `numpy.exceptions.ComplexWarning` instead.
  --> src/mdtest_snippet.py:96:5
   |
96 |     np.ComplexWarning
   |     ^^^^^^^^^^^^^^^^^
help: Replace with `numpy.exceptions.ComplexWarning`
   |
1  + from numpy.exceptions import ComplexWarning
2  | def func():
--------------------------------------------------------------------------------
96 |     # snapshot: numpy2-deprecation
   -     np.ComplexWarning
97 +     ComplexWarning
98 |
   |


error[NPY201]: `np.compare_chararrays` will be removed in NumPy 2.0. Use `numpy.char.compare_chararrays` instead.
  --> src/mdtest_snippet.py:99:5
   |
99 |     np.compare_chararrays
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `numpy.char.compare_chararrays`
    |
98  |     # snapshot: numpy2-deprecation
    -     np.compare_chararrays
99  +     np.char.compare_chararrays
100 | def func():
    |
```

A deprecated access remains reported if a fallback catches the wrong exception or if the `try`
body never accessed its supported replacement.

```py
def func():
    import numpy as np

    try:
        np.all([True, True])
    except TypeError:
        # snapshot: numpy2-deprecation
        np.alltrue(
            [True, True]
        )  # Should emit a warning here (`except TypeError`, not `except AttributeError`)

    try:
        np.anyyyy([True, True])
    except AttributeError:
        # snapshot: numpy2-deprecation
        np.sometrue([True, True])  # Should emit a warning here
        # (must have an attribute access of the undeprecated name in the `try` body for it to be ignored)
```

```snapshot
error[NPY201]: `np.alltrue` will be removed in NumPy 2.0. Use `numpy.all` instead.
   --> src/mdtest_snippet.py:107:9
    |
107 |         np.alltrue(
    |         ^^^^^^^^^^
help: Replace with `numpy.all`
    |
106 |         # snapshot: numpy2-deprecation
    -         np.alltrue(
107 +         np.all(
108 |             [True, True]
    |


error[NPY201]: `np.sometrue` will be removed in NumPy 2.0. Use `numpy.any` instead.
   --> src/mdtest_snippet.py:115:9
    |
115 |         np.sometrue([True, True])  # Should emit a warning here
    |         ^^^^^^^^^^^
help: Replace with `numpy.any`
    |
114 |         # snapshot: numpy2-deprecation
    -         np.sometrue([True, True])  # Should emit a warning here
115 +         np.any([True, True])  # Should emit a warning here
116 |         # (must have an attribute access of the undeprecated name in the `try` body for it to be ignored)
    |
```

A matching `AttributeError` fallback is left unchanged when the `try` branch accesses the
nondeprecated attribute.

```py
def func():
    import numpy as np

    try:
        exc = np.exceptions.ComplexWarning
    except AttributeError:
        exc = np.ComplexWarning  # `except AttributeError` means that this is okay

    raise exc
```

## Exception types and moved members

NumPy 2.0 moves exception types into `numpy.exceptions`. The `RankWarning` fix is unsafe because its replacement requires NumPy 2.0 or later.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.DTypePromotionError
```

```snapshot
error[NPY201]: `np.DTypePromotionError` will be removed in NumPy 2.0. Use `numpy.exceptions.DTypePromotionError` instead.
 --> src/mdtest_snippet.py:5:5
  |
5 |     np.DTypePromotionError
  |     ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `numpy.exceptions.DTypePromotionError`
  |
1 + from numpy.exceptions import DTypePromotionError
2 | def func():
3 |     import numpy as np
4 |
5 |     # snapshot: numpy2-deprecation
  -     np.DTypePromotionError
6 +     DTypePromotionError
7 | def func():
  |
```

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.ModuleDeprecationWarning
```

```snapshot
error[NPY201]: `np.ModuleDeprecationWarning` will be removed in NumPy 2.0. Use `numpy.exceptions.ModuleDeprecationWarning` instead.
  --> src/mdtest_snippet.py:10:5
   |
10 |     np.ModuleDeprecationWarning
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `numpy.exceptions.ModuleDeprecationWarning`
   |
1  + from numpy.exceptions import ModuleDeprecationWarning
2  | def func():
--------------------------------------------------------------------------------
10 |     # snapshot: numpy2-deprecation
   -     np.ModuleDeprecationWarning
11 +     ModuleDeprecationWarning
12 | def func():
   |
```

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.RankWarning
```

```snapshot
error[NPY201]: `np.RankWarning` will be removed in NumPy 2.0. Use `numpy.exceptions.RankWarning` on NumPy 2.0, or ignore this warning on earlier versions.
  --> src/mdtest_snippet.py:15:5
   |
15 |     np.RankWarning
   |     ^^^^^^^^^^^^^^
help: Replace with `numpy.exceptions.RankWarning` (requires NumPy 2.0 or greater)
   |
1  + from numpy.exceptions import RankWarning
2  | def func():
--------------------------------------------------------------------------------
15 |     # snapshot: numpy2-deprecation
   -     np.RankWarning
16 +     RankWarning
17 | def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.TooHardError
```

```snapshot
error[NPY201]: `np.TooHardError` will be removed in NumPy 2.0. Use `numpy.exceptions.TooHardError` instead.
  --> src/mdtest_snippet.py:20:5
   |
20 |     np.TooHardError
   |     ^^^^^^^^^^^^^^^
help: Replace with `numpy.exceptions.TooHardError`
   |
1  + from numpy.exceptions import TooHardError
2  | def func():
--------------------------------------------------------------------------------
20 |     # snapshot: numpy2-deprecation
   -     np.TooHardError
21 +     TooHardError
22 | def func():
   |
```

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.VisibleDeprecationWarning
```

```snapshot
error[NPY201]: `np.VisibleDeprecationWarning` will be removed in NumPy 2.0. Use `numpy.exceptions.VisibleDeprecationWarning` instead.
  --> src/mdtest_snippet.py:25:5
   |
25 |     np.VisibleDeprecationWarning
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `numpy.exceptions.VisibleDeprecationWarning`
   |
1  + from numpy.exceptions import VisibleDeprecationWarning
2  | def func():
--------------------------------------------------------------------------------
25 |     # snapshot: numpy2-deprecation
   -     np.VisibleDeprecationWarning
26 +     VisibleDeprecationWarning
27 | def func():
   |
```

The `chararray` and `format_parser` members move to `numpy.char` and `numpy.rec`, respectively.

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.chararray
```

```snapshot
error[NPY201]: `np.chararray` will be removed in NumPy 2.0. Use `numpy.char.chararray` instead.
  --> src/mdtest_snippet.py:30:5
   |
30 |     np.chararray
   |     ^^^^^^^^^^^^
help: Replace with `numpy.char.chararray`
   |
29 |     # snapshot: numpy2-deprecation
   -     np.chararray
30 +     np.char.chararray
31 | def func():
   |
```

```py
def func():
    import numpy as np

    # snapshot: numpy2-deprecation
    np.format_parser
```

```snapshot
error[NPY201]: `np.format_parser` will be removed in NumPy 2.0. Use `numpy.rec.format_parser` instead.
  --> src/mdtest_snippet.py:35:5
   |
35 |     np.format_parser
   |     ^^^^^^^^^^^^^^^^
help: Replace with `numpy.rec.format_parser`
   |
1  + from numpy.rec import format_parser
2  | def func():
--------------------------------------------------------------------------------
35 |     # snapshot: numpy2-deprecation
   -     np.format_parser
36 +     format_parser
   |
```
