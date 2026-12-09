# `unnecessary-future-import` (`UP010`)

```toml
target-version = "py315"
lint.select = ["UP010"]
```

## Unused future imports

Ruff removes imports of obsolete `__future__` features. If an import also includes another name,
only the obsolete names are removed.

```py
# snapshot: unnecessary-future-import
from __future__ import nested_scopes, generators

# error: 1 [unnecessary-future-import] "Unnecessary `__future__` imports `unicode_literals`, `with_statement` for target Python version"
from __future__ import with_statement, unicode_literals

# error: 1 [unnecessary-future-import] "Unnecessary `__future__` imports `absolute_import`, `division` for target Python version"
from __future__ import absolute_import, division

# snapshot: unnecessary-future-import
from __future__ import generator_stop

# error: 1 [unnecessary-future-import] "Unnecessary `__future__` imports `generator_stop`, `print_function` for target Python version"
from __future__ import print_function, generator_stop

# snapshot: unnecessary-future-import
from __future__ import invalid_module, generators
```

```snapshot
error[UP010]: Unnecessary `__future__` imports `generators`, `nested_scopes` for target Python version
 --> src/mdtest_snippet.py:2:1
  |
2 | from __future__ import nested_scopes, generators
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `__future__` import
  |
1 | # snapshot: unnecessary-future-import
  - from __future__ import nested_scopes, generators
2 |
  |


error[UP010]: Unnecessary `__future__` import `generator_stop` for target Python version
  --> src/mdtest_snippet.py:11:1
   |
11 | from __future__ import generator_stop
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `__future__` import
   |
10 | # snapshot: unnecessary-future-import
   - from __future__ import generator_stop
11 |
   |


error[UP010]: Unnecessary `__future__` import `generators` for target Python version
  --> src/mdtest_snippet.py:17:1
   |
17 | from __future__ import invalid_module, generators
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `__future__` import
   |
16 | # snapshot: unnecessary-future-import
   - from __future__ import invalid_module, generators
17 + from __future__ import invalid_module
   |
```

## Names used at runtime

An obsolete future feature stays imported when its name is used at runtime or exported through
`__all__`. Other obsolete names in that statement can still be removed.

```py
# error: 1 [unnecessary-future-import] "Unnecessary `__future__` imports `generators`, `nested_scopes` for target Python version"
from __future__ import nested_scopes, generators

# snapshot: unnecessary-future-import
from __future__ import with_statement, unicode_literals

# snapshot: unnecessary-future-import
from __future__ import absolute_import, division

# error: 1 [unnecessary-future-import] "Unnecessary `__future__` import `generator_stop` for target Python version"
from __future__ import generator_stop

# snapshot: unnecessary-future-import
from __future__ import print_function, nested_scopes, generator_stop

print(with_statement)
generators = 1


class Foo:
    def boo(self):
        print(division)


__all__ = ["print_function", "generator_stop"]
```

```snapshot
error[UP010]: Unnecessary `__future__` import `unicode_literals` for target Python version
 --> src/mdtest_snippet.py:5:1
  |
5 | from __future__ import with_statement, unicode_literals
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `__future__` import
  |
4 | # snapshot: unnecessary-future-import
  - from __future__ import with_statement, unicode_literals
5 + from __future__ import with_statement
6 |
  |


error[UP010]: Unnecessary `__future__` import `absolute_import` for target Python version
 --> src/mdtest_snippet.py:8:1
  |
8 | from __future__ import absolute_import, division
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `__future__` import
  |
7 | # snapshot: unnecessary-future-import
  - from __future__ import absolute_import, division
8 + from __future__ import division
9 |
  |


error[UP010]: Unnecessary `__future__` import `nested_scopes` for target Python version
  --> src/mdtest_snippet.py:14:1
   |
14 | from __future__ import print_function, nested_scopes, generator_stop
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `__future__` import
   |
13 | # snapshot: unnecessary-future-import
   - from __future__ import print_function, nested_scopes, generator_stop
14 + from __future__ import print_function, generator_stop
15 |
   |
```
