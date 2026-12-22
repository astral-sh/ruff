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
help: Replace with `Path(...).parts`
   |
3  | from os import sep
4  + import pathlib
5  |
6  | file_name = "foo/bar"
7  |
8  | # snapshot: os-sep-split
   - "foo/bar/".split(os.sep)
9  + pathlib.Path("foo/bar/").parts
10 | # error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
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

When `Path` has already been imported, the suggestion reuses it.

```py
from pathlib import Path

# snapshot: os-sep-split
file_name.split(os.sep)

# snapshot: os-sep-split
(os.path.abspath(file_name)).split(os.sep)
```

```snapshot
error[PTH206]: Replace `.split(os.sep)` with `Path.parts`
  --> src/mdtest_snippet.py:42:11
   |
42 | file_name.split(os.sep)
   |           ^^^^^
help: Replace with `Path(...).parts`
   |
41 | # snapshot: os-sep-split
   - file_name.split(os.sep)
42 + Path(file_name).parts
43 |
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

error[PTH206]: Replace `.split(os.sep)` with `Path.parts`
  --> src/mdtest_snippet.py:45:30
   |
45 | (os.path.abspath(file_name)).split(os.sep)
   |                              ^^^^^
help: Replace with `Path(...).parts`
   |
44 | # snapshot: os-sep-split
   - (os.path.abspath(file_name)).split(os.sep)
45 + Path(os.path.abspath(file_name)).parts
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```
