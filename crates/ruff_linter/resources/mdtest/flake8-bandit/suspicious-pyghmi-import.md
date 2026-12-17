# `suspicious-pyghmi-import` (`S415`)

```toml
preview = true
target-version = "py315"
lint.select = ["S415"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-pyghmi-import
import pyghmi
```

```snapshot
error[S415]: An IPMI-related module is being imported. Prefer an encrypted protocol over IPMI.
 --> src/mdtest_snippet.py:2:8
  |
2 | import pyghmi
  |        ^^^^^^
```

```py
# snapshot: suspicious-pyghmi-import
from pyghmi import foo
```

```snapshot
error[S415]: An IPMI-related module is being imported. Prefer an encrypted protocol over IPMI.
 --> src/mdtest_snippet.py:4:6
  |
4 | from pyghmi import foo
  |      ^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import pyghmi
from pyghmi import foo
```
