# Suppression directives

## Inline code separators

```toml
target-version = "py315"
lint.select = ["E741", "F841"]
```

A `noqa` directive accepts comma-separated or whitespace-separated rule codes, including spaces
around a comma.

```py
def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741, F841


def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741,F841


def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741 F841


def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741 , F841
```

A period does not separate two rule codes, so neither diagnostic is suppressed.

```py
def f():
    # Neither of these are ignored and warning is
    # logged to user
    # snapshot: ambiguous-variable-name
    # snapshot: unused-variable
    I = 1  # noqa: E741.F841
```

```snapshot
error[E741]: Ambiguous variable name: `I`
  --> src/mdtest_snippet.py:24:5
   |
24 |     I = 1  # noqa: E741.F841
   |     ^


error[F841]: Local variable `I` is assigned to but never used
  --> src/mdtest_snippet.py:24:5
   |
24 |     I = 1  # noqa: E741.F841
   |     ^
help: Remove assignment to unused variable `I`
   |
23 |     # snapshot: unused-variable
   -     I = 1  # noqa: E741.F841
24 +     pass  # noqa: E741.F841
   |
note: This is an unsafe fix and may change runtime behavior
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
