# `non-module-level-star-import` (`F406`)

```toml
target-version = "py315"
lint.select = ["F406"]
```

## Import scope

A wildcard import is accepted at module scope. Ruff reports the same statement in function and class
bodies.

```py
from F634 import *


def f():
    # snapshot: non-module-level-star-import
    from F634 import *
```

```snapshot
error[F406]: `from F634 import *` only allowed at module level
 --> src/mdtest_snippet.py:6:5
  |
6 |     from F634 import *
  |     ^^^^^^^^^^^^^^^^^^
```

```py
class F:
    # snapshot: non-module-level-star-import
    from F634 import *
```

```snapshot
error[F406]: `from F634 import *` only allowed at module level
 --> src/mdtest_snippet.py:9:5
  |
9 |     from F634 import *
  |     ^^^^^^^^^^^^^^^^^^
```
