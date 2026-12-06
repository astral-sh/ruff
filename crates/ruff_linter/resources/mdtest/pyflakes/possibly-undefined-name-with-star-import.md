# `possibly-undefined-name-with-star-import` (`F405`)

```toml
target-version = "py315"
lint.select = ["F405"]
```

## Names imported with `*`

A star import can supply an otherwise undefined name. Ruff reports that ambiguity both when the name is read and when it appears in `__all__`. A function parameter is already defined and is accepted.

```py
from mymodule import *


def print_name():
    print(name)  # snapshot: possibly-undefined-name-with-star-import


def print_name(name):
    print(name)


__all__ = ["a"]  # snapshot: possibly-undefined-name-with-star-import
```

```snapshot
error[F405]: `name` may be undefined, or defined from star imports
 --> src/mdtest_snippet.py:5:11
  |
5 |     print(name)  # snapshot: possibly-undefined-name-with-star-import
  |           ^^^^


error[F405]: `a` may be undefined, or defined from star imports
  --> src/mdtest_snippet.py:12:12
   |
12 | __all__ = ["a"]  # snapshot: possibly-undefined-name-with-star-import
   |            ^^^
```
