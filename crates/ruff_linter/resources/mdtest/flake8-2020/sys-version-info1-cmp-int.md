# `sys-version-info1-cmp-int` (`YTT203`)

Checking only the minor version ignores changes to the major version.

```toml
target-version = "py315"
lint.select = ["YTT203"]
```

```py
import sys
from sys import version_info

sys.version_info[1] >= 5  # snapshot: sys-version-info1-cmp-int
```

```snapshot
error[YTT203]: `sys.version_info[1]` compared to integer (python4), compare `sys.version_info` to tuple
 --> src/mdtest_snippet.py:4:1
  |
4 | sys.version_info[1] >= 5  # snapshot: sys-version-info1-cmp-int
  | ^^^^^^^^^^^^^^^^^^^
```

The same check applies to an imported alias.

```py
version_info[1] < 6  # snapshot: sys-version-info1-cmp-int
```

```snapshot
error[YTT203]: `sys.version_info[1]` compared to integer (python4), compare `sys.version_info` to tuple
 --> src/mdtest_snippet.py:5:1
  |
5 | version_info[1] < 6  # snapshot: sys-version-info1-cmp-int
  | ^^^^^^^^^^^^^^^
```
