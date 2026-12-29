# `complex-default-for-annotated-parameter-in-stub` (`PYI011`)

```toml
target-version = "py315"
lint.select = ["PYI011"]
```

## Annotated defaults

Simple literals and small, unnested containers are accepted as defaults for annotated stub parameters.
Other expressions are replaced with `...`.

```pyi
import math
import os
import sys
from math import inf

import numpy as np
```

```pyi
def f12(
    x,
    # snapshot: complex-default-for-annotated-parameter-in-stub
    y: str = os.pathsep,  # Error PYI011 Only simple default values allowed for typed arguments
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:10:14
   |
10 |     y: str = os.pathsep,  # Error PYI011 Only simple default values allowed for typed arguments
   |              ^^^^^^^^^^
help: Replace default value with `...`
   |
9  |     # snapshot: complex-default-for-annotated-parameter-in-stub
   -     y: str = os.pathsep,  # Error PYI011 Only simple default values allowed for typed arguments
10 +     y: str = ...,  # Error PYI011 Only simple default values allowed for typed arguments
11 | ) -> None: ...
   |
```

```pyi
def f11(*, x: str = "x") -> None: ...  # OK
```

```pyi
def f13(
    x: list[str] = [  # OK
        "foo",
        "bar",
        "baz",
    ],
) -> None: ...
```

```pyi
def f14(
    x: tuple[str, ...] = (  # OK
        "foo",
        "bar",
        "baz",
    ),
) -> None: ...
```

```pyi
def f15(
    x: set[str] = {  # OK
        "foo",
        "bar",
        "baz",
    },
) -> None: ...
```

```pyi
def f151(x: dict[int, int] = {1: 2}) -> None: ...  # Ok
```

Unpacking, oversized or nested containers, and calls are too complex.

<!-- fmt:off -->

```pyi
def f152(
    x: dict[
        int, int
        # snapshot: complex-default-for-annotated-parameter-in-stub
    ] = {  # Error PYI011 Only simple default values allowed for typed arguments
        1: 2,
        **{3: 4},
    }
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:39:9
   |
39 |       ] = {  # Error PYI011 Only simple default values allowed for typed arguments
   |  _________^
40 | |         1: 2,
41 | |         **{3: 4},
42 | |     }
   | |_____^
help: Replace default value with `...`
   |
38 |         # snapshot: complex-default-for-annotated-parameter-in-stub
   -     ] = {  # Error PYI011 Only simple default values allowed for typed arguments
   -         1: 2,
   -         **{3: 4},
   -     }
39 +     ] = ...
40 | ) -> None: ...
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
def f153(
    x: list[
        int
        # snapshot: complex-default-for-annotated-parameter-in-stub
    ] = [  # Error PYI011 Only simple default values allowed for typed arguments
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
    ]
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:48:9
   |
48 |       ] = [  # Error PYI011 Only simple default values allowed for typed arguments
   |  _________^
49 | |         1,
50 | |         2,
51 | |         3,
52 | |         4,
53 | |         5,
54 | |         6,
55 | |         7,
56 | |         8,
57 | |         9,
58 | |         10,
59 | |         11,
60 | |     ]
   | |_____^
help: Replace default value with `...`
   |
47 |         # snapshot: complex-default-for-annotated-parameter-in-stub
   -     ] = [  # Error PYI011 Only simple default values allowed for typed arguments
   -         1,
   -         2,
   -         3,
   -         4,
   -         5,
   -         6,
   -         7,
   -         8,
   -         9,
   -         10,
   -         11,
   -     ]
48 +     ] = ...
49 | ) -> None: ...
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
def f154(
    x: tuple[
        str, tuple[str, ...]
        # snapshot: complex-default-for-annotated-parameter-in-stub
    ] = (  # Error PYI011 Only simple default values allowed for typed arguments
        "foo",
        ("bar", "baz"),
    )
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:66:9
   |
66 |       ] = (  # Error PYI011 Only simple default values allowed for typed arguments
   |  _________^
67 | |         "foo",
68 | |         ("bar", "baz"),
69 | |     )
   | |_____^
help: Replace default value with `...`
   |
65 |         # snapshot: complex-default-for-annotated-parameter-in-stub
   -     ] = (  # Error PYI011 Only simple default values allowed for typed arguments
   -         "foo",
   -         ("bar", "baz"),
   -     )
66 +     ] = ...
67 | ) -> None: ...
   |
```

<!-- fmt:on -->

