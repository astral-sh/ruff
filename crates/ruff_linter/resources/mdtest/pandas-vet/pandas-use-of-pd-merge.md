# `pandas-use-of-pd-merge` (`PD015`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Merge calls

Calling `.merge` on a DataFrame is accepted. Calling `pd.merge` is reported.

```py
import pandas as pd

x = pd.DataFrame()
y = pd.DataFrame()
x.merge(y)
x.merge(y, "inner")
```

```py
# snapshot: pandas-use-of-pd-merge
pd.merge(x, y)
```

```snapshot
error[PD015]: Use `.merge` method instead of `pd.merge` function. They have equivalent functionality.
 --> src/mdtest_snippet.py:8:1
  |
8 | pd.merge(x, y)
  | ^^^^^^^^
```

## Other calls

A different `pd` function is not reported.

```py
pd.to_datetime(timestamp * 10**9).strftime("%Y-%m-%d %H:%M:%S.%f")
```
