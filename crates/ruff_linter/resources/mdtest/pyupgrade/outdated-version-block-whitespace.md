# `outdated-version-block` (`UP036`) fix whitespace

```toml
target-version = "py315"
lint.select = ["UP036"]
```

## Removing an obsolete `elif`

Removing an obsolete nested `elif` leaves the branch indentation on the resulting blank line, both at the end of the enclosing block and before a following statement.

```py
import sys

if True:
    if foo:
        print()
    # snapshot: outdated-version-block
    elif sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]

if True:
    if foo:
        print()
    # snapshot: outdated-version-block
    elif sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]

    pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:7:10
  |
7 |     elif sys.version_info < (3, 3):
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
6 |     # snapshot: outdated-version-block
  -     elif sys.version_info < (3, 3):
  -         cmd = [sys.executable, "-m", "test.regrtest"]
7 +     
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:14:10
   |
14 |     elif sys.version_info < (3, 3):
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
13 |     # snapshot: outdated-version-block
   -     elif sys.version_info < (3, 3):
   -         cmd = [sys.executable, "-m", "test.regrtest"]
14 +     
15 |
   |
note: This is an unsafe fix and may change runtime behavior
```
