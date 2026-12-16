# `pandas-use-of-inplace-argument` (`PD002`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Pandas calls

Pandas operations with `inplace=True` are reported. Ruff offers an unsafe fix that assigns the result back to the receiver; `inplace=False` is accepted.

```py
import pandas as pd

x = pd.DataFrame()
x.drop(["a"], axis=1, inplace=False)
```

```py
# snapshot: pandas-use-of-inplace-argument
x.drop(["a"], axis=1, inplace=True)
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
 --> src/mdtest_snippet.py:6:23
  |
6 | x.drop(["a"], axis=1, inplace=True)
  |                       ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
  |
5 | # snapshot: pandas-use-of-inplace-argument
  - x.drop(["a"], axis=1, inplace=True)
6 + x = x.drop(["a"], axis=1)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Other receivers

The rule does not report a Polars operation or a call with no recognizable Pandas import.

```py
import polars as pl

x = pl.DataFrame()
x.drop(["a"], inplace=True)
```

## Without a Pandas import

```py
x = DataFrame()
x.drop(["a"], inplace=True)
```

## Assignments and fixes

```toml
target-version = "py315"
lint.select = ["PD002"]
```

The fix uses the original receiver as the assignment target, including an attribute or subscript.

```py
import pandas as pd

x = pd.DataFrame()

# error: [pandas-use-of-inplace-argument]
x.drop(["a"], axis=1, inplace=True)
```

```py
# snapshot: pandas-use-of-inplace-argument
x.y.drop(["a"], axis=1, inplace=True)
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
 --> src/mdtest_snippet.py:8:25
  |
8 | x.y.drop(["a"], axis=1, inplace=True)
  |                         ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
  |
7 | # snapshot: pandas-use-of-inplace-argument
  - x.y.drop(["a"], axis=1, inplace=True)
8 + x.y = x.y.drop(["a"], axis=1)
9 | # snapshot: pandas-use-of-inplace-argument
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: pandas-use-of-inplace-argument
x["y"].drop(["a"], axis=1, inplace=True)
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
  --> src/mdtest_snippet.py:10:28
   |
10 | x["y"].drop(["a"], axis=1, inplace=True)
   |                            ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
   |
9  | # snapshot: pandas-use-of-inplace-argument
   - x["y"].drop(["a"], axis=1, inplace=True)
10 + x["y"] = x["y"].drop(["a"], axis=1)
11 | # snapshot: pandas-use-of-inplace-argument
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff offers the unsafe rewrite when `**kwargs` precedes `inplace=True`, and withholds it when the expansion follows. Supplying `inplace` twice raises `TypeError`.

```py
# snapshot: pandas-use-of-inplace-argument
x.drop(["a"], axis=1, **kwargs, inplace=True)
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
  --> src/mdtest_snippet.py:12:33
   |
12 | x.drop(["a"], axis=1, **kwargs, inplace=True)
   |                                 ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
   |
11 | # snapshot: pandas-use-of-inplace-argument
   - x.drop(["a"], axis=1, **kwargs, inplace=True)
12 + x = x.drop(["a"], axis=1, **kwargs)
13 | # snapshot: pandas-use-of-inplace-argument
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: pandas-use-of-inplace-argument
x.drop(["a"], axis=1, inplace=True, **kwargs)
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
  --> src/mdtest_snippet.py:14:23
   |
14 | x.drop(["a"], axis=1, inplace=True, **kwargs)
   |                       ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
```

A call inside another expression cannot be rewritten as an assignment. This also applies inside a lambda.

```py
# snapshot: pandas-use-of-inplace-argument
f(x.drop(["a"], axis=1, inplace=True))
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
  --> src/mdtest_snippet.py:16:25
   |
16 | f(x.drop(["a"], axis=1, inplace=True))
   |                         ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
```

```py
# snapshot: pandas-use-of-inplace-argument
x.apply(lambda x: x.sort_values("a", inplace=True))
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
  --> src/mdtest_snippet.py:18:38
   |
18 | x.apply(lambda x: x.sort_values("a", inplace=True))
   |                                      ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
```

Parentheses around an expression statement are preserved in the assignment.

<!-- fmt:off -->

```py
# snapshot: pandas-use-of-inplace-argument
(x.drop(["a"], axis=1, inplace=True))
```

```snapshot
error[PD002]: `inplace=True` should be avoided; it has inconsistent behavior
  --> src/mdtest_snippet.py:20:24
   |
20 | (x.drop(["a"], axis=1, inplace=True))
   |                        ^^^^^^^^^^^^
help: Assign to variable; remove `inplace` arg
   |
19 | # snapshot: pandas-use-of-inplace-argument
   - (x.drop(["a"], axis=1, inplace=True))
20 + x = (x.drop(["a"], axis=1))
21 | import torch
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A recognized non-Pandas import and a method that does not accept `inplace` are ignored.

```py
import torch

torch.m.ReLU(inplace=True)  # safe because this isn't a pandas call

# This method does not exist in pandas, so ignore it.
x.rotate_z(45, inplace=True)
```
