# `invalid-print-syntax` (`F633`)

```toml
target-version = "py315"
lint.select = ["F633"]
```

## Python 2 print redirection

The Python 2 `print >> stream` form is invalid when `print` is a function.

```py
from __future__ import print_function
import sys

# snapshot: invalid-print-syntax
print >> sys.stderr, "Hello"
```

```snapshot
error[F633]: Use of `>>` is invalid with `print` function
 --> src/mdtest_snippet.py:5:1
  |
5 | print >> sys.stderr, "Hello"
  | ^^^^^
```
