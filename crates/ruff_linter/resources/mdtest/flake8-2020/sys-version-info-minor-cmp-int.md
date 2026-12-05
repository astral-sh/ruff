# `sys-version-info-minor-cmp-int` (`YTT204`)

Checking only the minor version ignores changes to the major version.

```toml
target-version = "py315"
lint.select = ["YTT204"]
```

```py
import sys
from sys import version_info

sys.version_info.minor <= 7  # snapshot: sys-version-info-minor-cmp-int
```

```snapshot
error[YTT204]: `sys.version_info.minor` compared to integer (python4), compare `sys.version_info` to tuple
 --> src/mdtest_snippet.py:4:1
  |
4 | sys.version_info.minor <= 7  # snapshot: sys-version-info-minor-cmp-int
  | ^^^^^^^^^^^^^^^^^^^^^^
```

The same check applies to an imported alias.

```py
version_info.minor > 8  # snapshot: sys-version-info-minor-cmp-int
```

```snapshot
error[YTT204]: `sys.version_info.minor` compared to integer (python4), compare `sys.version_info` to tuple
 --> src/mdtest_snippet.py:5:1
  |
5 | version_info.minor > 8  # snapshot: sys-version-info-minor-cmp-int
  | ^^^^^^^^^^^^^^^^^^
```
