# Normalized import names (`F401`)

```toml
target-version = "py315"
lint.select = ["F401"]
lint.ignore-init-module-imports = false
```

## Unicode normalization

The diagnostic uses the NFKC-normalized imported name, while its source range and removal edit
retain the original spelling.

```py
# snapshot: unused-import
from .main import MaµToMan
```

```snapshot
error[F401]: `.main.MaμToMan` imported but unused
 --> src/mdtest_snippet.py:2:19
  |
2 | from .main import MaµToMan
  |                   ^^^^^^^^
help: Remove unused import: `.main.MaμToMan`
  |
1 | # snapshot: unused-import
  - from .main import MaµToMan
  |
```
