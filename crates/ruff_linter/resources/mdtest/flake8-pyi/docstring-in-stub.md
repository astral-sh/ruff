# `docstring-in-stub` (`PYI021`)

```toml
target-version = "py315"
lint.select = ["PYI021"]
```

## Module and empty-body docstrings

Stub modules, functions, and classes omit docstrings. Removing a module docstring leaves its trailing
comment, while removing the only statement in a function or class replaces it with `...`.

```pyi
# snapshot: docstring-in-stub
"""foo"""  # ERROR PYI021
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:2:1
  |
2 | """foo"""  # ERROR PYI021
  | ^^^^^^^^^
help: Remove docstring
  |
1 | # snapshot: docstring-in-stub
  - """foo"""  # ERROR PYI021
2 +   # ERROR PYI021
3 | def foo():
  |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
def foo():
    # snapshot: docstring-in-stub
    """foo"""  # ERROR PYI021
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:5:5
  |
5 |     """foo"""  # ERROR PYI021
  |     ^^^^^^^^^
help: Remove docstring
  |
4 |     # snapshot: docstring-in-stub
  -     """foo"""  # ERROR PYI021
5 +     ...  # ERROR PYI021
6 | class Bar:
  |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
class Bar:
    # snapshot: docstring-in-stub
    """bar"""  # ERROR PYI021
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:8:5
  |
8 |     """bar"""  # ERROR PYI021
  |     ^^^^^^^^^
help: Remove docstring
  |
7 |     # snapshot: docstring-in-stub
  -     """bar"""  # ERROR PYI021
8 +     ...  # ERROR PYI021
9 | def bar():
  |
note: This is an unsafe fix and may change runtime behavior
```

A string expression after another statement is not a docstring.

```pyi
def bar():
    x = 1
    """foo"""  # OK, not a doc string
```

## Python source

Runtime modules, functions, and classes may have docstrings.

```py
"""foo"""  # OK, not in stub


def foo():
    """foo"""  # OK, doc strings are allowed in non-stubs


class Bar:
    """bar"""  # OK, doc strings are allowed in non-stubs


def bar():
    x = 1
    """foo"""  # OK, not a doc string
```

## Class docstring with a comment

Ruff reports docstrings in stub classes. Removing this docstring leaves its trailing comment in place;
Ruff marks the fix as unsafe.

```pyi
class Qux:
    """qux"""  # snapshot: docstring-in-stub

    def __init__(self) -> None: ...
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:2:5
  |
2 |     """qux"""  # snapshot: docstring-in-stub
  |     ^^^^^^^^^
help: Remove docstring
  |
1 | class Qux:
  -     """qux"""  # snapshot: docstring-in-stub
2 +       # snapshot: docstring-in-stub
3 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Placeholder isolation

A function body with a docstring followed by an ellipsis reports both rules. Each fix removes only
its own statement, preserving the comment on that line. String expressions inside `with` and `if`
blocks are not docstrings.

```toml
target-version = "py315"
lint.select = ["PYI021", "PIE790"]
```

```pyi
from contextlib import nullcontext

def check_isolation_level(mode: int) -> None:
    """Will report both, but only fix the first."""  # snapshot: docstring-in-stub # ERROR PYI021
    ...  # snapshot: unnecessary-placeholder # ERROR PIE790
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:4:5
  |
4 |     """Will report both, but only fix the first."""  # snapshot: docstring-in-stub # ERROR PYI021
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove docstring
  |
3 | def check_isolation_level(mode: int) -> None:
  -     """Will report both, but only fix the first."""  # snapshot: docstring-in-stub # ERROR PYI021
4 +       # snapshot: docstring-in-stub # ERROR PYI021
5 |     ...  # snapshot: unnecessary-placeholder # ERROR PIE790
  |
note: This is an unsafe fix and may change runtime behavior


error[PIE790]: Unnecessary `...` literal
 --> src/mdtest_snippet.pyi:5:5
  |
5 |     ...  # snapshot: unnecessary-placeholder # ERROR PIE790
  |     ^^^
help: Remove unnecessary `...`
  |
4 |     """Will report both, but only fix the first."""  # snapshot: docstring-in-stub # ERROR PYI021
  -     ...  # snapshot: unnecessary-placeholder # ERROR PIE790
5 +     # snapshot: unnecessary-placeholder # ERROR PIE790
6 | with nullcontext():
  |
```

```pyi
with nullcontext():
    """Should not report."""
    x = 0

if True:
    """Should not report."""
    y = 1
```
