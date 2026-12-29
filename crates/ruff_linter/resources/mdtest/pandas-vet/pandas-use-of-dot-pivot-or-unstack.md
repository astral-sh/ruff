# `pandas-use-of-dot-pivot-or-unstack` (`PD010`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Pivot operations

`pivot_table` is accepted; the less flexible `pivot` call is reported.

```py
import pandas as pd

x = pd.DataFrame()
table = x.pivot_table(
    x, values="D", index=["A", "B"], columns=["C"], aggfunc=np.sum, fill_value=0
)
```

```py
# snapshot: pandas-use-of-dot-pivot-or-unstack
table = pd.pivot(x, index="foo", columns="bar", values="baz")
```

```snapshot
error[PD010]: `.pivot_table` is preferred to `.pivot` or `.unstack`; provides same functionality
 --> src/mdtest_snippet.py:8:9
  |
8 | table = pd.pivot(x, index="foo", columns="bar", values="baz")
  |         ^^^^^^^^
```
