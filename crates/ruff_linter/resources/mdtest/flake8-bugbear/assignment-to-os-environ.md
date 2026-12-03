# `assignment-to-os-environ` (`B003`)

```toml
target-version = "py315"
lint.select = ["B003"]
```

## Replacing the environment mapping

Assigning a new mapping to `os.environ` does not clear the process environment. Rebinding a
directly imported name or assigning through an unrelated object is not the same operation.

```py
import os
from os import environ

# snapshot: assignment-to-os-environ
os.environ = {}
environ = {}  # that's fine, assigning a new meaning to the module-level name
```

```snapshot
error[B003]: Assigning to `os.environ` doesn't clear the environment
 --> src/mdtest_snippet.py:5:1
  |
5 | os.environ = {}
  | ^^^^^^^^^^
```

```py
class Object:
    os = None


o = Object()
o.os.environ = {}
```
