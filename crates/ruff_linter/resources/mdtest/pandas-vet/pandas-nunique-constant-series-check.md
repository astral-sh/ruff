# `pandas-nunique-constant-series-check` (`PD101`)

```toml
target-version = "py315"
lint.select = ["PD101"]
```

## Checking whether a Series is constant

Comparing `Series.nunique()` with one scans the whole Series even though a constant check can stop after finding two different values. The check also applies when `dropna` is specified.

```py
import pandas as pd


data = pd.Series(range(1000))

# snapshot: pandas-nunique-constant-series-check
data.nunique() <= 1
# snapshot: pandas-nunique-constant-series-check
data.nunique(dropna=True) <= 1
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique(dropna=False) <= 1
```

```snapshot
error[PD101]: Using `series.nunique()` for checking that a series is constant is inefficient
 --> src/mdtest_snippet.py:7:1
  |
7 | data.nunique() <= 1
  | ^^^^^^^^^^^^^^^^^^^


error[PD101]: Using `series.nunique()` for checking that a series is constant is inefficient
 --> src/mdtest_snippet.py:9:1
  |
9 | data.nunique(dropna=True) <= 1
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Equality, inequality, and greater-than comparisons with one are reported as well.

```py
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique() == 1
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique(dropna=True) == 1
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique(dropna=False) == 1
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique() != 1
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique(dropna=True) != 1
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique(dropna=False) != 1
# error: 1 [pandas-nunique-constant-series-check] "Using `series.nunique()` for checking that a series is constant is inefficient"
data.nunique() > 1
```

The Series can be filtered or have null values removed before calling `nunique`.

```py
# snapshot: pandas-nunique-constant-series-check
data.dropna().nunique() == 1
# snapshot: pandas-nunique-constant-series-check
data[data.notnull()].nunique() == 1
```

```snapshot
error[PD101]: Using `series.nunique()` for checking that a series is constant is inefficient
  --> src/mdtest_snippet.py:27:1
   |
27 | data.dropna().nunique() == 1
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PD101]: Using `series.nunique()` for checking that a series is constant is inefficient
  --> src/mdtest_snippet.py:29:1
   |
29 | data[data.notnull()].nunique() == 1
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Comparisons that test emptiness or another count, a different method, and a non-Series receiver are accepted.

```py
data.nunique() == 0  # empty
data.nunique() >= 1  # not-empty
data.nunique() < 1  # empty
data.nunique() == 2  # not constant
data.unique() == 1  # not `nunique`

{"hello": "world"}.nunique() == 1  # no pd.Series
```
