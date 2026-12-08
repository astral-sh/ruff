# `pandas-use-of-dot-not-null` (`PD004`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Non-null checks

Use `notna` instead of its equivalent `notnull` alias.

```py
import pandas as pd

not_nas = pd.notna(val)
```

```py
# snapshot: pandas-use-of-dot-not-null
not_nulls = pd.notnull(val)
```

```snapshot
error[PD004]: `.notna` is preferred to `.notnull`; functionality is equivalent
 --> src/mdtest_snippet.py:5:13
  |
5 | not_nulls = pd.notnull(val)
  |             ^^^^^^^^^^
```
