# `suspicious-telnetlib-import` (`S401`)

```toml
preview = true
target-version = "py315"
lint.select = ["S401"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-telnetlib-import
import telnetlib
```

```snapshot
error[S401]: `telnetlib` and related modules are considered insecure. Use SSH or another encrypted protocol.
 --> src/mdtest_snippet.py:2:8
  |
2 | import telnetlib
  |        ^^^^^^^^^
```

```py
# snapshot: suspicious-telnetlib-import
from telnetlib import Telnet
```

```snapshot
error[S401]: `telnetlib` and related modules are considered insecure. Use SSH or another encrypted protocol.
 --> src/mdtest_snippet.py:4:6
  |
4 | from telnetlib import Telnet
  |      ^^^^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import telnetlib
from telnetlib import Telnet
```
