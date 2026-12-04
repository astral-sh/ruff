# `pandas-use-of-dot-ix` (`PD007`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Explicit indexers

The deprecated `.ix` indexer is reported. `.loc` and `.iloc` are accepted.

```py
import pandas as pd

x = pd.DataFrame()
new_x = x.loc["d":, "A":"C"]
new_x = x.iloc[[1, 3, 5], [1, 3]]
```

```py
# snapshot: pandas-use-of-dot-ix
y = x.ix[[0, 2], "A"]
```

```snapshot
error[PD007]: `.ix` is deprecated; use more explicit `.loc` or `.iloc`
 --> src/mdtest_snippet.py:7:5
  |
7 | y = x.ix[[0, 2], "A"]
  |     ^^^^^^^^^^^^^^^^^
```
