# `os-sep-split` (`PTH206`)

```toml
target-version = "py315"
lint.select = ["PTH206"]
```

## Splitting on a path separator

Splitting a string on `os.sep` is reported. `Path.parts` provides path components.

```py
import os

from os import sep

file_name = "foo/bar"

# snapshot: os-sep-split
"foo/bar/".split(os.sep)
```

```snapshot
error[PTH206]: Replace `.split(os.sep)` with `Path.parts`
 --> src/mdtest_snippet.py:8:12
  |
8 | "foo/bar/".split(os.sep)
  |            ^^^^^
```

Keyword arguments, indexing and slicing do not change the check.

```py
# error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"foo/bar/".split(sep=os.sep)

# error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"foo/bar/".split(os.sep)[-1]

# error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"foo/bar/".split(os.sep)[-2]

# error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"foo/bar/".split(os.sep)[-2:]
```

An imported separator and more complex path expressions are recognized too.

```py
# error: 13 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"fizz/buzz".split(sep)

# error: 13 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"fizz/buzz".split(sep)[-1]

# error: 47 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
os.path.splitext("path/to/hello_world.py")[0].split(os.sep)[-1]

# error: 11 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
file_name.split(os.sep)

# error: 30 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
(os.path.abspath(file_name)).split(os.sep)
```

Other separators and calls specifying a maximum number of splits are accepted.

```py
"foo/bar/".split("/")

"foo/bar/".split(os.sep, 1)

"foo/bar/".split(1, sep=os.sep)
```
