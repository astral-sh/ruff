# `sys-version0` (`YTT301`)

For the version string `"10.0"`, `sys.version[0]` reads `"1"` instead of the full major version.

```toml
target-version = "py315"
lint.select = ["YTT301"]
```

```py
import sys
from sys import version

py_major = sys.version[0]  # snapshot: sys-version0
```

```snapshot
error[YTT301]: `sys.version[0]` referenced (python10), use `sys.version_info`
 --> src/mdtest_snippet.py:4:12
  |
4 | py_major = sys.version[0]  # snapshot: sys-version0
  |            ^^^^^^^^^^^
```

The same check applies to an imported alias.

```py
py_major = version[0]  # snapshot: sys-version0
```

```snapshot
error[YTT301]: `sys.version[0]` referenced (python10), use `sys.version_info`
 --> src/mdtest_snippet.py:5:12
  |
5 | py_major = version[0]  # snapshot: sys-version0
  |            ^^^^^^^
```
