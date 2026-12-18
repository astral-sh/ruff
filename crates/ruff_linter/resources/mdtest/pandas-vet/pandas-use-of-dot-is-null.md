# `pandas-use-of-dot-is-null` (`PD003`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Null checks

Use `isna` instead of its equivalent `isnull` alias. Other calls are accepted.

```py
import pandas as pd

nas = pd.isna(val)
```

```py
# snapshot: pandas-use-of-dot-is-null
nulls = pd.isnull(val)
```

```snapshot
error[PD003]: `.isna` is preferred to `.isnull`; functionality is equivalent
 --> src/mdtest_snippet.py:5:9
  |
5 | nulls = pd.isnull(val)
  |         ^^^^^^^^^
```

```py
print("bah humbug")
```
