# `os-path-commonprefix` (`RUF071`)

```toml
target-version = "py315"
lint.select = ["RUF071"]
```

## Path components and string prefixes

`os.path.commonprefix` compares characters rather than path components. Ruff offers an unsafe
replacement with `commonpath`.

```py
import os
import os.path
from os.path import commonprefix
from os import path

# snapshot: os-path-commonprefix
os.path.commonprefix(["/usr/lib", "/usr/local/lib"])
```

```snapshot
error[RUF071]: `os.path.commonprefix()` compares strings character-by-character
 --> src/mdtest_snippet.py:7:1
  |
7 | os.path.commonprefix(["/usr/lib", "/usr/local/lib"])
  | ^^^^^^^^^^^^^^^^^^^^
help: Use `os.path.commonpath()` to compare path components
  |
6 | # snapshot: os-path-commonprefix
  - os.path.commonprefix(["/usr/lib", "/usr/local/lib"])
7 + os.path.commonpath(["/usr/lib", "/usr/local/lib"])
  |
note: This is an unsafe fix and may change runtime behavior
```

A directly imported function is replaced with the qualified `os.path.commonpath` call.

```py
# snapshot: os-path-commonprefix
commonprefix(["/usr/lib", "/usr/local/lib"])
```

```snapshot
error[RUF071]: `os.path.commonprefix()` compares strings character-by-character
 --> src/mdtest_snippet.py:9:1
  |
9 | commonprefix(["/usr/lib", "/usr/local/lib"])
  | ^^^^^^^^^^^^
help: Use `os.path.commonpath()` to compare path components
  |
8 | # snapshot: os-path-commonprefix
  - commonprefix(["/usr/lib", "/usr/local/lib"])
9 + os.path.commonpath(["/usr/lib", "/usr/local/lib"])
  |
note: This is an unsafe fix and may change runtime behavior
```

An imported `path` module is handled in the same way.

```py
# snapshot: os-path-commonprefix
path.commonprefix(["/usr/lib", "/usr/local/lib"])
```

```snapshot
error[RUF071]: `os.path.commonprefix()` compares strings character-by-character
  --> src/mdtest_snippet.py:11:1
   |
11 | path.commonprefix(["/usr/lib", "/usr/local/lib"])
   | ^^^^^^^^^^^^^^^^^
help: Use `os.path.commonpath()` to compare path components
   |
10 | # snapshot: os-path-commonprefix
   - path.commonprefix(["/usr/lib", "/usr/local/lib"])
--------------------------------------------------------------------------------
11 | os.path.commonpath(["/usr/lib", "/usr/local/lib"])
12 + os.path.commonpath(["/usr/lib", "/usr/local/lib"])
13 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Calling `commonpath` or merely referring to `commonprefix` is accepted.

```py
os.path.commonpath(["/usr/lib", "/usr/local/lib"])

x = os.path.commonprefix
```

A user-defined function with the same name is not the standard-library function.

```py
def commonprefix(paths):
    return paths[0]


commonprefix(["/usr/lib", "/usr/local/lib"])
```
