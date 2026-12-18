# `pandas-use-of-dot-read-table` (`PD012`)

```toml
target-version = "py315"
lint.select = ["PD012"]
```

## Comma-separated input

A Pandas `read_table` call with `sep=","` is reported; `read_csv` expresses that separator directly.

```py
import pandas as pd

# snapshot: pandas-use-of-dot-read-table
df = pd.read_table("data.csv", sep=",")
# error: 6 [pandas-use-of-dot-read-table] "Use `.read_csv` instead of `.read_table` to read CSV files"
df = pd.read_table("data.csv", sep=",", header=0)
```

```snapshot
error[PD012]: Use `.read_csv` instead of `.read_table` to read CSV files
 --> src/mdtest_snippet.py:4:6
  |
4 | df = pd.read_table("data.csv", sep=",")
  |      ^^^^^^^^^^^^^
```

The filename may also come from a variable, with or without additional keyword arguments.

```py
filename = "data.csv"
# error: 6 [pandas-use-of-dot-read-table] "Use `.read_csv` instead of `.read_table` to read CSV files"
df = pd.read_table(filename, sep=",")
# error: 6 [pandas-use-of-dot-read-table] "Use `.read_csv` instead of `.read_table` to read CSV files"
df = pd.read_table(filename, sep=",", header=0)
```

Other separators, default tab-separated input, `read_csv`, and calls not resolved to Pandas `read_table` are accepted.

```py
df = pd.read_csv("data.csv")
df = pd.read_table("data.tsv")
df = pd.read_table("data.tsv", sep="\t")
df = pd.read_table("data.tsv", sep=",,")
df = pd.read_table("data.tsv", sep=", ")
df = pd.read_table("data.tsv", sep=" ,")
df = pd.read_table("data.tsv", sep=" , ")
not_pd.read_table("data.csv", sep=",")
data = read_table("data.csv", sep=",")
data = read_table
```