```pyi
def f141(
    x: list[
        int
        # snapshot: complex-default-for-annotated-parameter-in-stub
    ] = [  # Error PYI011 Only simple default values allowed for typed arguments
        *range(10)
    ],
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:75:9
   |
75 |       ] = [  # Error PYI011 Only simple default values allowed for typed arguments
   |  _________^
76 | |         *range(10)
77 | |     ],
   | |_____^
help: Replace default value with `...`
   |
74 |         # snapshot: complex-default-for-annotated-parameter-in-stub
   -     ] = [  # Error PYI011 Only simple default values allowed for typed arguments
   -         *range(10)
   -     ],
75 +     ] = ...,
76 | ) -> None: ...
   |
```

```pyi
def f142(
    x: list[
        int
        # snapshot: complex-default-for-annotated-parameter-in-stub
    ] = list(  # Error PYI011 Only simple default values allowed for typed arguments
        range(10)
    ),
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:83:9
   |
83 |       ] = list(  # Error PYI011 Only simple default values allowed for typed arguments
   |  _________^
84 | |         range(10)
85 | |     ),
   | |_____^
help: Replace default value with `...`
   |
82 |         # snapshot: complex-default-for-annotated-parameter-in-stub
   -     ] = list(  # Error PYI011 Only simple default values allowed for typed arguments
   -         range(10)
   -     ),
83 +     ] = ...,
84 | ) -> None: ...
   |
```

<!-- fmt:off -->

```pyi
def f16(
    x: frozenset[
        bytes
        # snapshot: complex-default-for-annotated-parameter-in-stub
    ] = frozenset(  # Error PYI011 Only simple default values allowed for typed arguments
        {b"foo", b"bar", b"baz"}
    )
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:91:9
   |
91 |       ] = frozenset(  # Error PYI011 Only simple default values allowed for typed arguments
   |  _________^
92 | |         {b"foo", b"bar", b"baz"}
93 | |     )
   | |_____^
help: Replace default value with `...`
   |
90 |         # snapshot: complex-default-for-annotated-parameter-in-stub
   -     ] = frozenset(  # Error PYI011 Only simple default values allowed for typed arguments
   -         {b"foo", b"bar", b"baz"}
   -     )
91 +     ] = ...
92 | ) -> None: ...
   |
```

<!-- fmt:on -->

Expressions that combine values are rejected, including expressions split across physical lines.

```pyi
def f17(
    # snapshot: complex-default-for-annotated-parameter-in-stub
    x: str = "foo"  # Error PYI011 Only simple default values allowed for typed arguments
    + "bar",
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
  --> src/mdtest_snippet.pyi:97:14
   |
97 |       x: str = "foo"  # Error PYI011 Only simple default values allowed for typed arguments
   |  ______________^
98 | |     + "bar",
   | |___________^
help: Replace default value with `...`
   |
96 |     # snapshot: complex-default-for-annotated-parameter-in-stub
   -     x: str = "foo"  # Error PYI011 Only simple default values allowed for typed arguments
   -     + "bar",
97 +     x: str = ...,
98 | ) -> None: ...
   |
```

```pyi
def f18(
    # error: [complex-default-for-annotated-parameter-in-stub]
    x: str = b"foo"  # Error PYI011 Only simple default values allowed for typed arguments
    + b"bar",
) -> None: ...
```

```pyi
def f19(
    # error: [complex-default-for-annotated-parameter-in-stub]
    x: object = "foo"  # Error PYI011 Only simple default values allowed for typed arguments
    + 4,
) -> None: ...
```

```pyi
def f20(
    # snapshot: complex-default-for-annotated-parameter-in-stub
    x: int = 5
    + 5,  # Error PYI011 Only simple default values allowed for typed arguments
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
   --> src/mdtest_snippet.pyi:112:14
    |
112 |       x: int = 5
    |  ______________^
113 | |     + 5,  # Error PYI011 Only simple default values allowed for typed arguments
    | |_______^
help: Replace default value with `...`
    |
111 |     # snapshot: complex-default-for-annotated-parameter-in-stub
    -     x: int = 5
    -     + 5,  # Error PYI011 Only simple default values allowed for typed arguments
112 +     x: int = ...,  # Error PYI011 Only simple default values allowed for typed arguments
113 | ) -> None: ...
    |
```

```pyi
def f21(
    # error: [complex-default-for-annotated-parameter-in-stub]
    x: complex = 3j
    - 3j,  # Error PYI011 Only simple default values allowed for typed arguments
) -> None: ...
```

