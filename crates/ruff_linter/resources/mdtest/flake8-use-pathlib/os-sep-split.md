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

The following forms still use the `Path.parts` diagnostic.

```py
# error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"foo/bar/".split(sep=os.sep)

# error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"foo/bar/".split(os.sep)[-2]

# error: 12 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"foo/bar/".split(os.sep)[-2:]

# error: [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
file_name.split(os.sep)[-1] = "baz"
```

An imported separator and more complex path expressions are recognized too.

```py
# error: 13 [os-sep-split] "Replace `.split(os.sep)` with `Path.parts`"
"fizz/buzz".split(sep)

# error: 13 [os-sep-split] "Replace `.split(os.sep)[-1]` with `Path.name`"
"fizz/buzz".split(sep)[-1]

# error: 47 [os-sep-split] "Replace `.split(os.sep)[-1]` with `Path.name`"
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

## Taking the last component

The `Path.name` suggestion requires manual review because a trailing separator can change the result.

```py
import os

# snapshot: os-sep-split
"foo/bar/".split(os.sep)[-1]
```

```snapshot
error[PTH206]: Replace `.split(os.sep)[-1]` with `Path.name`
 --> src/mdtest_snippet.py:4:12
  |
4 | "foo/bar/".split(os.sep)[-1]
  |            ^^^^^
help: Replace with `Path(...).name`
  |
1 | import os
2 + import pathlib
3 |
4 | # snapshot: os-sep-split
  - "foo/bar/".split(os.sep)[-1]
5 + pathlib.Path("foo/bar/").name
6 | # snapshot: os-sep-split
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

If the lookup contains a comment, Ruff reports the diagnostic without an edit.

```py
# snapshot: os-sep-split
"foo/bar".split(
    os.sep,  # Match the host's path format.
)[-1]
```

```snapshot
error[PTH206]: Replace `.split(os.sep)[-1]` with `Path.name`
 --> src/mdtest_snippet.py:6:11
  |
6 | "foo/bar".split(
  |           ^^^^^
help: Replace with `Path(...).name`
```

## Quoted annotations

Quoted annotations keep the `Path.parts` diagnostic.

```py
import os

x: "long_path_variable" ".split(os.sep)[-1]"  # error: [os-sep-split] "Path.parts"
```
