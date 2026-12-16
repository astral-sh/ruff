# `unnecessary-builtin-import` (`UP029`)

```toml
target-version = "py315"
lint.select = ["UP029"]
```

## Imports of builtin names

Ruff reports selected unnecessary Python 2 compatibility imports. The unsafe fixes remove the
reported imports or names while preserving any others.

```py
# snapshot: unnecessary-builtin-import
from builtins import *
```

```snapshot
error[UP029]: Unnecessary builtin import: `*`
 --> src/mdtest_snippet.py:2:1
  |
2 | from builtins import *
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary builtin import
  |
1 | # snapshot: unnecessary-builtin-import
  - from builtins import *
2 | # snapshot: unnecessary-builtin-import
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-builtin-import
from builtins import ascii, bytes, compile
```

```snapshot
error[UP029]: Unnecessary builtin imports: `ascii`, `bytes`
 --> src/mdtest_snippet.py:4:1
  |
4 | from builtins import ascii, bytes, compile
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary builtin import
  |
3 | # snapshot: unnecessary-builtin-import
  - from builtins import ascii, bytes, compile
4 + from builtins import compile
5 | from builtins import str as _str
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
from builtins import str as _str

# snapshot: unnecessary-builtin-import
from six.moves import filter, zip, zip_longest
```

```snapshot
error[UP029]: Unnecessary builtin imports: `filter`, `zip`
 --> src/mdtest_snippet.py:8:1
  |
8 | from six.moves import filter, zip, zip_longest
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary builtin import
  |
7 | # snapshot: unnecessary-builtin-import
  - from six.moves import filter, zip, zip_longest
8 + from six.moves import zip_longest
9 | # snapshot: unnecessary-builtin-import
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-builtin-import
from io import open
```

```snapshot
error[UP029]: Unnecessary builtin import: `open`
  --> src/mdtest_snippet.py:10:1
   |
10 | from io import open
   | ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary builtin import
   |
9  | # snapshot: unnecessary-builtin-import
   - from io import open
10 | import io
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
import io
import six
import six.moves
import builtins
```

## Relative imports

Imports from relative modules with builtin-like names are not reported.

```py
from .builtins import next
from ..builtins import str
from ...builtins import int
from .builtins import next as _next
```

## Shadowed names

An import from `builtins` is needed when a local function or an import has already shadowed the
builtin name.

```py
def shadowing_function():
    def str(x):
        return x

    from builtins import str  # okay, `str` is otherwise shadowed

    str(1)


def non_star_import():
    from math import pow
    from builtins import pow  # okay, `pow` is otherwise shadowed

    pow(1, 1, 1)
```

## Star imports and comments

Ruff reports a builtin import after a star import.

```py
def star_import():
    from math import *

    # snapshot: unnecessary-builtin-import
    from builtins import pow  # UP029, false positive due to the star import

    pow(1, 1, 1)
```

```snapshot
error[UP029]: Unnecessary builtin import: `pow`
 --> src/mdtest_snippet.py:5:5
  |
5 |     from builtins import pow  # UP029, false positive due to the star import
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary builtin import
  |
4 |     # snapshot: unnecessary-builtin-import
  -     from builtins import pow  # UP029, false positive due to the star import
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```

The unsafe multiline fix removes the entire import and its interior comment.

```py
def unsafe_fix():
    # snapshot: unnecessary-builtin-import
    from builtins import (
        str,  # UP029, removes this comment
    )

    str(1)
```

```snapshot
error[UP029]: Unnecessary builtin import: `str`
  --> src/mdtest_snippet.py:10:5
   |
10 | /     from builtins import (
11 | |         str,  # UP029, removes this comment
12 | |     )
   | |_____^
help: Remove unnecessary builtin import
   |
9  |     # snapshot: unnecessary-builtin-import
   -     from builtins import (
   -         str,  # UP029, removes this comment
   -     )
10 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Required imports

```toml
target-version = "py315"
lint.select = ["I002", "UP029"]
lint.isort.required-imports = ["from builtins import str"]
```

An import required by `I002` remains in place when Ruff removes an unnecessary builtin from the
same statement ([#20601](https://github.com/astral-sh/ruff/issues/20601)).

```py
# snapshot: unnecessary-builtin-import
from builtins import str, int
```

```snapshot
error[UP029]: Unnecessary builtin import: `int`
 --> src/mdtest_snippet.py:2:1
  |
2 | from builtins import str, int
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary builtin import
  |
1 | # snapshot: unnecessary-builtin-import
  - from builtins import str, int
2 + from builtins import str
  |
note: This is an unsafe fix and may change runtime behavior
```
