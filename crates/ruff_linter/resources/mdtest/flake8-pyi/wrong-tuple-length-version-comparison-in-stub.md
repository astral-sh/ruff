# `wrong-tuple-length-version-comparison-in-stub` (`PYI005`)

```toml
target-version = "py315"
lint.select = ["PYI005"]
```

## Tuple lengths

The tuple compared to a leading version slice must contain the same number of components.

```pyi
import sys
from sys import platform, version_info
```

```pyi
# snapshot: wrong-tuple-length-version-comparison-in-stub
if sys.version_info[:1] == (2, 7): ...
```

```snapshot
error[PYI005]: Version comparison must be against a length-1 tuple
 --> src/mdtest_snippet.pyi:4:4
  |
4 | if sys.version_info[:1] == (2, 7): ...
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# snapshot: wrong-tuple-length-version-comparison-in-stub
if sys.version_info[:2] == (2,): ...
```

```snapshot
error[PYI005]: Version comparison must be against a length-2 tuple
 --> src/mdtest_snippet.pyi:6:4
  |
6 | if sys.version_info[:2] == (2,): ...
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Recognized major/minor comparisons and platform checks are accepted.

```pyi
if sys.version_info[0] == 2: ...
if version_info[0] == 2: ...
if sys.version_info < (3, 5): ...
if version_info >= (3, 5): ...
if sys.version_info[:2] == (2, 7): ...
if sys.version_info[:1] == (2,): ...
if platform == "linux": ...
```

## Python source

The restriction does not apply to runtime modules.

```py
import sys
from sys import platform, version_info

if sys.version_info[:1] == (2, 7):
    ...
if sys.version_info[:2] == (2,):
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
if platform == "linux":
    ...
```
