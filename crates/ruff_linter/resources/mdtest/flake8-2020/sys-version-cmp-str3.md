# `sys-version-cmp-str3` (`YTT103`)

Version strings are compared lexicographically: `"3.10" < "3.5"` is true.

```toml
target-version = "py315"
lint.select = ["YTT103"]
```

```py
import sys
from sys import version

version < "3.5"  # snapshot: sys-version-cmp-str3
sys.version < "3.5"  # snapshot: sys-version-cmp-str3
```

```snapshot
error[YTT103]: `sys.version` compared to string (python3.10), use `sys.version_info`
 --> src/mdtest_snippet.py:4:1
  |
4 | version < "3.5"  # snapshot: sys-version-cmp-str3
  | ^^^^^^^


error[YTT103]: `sys.version` compared to string (python3.10), use `sys.version_info`
 --> src/mdtest_snippet.py:5:1
  |
5 | sys.version < "3.5"  # snapshot: sys-version-cmp-str3
  | ^^^^^^^^^^^
```

Other comparison operators are reported as well.

```py
sys.version <= "3.5"  # error: [sys-version-cmp-str3]
sys.version > "3.5"  # error: [sys-version-cmp-str3]
sys.version >= "3.5"  # error: [sys-version-cmp-str3]
```
