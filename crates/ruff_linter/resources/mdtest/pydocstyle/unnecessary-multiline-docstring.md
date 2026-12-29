# `unnecessary-multiline-docstring` (`D200`)

```toml
target-version = "py315"
lint.select = ["D200"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Trailing backslashes

A one-line rewrite is withheld when an odd number of backslashes would escape the closing quotes.

```py
def func():
    # snapshot: unnecessary-multiline-docstring
    """\
    """
```

```snapshot
error[D200]: One-line docstring should fit on one line
 --> src/mdtest_snippet.py:3:5
  |
3 | /     """\
4 | |     """
  | |_______^
help: Reformat to one line
```

```py
def func():
    # error: [unnecessary-multiline-docstring] "One-line docstring should fit on one line"
    """\ \
    """
```

An even number of backslashes allows the one-line rewrite while preserving the escape spelling.

```py
def func():
    # snapshot: unnecessary-multiline-docstring
    """\\
    """
```

```snapshot
error[D200]: One-line docstring should fit on one line
  --> src/mdtest_snippet.py:11:5
   |
11 | /     """\\
12 | |     """
   | |_______^
help: Reformat to one line
   |
10 |     # snapshot: unnecessary-multiline-docstring
   -     """\\
   -     """
11 +     """\\"""
   |
note: This is an unsafe fix and may change runtime behavior
```
