# `sys-version-info0-eq3` (`YTT201`)

Using `== 3` or `!= 3` to distinguish Python 2 from Python 3 or newer breaks on Python 4. `>= 3` is accepted.

```toml
target-version = "py315"
lint.select = ["YTT201"]
```

```py
import sys
from sys import version_info

print("{}.{}".format(*sys.version_info))
PY3 = sys.version_info[0] >= 3

PY3 = sys.version_info[0] == 3  # snapshot: sys-version-info0-eq3
```

```snapshot
error[YTT201]: `sys.version_info[0] == 3` referenced (python4), use `>=`
 --> src/mdtest_snippet.py:7:7
  |
7 | PY3 = sys.version_info[0] == 3  # snapshot: sys-version-info0-eq3
  |       ^^^^^^^^^^^^^^^^^^^
```

Imported aliases are reported too. The inverse `!= 3` test should use `< 3`.

```py
PY3 = version_info[0] == 3  # snapshot: sys-version-info0-eq3
PY2 = sys.version_info[0] != 3  # snapshot: sys-version-info0-eq3
```

```snapshot
error[YTT201]: `sys.version_info[0] == 3` referenced (python4), use `>=`
 --> src/mdtest_snippet.py:8:7
  |
8 | PY3 = version_info[0] == 3  # snapshot: sys-version-info0-eq3
  |       ^^^^^^^^^^^^^^^


error[YTT201]: `sys.version_info[0] != 3` referenced (python4), use `<`
 --> src/mdtest_snippet.py:9:7
  |
9 | PY2 = sys.version_info[0] != 3  # snapshot: sys-version-info0-eq3
  |       ^^^^^^^^^^^^^^^^^^^
```

```py
PY2 = version_info[0] != 3  # error: [sys-version-info0-eq3] "!="
```
