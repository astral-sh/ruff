# `compare-to-empty-string` (`PLC1901`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLC1901"]
```

## Truthiness comparisons

Comparisons with an empty string can use truthiness; Ruff reports both comparison orders and distinguishes positive from negated comparisons.

```py
x = "a string"
y = "another string"
z = ""


def errors():
    # snapshot: compare-to-empty-string
    # snapshot: compare-to-empty-string
    if x is "" or x == "":
        print("x is an empty string")

    # snapshot: compare-to-empty-string
    # snapshot: compare-to-empty-string
    if y is not "" or y != "":
        print("y is not an empty string")

    # snapshot: compare-to-empty-string
    if "" != z:
        print("z is an empty string")
```

```snapshot
error[PLC1901]: `x is ""` can be simplified to `not x` as an empty string is falsey
 --> src/mdtest_snippet.py:9:13
  |
9 |     if x is "" or x == "":
  |             ^^


error[PLC1901]: `x == ""` can be simplified to `not x` as an empty string is falsey
 --> src/mdtest_snippet.py:9:24
  |
9 |     if x is "" or x == "":
  |                        ^^


error[PLC1901]: `y is not ""` can be simplified to `y` as an empty string is falsey
  --> src/mdtest_snippet.py:14:17
   |
14 |     if y is not "" or y != "":
   |                 ^^


error[PLC1901]: `y != ""` can be simplified to `y` as an empty string is falsey
  --> src/mdtest_snippet.py:14:28
   |
14 |     if y is not "" or y != "":
   |                            ^^


error[PLC1901]: `"" != z` can be simplified to `z` as an empty string is falsey
  --> src/mdtest_snippet.py:18:8
   |
18 |     if "" != z:
   |        ^^
```

Truthiness tests and comparisons used as subscription indices are accepted.

```py
def ok():
    if x and not y:
        print("x is not an empty string, but y is an empty string")


data.loc[data["a"] != ""]
data.loc[data["a"] != "", :]
```
