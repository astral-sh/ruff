# `import-outside-top-level` (`PLC0415`)

```toml
target-version = "py315"
lint.select = ["PLC0415"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Import statement scope

Imports nested in a module-level conditional are still considered top-level, including a
`TYPE_CHECKING` block.

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import string
```

Ruff reports imports inside functions, including a statement importing multiple modules.

```py
def import_in_function():
    # snapshot: import-outside-top-level
    import symtable

    # snapshot: import-outside-top-level
    import os, sys
```

```snapshot
error[PLC0415]: `import` should be at the top-level of a file
 --> src/mdtest_snippet.py:7:5
  |
7 |     import symtable
  |     ^^^^^^^^^^^^^^^


error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:10:5
   |
10 |     import os, sys
   |     ^^^^^^^^^^^^^^
```

Aliased module imports are reported too.

```py
def import_in_function():
    # snapshot: import-outside-top-level
    import time as thyme

    # snapshot: import-outside-top-level
    import random as rand, socket as sock
```

```snapshot
error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:13:5
   |
13 |     import time as thyme
   |     ^^^^^^^^^^^^^^^^^^^^


error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:16:5
   |
16 |     import random as rand, socket as sock
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same check applies to `from` imports with or without aliases.

```py
def import_in_function():
    # snapshot: import-outside-top-level
    from collections import defaultdict

    # snapshot: import-outside-top-level
    from math import sin as sign, cos as cosplay
```

```snapshot
error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:19:5
   |
19 |     from collections import defaultdict
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:22:5
   |
22 |     from math import sin as sign, cos as cosplay
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Imports inside class bodies or methods are also reported.

```py
class ClassWithImports:
    # snapshot: import-outside-top-level
    import tokenize

    def __init__(self):
        # snapshot: import-outside-top-level
        import trace
```

```snapshot
error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:25:5
   |
25 |     import tokenize
   |     ^^^^^^^^^^^^^^^


error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:29:9
   |
29 |         import trace
   |         ^^^^^^^^^^^^
```

## Imports banned at module level

```toml
target-version = "py315"
lint.select = ["TID253", "PLC0415"]
lint.preview = true
lint.flake8-tidy-imports.banned-module-level-imports = ["foo_banned", "pkg_banned", "pkg.bar_banned"]
```

An import banned at module level by `TID253` is accepted inside a function. Imports containing an
allowed and a banned name still report `PLC0415` because the whole statement cannot be exempted.

```py
from typing import TYPE_CHECKING

# Verify that statements nested in conditionals (such as top-level type-checking blocks)
# are still considered top-level
if TYPE_CHECKING:
    import string


def import_in_function():
    # error: 5 [import-outside-top-level] "`import` should be at the top-level of a file"
    import symtable

    # error: 5 [import-outside-top-level] "`import` should be at the top-level of a file"
    import os, sys

    # error: 5 [import-outside-top-level] "`import` should be at the top-level of a file"
    import time as thyme

    # error: 5 [import-outside-top-level] "`import` should be at the top-level of a file"
    import random as rand, socket as sock

    # error: 5 [import-outside-top-level] "`import` should be at the top-level of a file"
    from collections import defaultdict

    # error: 5 [import-outside-top-level] "`import` should be at the top-level of a file"
    from math import sin as sign, cos as cosplay

    # these should be allowed due to TID253 top-level ban
    import foo_banned
    import foo_banned as renamed
    from pkg import bar_banned
    from pkg import bar_banned as renamed
    from pkg_banned import one as other, two, three

    # this should still trigger an error due to multiple imports
    # snapshot: import-outside-top-level
    from pkg import foo_allowed, bar_banned
```

```snapshot
error[PLC0415]: `import` should be at the top-level of a file
  --> src/mdtest_snippet.py:37:5
   |
37 |     from pkg import foo_allowed, bar_banned
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Imports in class bodies and methods are checked too. Banned imports inside a method are accepted.

```py
class ClassWithImports:
    # error: 5 [import-outside-top-level] "`import` should be at the top-level of a file"
    import tokenize

    def __init__(self):
        # error: 9 [import-outside-top-level] "`import` should be at the top-level of a file"
        import trace

        # these should be allowed due to TID253 top-level ban
        import foo_banned
        import foo_banned as renamed
        from pkg import bar_banned
        from pkg import bar_banned as renamed
        from pkg_banned import one as other, two, three

        # this should still trigger an error due to multiple imports
        # error: 9 [import-outside-top-level] "`import` should be at the top-level of a file"
        from pkg import foo_allowed, bar_banned
```
