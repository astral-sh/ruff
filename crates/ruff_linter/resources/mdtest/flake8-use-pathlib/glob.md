# `glob` (`PTH207`)

```toml
target-version = "py315"
lint.select = ["PTH207"]
```

## Glob calls

`glob.glob` is reported in favor of the corresponding `Path` method.

```py
import os

import glob

from glob import glob as search

extensions_dir = "./extensions"

# snapshot: glob
glob.glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"))
```

```snapshot
error[PTH207]: Replace `glob` with `Path.glob` or `Path.rglob`
  --> src/mdtest_snippet.py:10:1
   |
10 | glob.glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"))
   | ^^^^^^^^^
help: Replace with `Path(...).glob(...)`
   |
5  | from glob import glob as search
6  + import pathlib
7  |
8  | extensions_dir = "./extensions"
9  |
10 | # snapshot: glob
   - glob.glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"))
11 + pathlib.Path().glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"))
12 | # snapshot: glob
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

The iterator form has its own diagnostic message.

```py
# snapshot: glob
list(glob.iglob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp")))
```

```snapshot
error[PTH207]: Replace `iglob` with `Path.glob` or `Path.rglob`
  --> src/mdtest_snippet.py:12:6
   |
12 | list(glob.iglob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp")))
   |      ^^^^^^^^^^
help: Replace with `Path(...).glob(...)`
   |
5  | from glob import glob as search
6  + import pathlib
7  |
--------------------------------------------------------------------------------
12 | # snapshot: glob
   - list(glob.iglob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp")))
13 + list(pathlib.Path().glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp")))
14 | # snapshot: glob
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

An imported alias is recognized.

```py
# snapshot: glob
search("*.png")
```

```snapshot
error[PTH207]: Replace `glob` with `Path.glob` or `Path.rglob`
  --> src/mdtest_snippet.py:14:1
   |
14 | search("*.png")
   | ^^^^^^
help: Replace with `Path(...).glob(...)`
   |
5  | from glob import glob as search
6  + import pathlib
7  |
--------------------------------------------------------------------------------
14 | # snapshot: glob
   - search("*.png")
15 + pathlib.Path().glob("*.png")
16 | glob.glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"), dir_fd=1)
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

A nondefault `dir_fd` has no equivalent in the suggested `Path` API, so those calls are accepted.

```py
glob.glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"), dir_fd=1)

list(glob.iglob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"), dir_fd=1))
```

When `Path` has already been imported and `root_dir` is provided, the suggestion reuses `Path` and passes `root_dir`.

```py
from pathlib import Path

# snapshot: glob
glob.glob("*.png", root_dir=extensions_dir)
```

```snapshot
error[PTH207]: Replace `glob` with `Path.glob` or `Path.rglob`
  --> src/mdtest_snippet.py:21:1
   |
21 | glob.glob("*.png", root_dir=extensions_dir)
   | ^^^^^^^^^
help: Replace with `Path(...).glob(...)`
   |
20 | # snapshot: glob
   - glob.glob("*.png", root_dir=extensions_dir)
21 + Path(extensions_dir).glob("*.png")
22 | # snapshot: glob
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

Calls with non-default `recursive` or `include_hidden` are reported without a fix suggestion.

```py
# snapshot: glob
glob.glob("*.png", recursive=True)

# snapshot: glob
glob.glob("*.png", include_hidden=True)
```

```snapshot
error[PTH207]: Replace `glob` with `Path.glob` or `Path.rglob`
  --> src/mdtest_snippet.py:23:1
   |
23 | glob.glob("*.png", recursive=True)
   | ^^^^^^^^^
help: Replace with `Path(...).glob(...)`

error[PTH207]: Replace `glob` with `Path.glob` or `Path.rglob`
  --> src/mdtest_snippet.py:26:1
   |
26 | glob.glob("*.png", include_hidden=True)
   | ^^^^^^^^^
help: Replace with `Path(...).glob(...)`
```
