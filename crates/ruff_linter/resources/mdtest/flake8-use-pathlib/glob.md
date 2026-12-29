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
```

A nondefault `dir_fd` has no equivalent in the suggested `Path` API, so those calls are accepted.

```py
glob.glob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"), dir_fd=1)

list(glob.iglob(os.path.join(extensions_dir, "ops", "autograd", "*.cpp"), dir_fd=1))
```
