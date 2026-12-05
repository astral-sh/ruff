# `suspicious-ftplib-import` (`S402`)

```toml
preview = true
target-version = "py315"
lint.select = ["S402"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-ftplib-import
import ftplib
```

```snapshot
error[S402]: `ftplib` and related modules are considered insecure. Use SSH, SFTP, SCP, or another encrypted protocol.
 --> src/mdtest_snippet.py:2:8
  |
2 | import ftplib
  |        ^^^^^^
```

```py
# snapshot: suspicious-ftplib-import
from ftplib import FTP
```

```snapshot
error[S402]: `ftplib` and related modules are considered insecure. Use SSH, SFTP, SCP, or another encrypted protocol.
 --> src/mdtest_snippet.py:4:6
  |
4 | from ftplib import FTP
  |      ^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import ftplib
from ftplib import FTP
```
