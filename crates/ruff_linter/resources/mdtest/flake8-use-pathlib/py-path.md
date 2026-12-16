# `py-path` (`PTH124`)

```toml
target-version = "py315"
lint.select = ["PTH124"]
```

## Qualified access

Using `py.path.local` is reported because `py.path` is in maintenance mode.

```py
import py

# snapshot: py-path
p = py.path.local("../foo")
```

```snapshot
error[PTH124]: `py.path` is in maintenance mode, use `pathlib` instead
 --> src/mdtest_snippet.py:4:5
  |
4 | p = py.path.local("../foo")
  |     ^^^^^^^^^^^^^
```

## Imported alias

The same check recognizes an imported alias.

```py
from py.path import local as path

# snapshot: py-path
p = path("/foo")
```

```snapshot
error[PTH124]: `py.path` is in maintenance mode, use `pathlib` instead
 --> src/mdtest_snippet.py:4:5
  |
4 | p = path("/foo")
  |     ^^^^
```
