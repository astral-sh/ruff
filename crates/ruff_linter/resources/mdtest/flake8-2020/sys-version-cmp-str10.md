# `sys-version-cmp-str10` (`YTT302`)

`"10.0" < "3"` is true because version strings are compared lexicographically.

```toml
target-version = "py315"
lint.select = ["YTT302"]
```

```py
import sys
from sys import version

version < "3"  # snapshot: sys-version-cmp-str10
sys.version < "3"  # snapshot: sys-version-cmp-str10
```

```snapshot
error[YTT302]: `sys.version` compared to string (python10), use `sys.version_info`
 --> src/mdtest_snippet.py:4:1
  |
4 | version < "3"  # snapshot: sys-version-cmp-str10
  | ^^^^^^^


error[YTT302]: `sys.version` compared to string (python10), use `sys.version_info`
 --> src/mdtest_snippet.py:5:1
  |
5 | sys.version < "3"  # snapshot: sys-version-cmp-str10
  | ^^^^^^^^^^^
```

Other comparison operators are reported as well.

```py
sys.version <= "3"  # error: [sys-version-cmp-str10]
sys.version > "3"  # error: [sys-version-cmp-str10]
sys.version >= "3"  # error: [sys-version-cmp-str10]
```
