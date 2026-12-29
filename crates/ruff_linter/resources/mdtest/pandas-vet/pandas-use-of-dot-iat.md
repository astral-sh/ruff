# `pandas-use-of-dot-iat` (`PD009`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Integer indexing

Use `.iloc` instead of `.iat` when indexing a DataFrame.

```py
import pandas as pd

x = pd.DataFrame()
index = x.iloc[:, 1:3]
```

```py
# snapshot: pandas-use-of-dot-iat
index = x.iat[:, 1:3]
```

```snapshot
error[PD009]: Use `.iloc` instead of `.iat`. If speed is important, use NumPy.
 --> src/mdtest_snippet.py:6:9
  |
6 | index = x.iat[:, 1:3]
  |         ^^^^^^^^^^^^^
```
