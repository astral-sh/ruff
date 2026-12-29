# `shallow-copy-environ` (`PLW1507`)

```toml
target-version = "py315"
lint.select = ["PLW1507"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Copying the environment

Ruff reports `copy.copy(os.environ)` and offers the unsafe replacement `os.environ.copy()`.

```py
import copy
import os

# snapshot: shallow-copy-environ
copied_env = copy.copy(os.environ)  # [shallow-copy-environ]
```

```snapshot
error[PLW1507]: Shallow copy of `os.environ` via `copy.copy(os.environ)`
 --> src/mdtest_snippet.py:5:14
  |
5 | copied_env = copy.copy(os.environ)  # [shallow-copy-environ]
  |              ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `os.environ.copy()`
  |
4 | # snapshot: shallow-copy-environ
  - copied_env = copy.copy(os.environ)  # [shallow-copy-environ]
5 + copied_env = os.environ.copy()  # [shallow-copy-environ]
6 | os.environ["X"] = "0"
  |
note: This is an unsafe fix and may change runtime behavior
```

The replacement can change behavior: a shallow copy shares the original environment backing store, while `os.environ.copy()` returns an independent dictionary ([#16274](https://github.com/astral-sh/ruff/issues/16274)).

```py
os.environ["X"] = "0"
# snapshot: shallow-copy-environ
env = copy.copy(os.environ)
os.environ["X"] = "1"
```

```snapshot
error[PLW1507]: Shallow copy of `os.environ` via `copy.copy(os.environ)`
 --> src/mdtest_snippet.py:8:7
  |
8 | env = copy.copy(os.environ)
  |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `os.environ.copy()`
  |
7 | # snapshot: shallow-copy-environ
  - env = copy.copy(os.environ)
8 + env = os.environ.copy()
9 | os.environ["X"] = "1"
  |
note: This is an unsafe fix and may change runtime behavior
```
