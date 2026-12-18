# `suspicious-xmlrpc-import` (`S411`)

```toml
preview = true
target-version = "py315"
lint.select = ["S411"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-xmlrpc-import
import xmlrpc
```

```snapshot
error[S411]: XMLRPC is vulnerable to remote XML attacks
 --> src/mdtest_snippet.py:2:8
  |
2 | import xmlrpc
  |        ^^^^^^
```

```py
# snapshot: suspicious-xmlrpc-import
from xmlrpc import server
```

```snapshot
error[S411]: XMLRPC is vulnerable to remote XML attacks
 --> src/mdtest_snippet.py:4:6
  |
4 | from xmlrpc import server
  |      ^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import xmlrpc
from xmlrpc import server
```
