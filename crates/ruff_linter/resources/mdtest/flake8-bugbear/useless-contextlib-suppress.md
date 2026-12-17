# `useless-contextlib-suppress` (`B022`)

```toml
target-version = "py315"
lint.select = ["B022"]
```

## An empty suppress context

`contextlib.suppress()` suppresses no exceptions when called without arguments. Qualified and
directly imported calls are both reported.

```py
import contextlib
from contextlib import suppress

# snapshot: useless-contextlib-suppress
with contextlib.suppress():
    raise ValueError

# snapshot: useless-contextlib-suppress
with suppress():
    raise ValueError
```

```snapshot
error[B022]: No arguments passed to `contextlib.suppress`. No exceptions will be suppressed and therefore this context manager is redundant
 --> src/mdtest_snippet.py:5:6
  |
5 | with contextlib.suppress():
  |      ^^^^^^^^^^^^^^^^^^^^^


error[B022]: No arguments passed to `contextlib.suppress`. No exceptions will be suppressed and therefore this context manager is redundant
 --> src/mdtest_snippet.py:9:6
  |
9 | with suppress():
  |      ^^^^^^^^^^
```

Passing an exception class or unpacking a populated exception list is not reported.

```py
with contextlib.suppress(ValueError):
    raise ValueError

exceptions_to_suppress = []
if True:
    exceptions_to_suppress.append(ValueError)

with contextlib.suppress(*exceptions_to_suppress):
    raise
```
