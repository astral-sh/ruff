# `noqa` comments

## File-level Flake8 directive

A file-level `flake8: noqa` suppresses both an unused import and an unused local variable.

```toml
target-version = "py315"
lint.select = ["F401", "F841"]
```

```py
# flake8: noqa

import os


def f():
    x = 1
```

## File-level Ruff directive

A file-level `ruff: noqa` suppresses both unused imports (`F401`) and unused local variables
(`F841`).

```toml
target-version = "py315"
lint.select = ["F401", "F841"]
```

```py
# ruff: noqa

import os


def f():
    x = 1
```

## File-level code selection

```toml
target-version = "py315"
lint.select = ["F401", "F841"]
```

A file-level directive suppresses the selected unused-import diagnostics while leaving the unused
local variable visible.

```py
# ruff: noqa: F401

import os
import foo


def f():
    # snapshot: unused-variable
    x = 1
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:9:5
  |
9 |     x = 1
  |     ^
help: Remove assignment to unused variable `x`
  |
8 |     # snapshot: unused-variable
  -     x = 1
9 +     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

## A trailing comment is not a file-wide directive

A `# ruff: noqa` following a statement does not suppress diagnostics elsewhere in the file or on
that statement. Ruff still offers the safe import deletion and unsafe unused-variable fix.

```toml
target-version = "py315"
lint.select = ["F401", "F841"]
```

```py
# snapshot: unused-import
import os  # ruff: noqa: F401


def f():
    # snapshot: unused-variable
    x = 1
```

```snapshot
error[F401]: `os` imported but unused
 --> src/mdtest_snippet.py:2:8
  |
2 | import os  # ruff: noqa: F401
  |        ^^
help: Remove unused import: `os`
  |
1 | # snapshot: unused-import
  - import os  # ruff: noqa: F401
2 |
  |


error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:7:5
  |
7 |     x = 1
  |     ^
help: Remove assignment to unused variable `x`
  |
6 |     # snapshot: unused-variable
  -     x = 1
7 +     pass
  |
note: This is an unsafe fix and may change runtime behavior
```
