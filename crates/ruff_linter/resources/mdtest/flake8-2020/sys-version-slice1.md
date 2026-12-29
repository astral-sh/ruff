# `sys-version-slice1` (`YTT303`)

For the version string `"10.0"`, `sys.version[:1]` reads `"1"` instead of the full major version.

```toml
target-version = "py315"
lint.select = ["YTT303"]
```

```py
import sys
from sys import version

print(sys.version[:1])  # snapshot: sys-version-slice1
```

```snapshot
error[YTT303]: `sys.version[:1]` referenced (python10), use `sys.version_info`
 --> src/mdtest_snippet.py:4:7
  |
4 | print(sys.version[:1])  # snapshot: sys-version-slice1
  |       ^^^^^^^^^^^
```

The same check applies to an imported alias.

```py
print(version[:1])  # snapshot: sys-version-slice1
```

```snapshot
error[YTT303]: `sys.version[:1]` referenced (python10), use `sys.version_info`
 --> src/mdtest_snippet.py:5:7
  |
5 | print(version[:1])  # snapshot: sys-version-slice1
  |       ^^^^^^^
```
