# `regex-flag-alias` (`FURB167`)

```toml
target-version = "py315"
lint.select = ["FURB167"]
```

## Descriptive regular expression flags

A descriptive flag such as `re.IGNORECASE` is accepted. A one-letter alias is replaced safely with
the corresponding descriptive name.

```py
def func():
    import re

    # OK
    if re.search("^hello", "hello world", re.IGNORECASE):
        pass
```

```py
def func():
    import re

    # snapshot: regex-flag-alias
    if re.search("^hello", "hello world", re.I):
        pass
```

```snapshot
error[FURB167]: Use of regular expression alias `re.I`
  --> src/mdtest_snippet.py:11:43
   |
11 |     if re.search("^hello", "hello world", re.I):
   |                                           ^^^^
help: Replace with `re.IGNORECASE`
   |
10 |     # snapshot: regex-flag-alias
   -     if re.search("^hello", "hello world", re.I):
11 +     if re.search("^hello", "hello world", re.IGNORECASE):
12 |         pass
   |
```

When the alias was imported directly, the fix adds a module import and qualifies the replacement.

```py
def func():
    from re import search, I

    # snapshot: regex-flag-alias
    if search("^hello", "hello world", I):
        pass
```

```snapshot
error[FURB167]: Use of regular expression alias `re.I`
  --> src/mdtest_snippet.py:17:40
   |
17 |     if search("^hello", "hello world", I):
   |                                        ^
help: Replace with `re.IGNORECASE`
   |
1  + import re
2  | def func():
--------------------------------------------------------------------------------
17 |     # snapshot: regex-flag-alias
   -     if search("^hello", "hello world", I):
18 +     if search("^hello", "hello world", re.IGNORECASE):
19 |         pass
   |
```
