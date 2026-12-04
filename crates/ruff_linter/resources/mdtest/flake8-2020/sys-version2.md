# `sys-version2` (`YTT102`)

Indexing `sys.version[2]` assumes one-digit major and minor versions: `"3.10"` yields `"1"`, and `"10.0"` yields `"."`.

```toml
target-version = "py315"
lint.select = ["YTT102"]
```

```py
import sys
from sys import version

py_minor = sys.version[2]  # snapshot: sys-version2
```

```snapshot
error[YTT102]: `sys.version[2]` referenced (python3.10), use `sys.version_info`
 --> src/mdtest_snippet.py:4:12
  |
4 | py_minor = sys.version[2]  # snapshot: sys-version2
  |            ^^^^^^^^^^^
```

The same check applies to an imported alias.

```py
py_minor = version[2]  # snapshot: sys-version2
```

```snapshot
error[YTT102]: `sys.version[2]` referenced (python3.10), use `sys.version_info`
 --> src/mdtest_snippet.py:5:12
  |
5 | py_minor = version[2]  # snapshot: sys-version2
  |            ^^^^^^^
```
