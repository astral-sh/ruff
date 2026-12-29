# `sys-version-slice3` (`YTT101`)

A two-digit minor version is truncated by `sys.version[:3]`: for example, `"3.10"` becomes `"3.1"`.

```toml
target-version = "py315"
lint.select = ["YTT101"]
```

## Literal slices and aliases

```py
import sys
from sys import version, version as v

print(sys.version)

print(sys.version[:3])  # snapshot: sys-version-slice3
```

```snapshot
error[YTT101]: `sys.version[:3]` referenced (python3.10), use `sys.version_info`
 --> src/mdtest_snippet.py:6:7
  |
6 | print(sys.version[:3])  # snapshot: sys-version-slice3
  |       ^^^^^^^^^^^
```

The same check applies to imported aliases.

```py
print(version[:3])  # error: [sys-version-slice3]
print(v[:3])  # snapshot: sys-version-slice3
```

```snapshot
error[YTT101]: `sys.version[:3]` referenced (python3.10), use `sys.version_info`
 --> src/mdtest_snippet.py:8:7
  |
8 | print(v[:3])  # snapshot: sys-version-slice3
  |       ^
```

Dynamic slice bounds are not flagged.

```py
i = 3
print(sys.version[:i])
```