```pyi
def f22(
    # snapshot: complex-default-for-annotated-parameter-in-stub
    x: complex = -42.5j  # Error PYI011 Only simple default values allowed for typed arguments
    + 4.3j,
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
   --> src/mdtest_snippet.pyi:122:18
    |
122 |       x: complex = -42.5j  # Error PYI011 Only simple default values allowed for typed arguments
    |  __________________^
123 | |     + 4.3j,
    | |__________^
help: Replace default value with `...`
    |
121 |     # snapshot: complex-default-for-annotated-parameter-in-stub
    -     x: complex = -42.5j  # Error PYI011 Only simple default values allowed for typed arguments
    -     + 4.3j,
122 +     x: complex = ...,
123 | ) -> None: ...
    |
```

Literal numbers and recognized `math` and `sys` constants are accepted. Other names, aliases, and
compound constant expressions are not treated as simple defaults.

```pyi
def f23(
    x: bool = True,  # OK
) -> None: ...
```

```pyi
def f24(
    x: float = 3.14,  # OK
) -> None: ...
```

```pyi
def f25(
    x: float = -3.14,  # OK
) -> None: ...
```

```pyi
def f26(
    x: complex = -3.14j,  # OK
) -> None: ...
```

```pyi
def f27(
    x: complex = -3 - 3.14j,  # OK
) -> None: ...
```

```pyi
def f28(
    x: float = math.tau,  # OK
) -> None: ...
```

```pyi
def f29(
    x: float = math.inf,  # OK
) -> None: ...
```

```pyi
def f30(
    x: float = -math.inf,  # OK
) -> None: ...
```

```pyi
def f31(
    # snapshot: complex-default-for-annotated-parameter-in-stub
    x: float = inf,  # Error PYI011 Only simple default values allowed for typed arguments
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
   --> src/mdtest_snippet.pyi:151:16
    |
151 |     x: float = inf,  # Error PYI011 Only simple default values allowed for typed arguments
    |                ^^^
help: Replace default value with `...`
    |
150 |     # snapshot: complex-default-for-annotated-parameter-in-stub
    -     x: float = inf,  # Error PYI011 Only simple default values allowed for typed arguments
151 +     x: float = ...,  # Error PYI011 Only simple default values allowed for typed arguments
152 | ) -> None: ...
    |
```

```pyi
def f32(
    # error: 16 [complex-default-for-annotated-parameter-in-stub] "Only simple default values allowed for typed arguments"
    x: float = np.inf,  # Error PYI011 Only simple default values allowed for typed arguments
) -> None: ...
```

```pyi
def f33(
    x: float = math.nan,  # OK
) -> None: ...
```

```pyi
def f34(
    # snapshot: complex-default-for-annotated-parameter-in-stub
    x: float = -math.nan,  # Error PYI011 Only simple default values allowed for typed arguments
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
   --> src/mdtest_snippet.pyi:162:16
    |
162 |     x: float = -math.nan,  # Error PYI011 Only simple default values allowed for typed arguments
    |                ^^^^^^^^^
help: Replace default value with `...`
    |
161 |     # snapshot: complex-default-for-annotated-parameter-in-stub
    -     x: float = -math.nan,  # Error PYI011 Only simple default values allowed for typed arguments
162 +     x: float = ...,  # Error PYI011 Only simple default values allowed for typed arguments
163 | ) -> None: ...
    |
```

```pyi
def f35(
    # snapshot: complex-default-for-annotated-parameter-in-stub
    x: complex = math.inf  # Error PYI011 Only simple default values allowed for typed arguments
    + 1j,
) -> None: ...
```

```snapshot
error[PYI011]: Only simple default values allowed for typed arguments
   --> src/mdtest_snippet.pyi:166:18
    |
166 |       x: complex = math.inf  # Error PYI011 Only simple default values allowed for typed arguments
    |  __________________^
167 | |     + 1j,
    | |________^
help: Replace default value with `...`
    |
165 |     # snapshot: complex-default-for-annotated-parameter-in-stub
    -     x: complex = math.inf  # Error PYI011 Only simple default values allowed for typed arguments
    -     + 1j,
166 +     x: complex = ...,
167 | ) -> None: ...
    |
```

```pyi
def f36(
    *,
    x: str = sys.version,  # OK
) -> None: ...
```

```pyi
def f37(
    *,
    # error: [complex-default-for-annotated-parameter-in-stub]
    x: str = ""  # Error PYI011 Only simple default values allowed for typed arguments
    + "",
) -> None: ...
```
