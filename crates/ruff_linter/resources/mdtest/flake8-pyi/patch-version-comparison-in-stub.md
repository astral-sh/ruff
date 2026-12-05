# `patch-version-comparison-in-stub` (`PYI004`)

```toml
target-version = "py315"
lint.select = ["PYI004"]
```

## Version components

A stub version comparison uses only the major and minor components. A tuple containing a patch
version is reported regardless of the comparison operator.

```pyi
import sys
from sys import version_info
```

```pyi
# snapshot: patch-version-comparison-in-stub
if sys.version_info >= (3, 4, 3): ...
```

```snapshot
error[PYI004]: Version comparison must use only major and minor version
 --> src/mdtest_snippet.pyi:4:4
  |
4 | if sys.version_info >= (3, 4, 3): ...
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [patch-version-comparison-in-stub]
if sys.version_info < (3, 4, 3): ...
# error: [patch-version-comparison-in-stub]
if sys.version_info == (3, 4, 3): ...
# error: [patch-version-comparison-in-stub]
if sys.version_info != (3, 4, 3): ...

if sys.version_info[0] == 2: ...
if version_info[0] == 2: ...
if sys.version_info < (3, 5): ...
if version_info >= (3, 5): ...
if sys.version_info[:2] == (2, 7): ...
if sys.version_info[:1] == (2,): ...
if sys.platform == "linux": ...
```

## Python source

Runtime modules can compare patch versions.

```py
import sys
from sys import version_info

if sys.version_info >= (3, 4, 3):
    ...
if sys.version_info < (3, 4, 3):
    ...
if sys.version_info == (3, 4, 3):
    ...
if sys.version_info != (3, 4, 3):
    ...
if sys.version_info[0] == 2:
    ...
if version_info[0] == 2:
    ...
if sys.version_info < (3, 5):
    ...
if version_info >= (3, 5):
    ...
if sys.version_info[:2] == (2, 7):
    ...
if sys.version_info[:1] == (2,):
    ...
if sys.platform == "linux":
    ...
```
