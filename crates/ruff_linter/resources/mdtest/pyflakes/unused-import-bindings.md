# Unused imported bindings (`F401`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Unused imports

Unused names and individual members of a multi-name import are reported and can be removed.

### Two module imports

```py
# snapshot: unused-import
# snapshot: unused-import
import fu, bar
```

```snapshot
error[F401]: `fu` imported but unused
 --> src/mdtest_snippet.py:3:8
  |
3 | import fu, bar
  |        ^^
help: Remove unused import
  |
2 | # snapshot: unused-import
  - import fu, bar
  |


error[F401]: `bar` imported but unused
 --> src/mdtest_snippet.py:3:12
  |
3 | import fu, bar
  |            ^^^
help: Remove unused import
  |
2 | # snapshot: unused-import
  - import fu, bar
  |
```

### Two from-import members

```py
# snapshot: unused-import
# snapshot: unused-import
from baz import fu, bar
```

```snapshot
error[F401]: `baz.fu` imported but unused
 --> src/mdtest_snippet.py:3:17
  |
3 | from baz import fu, bar
  |                 ^^
help: Remove unused import
  |
2 | # snapshot: unused-import
  - from baz import fu, bar
  |


error[F401]: `baz.bar` imported but unused
 --> src/mdtest_snippet.py:3:21
  |
3 | from baz import fu, bar
  |                     ^^^
help: Remove unused import
  |
2 | # snapshot: unused-import
  - from baz import fu, bar
  |
```

### Dotted module

```py
# snapshot: unused-import
import fu.bar
```

```snapshot
error[F401]: `fu.bar` imported but unused
 --> src/mdtest_snippet.py:2:8
  |
2 | import fu.bar
  |        ^^^^^^
help: Remove unused import: `fu.bar`
  |
1 | # snapshot: unused-import
  - import fu.bar
  |
```

### Package and submodule

When a package and its submodule are both imported, stable mode reports only the submodule import.
Preview reports both imports.

```py
# error(preview): [unused-import] "`fu` imported but unused"
import fu

# snapshot: unused-import
import fu.bar
```

```snapshot
error[F401]: `fu.bar` imported but unused
 --> src/mdtest_snippet.py:5:8
  |
5 | import fu.bar
  |        ^^^^^^
help: Remove unused import: `fu.bar`
  |
4 | # snapshot: unused-import
  - import fu.bar
  |
```

## Relative imports

Relative imports retain their leading dots in the reported qualified name, even when aliased.

### Sibling member

```py
# snapshot: unused-import
from . import fu
```

```snapshot
error[F401]: `.fu` imported but unused
 --> src/mdtest_snippet.py:2:15
  |
2 | from . import fu
  |               ^^
help: Remove unused import: `.fu`
  |
1 | # snapshot: unused-import
  - from . import fu
  |
```

### Aliased sibling member

```py
# snapshot: unused-import
from . import fu as baz
```

```snapshot
error[F401]: `.fu` imported but unused
 --> src/mdtest_snippet.py:2:21
  |
2 | from . import fu as baz
  |                     ^^^
help: Remove unused import: `.fu`
  |
1 | # snapshot: unused-import
  - from . import fu as baz
  |
```

### Parent member

```py
# error: [unused-import] "`..fu` imported but unused"
from .. import fu
```

### Ancestor member

```py
# error: [unused-import] "`...fu` imported but unused"
from ... import fu
```

### Aliased parent member

```py
# error: [unused-import] "`..fu` imported but unused"
from .. import fu as baz
```

### Sibling submodule

```py
# snapshot: unused-import
from .bar import fu
```

```snapshot
error[F401]: `.bar.fu` imported but unused
 --> src/mdtest_snippet.py:2:18
  |
2 | from .bar import fu
  |                  ^^
help: Remove unused import: `.bar.fu`
  |
1 | # snapshot: unused-import
  - from .bar import fu
  |
```

### Parent submodule

```py
# error: [unused-import] "`..bar.fu` imported but unused"
from ..bar import fu
```

### Ancestor submodule

```py
# error: [unused-import] "`...bar.fu` imported but unused"
from ...bar import fu
```

### Aliased ancestor submodule

```py
# error: [unused-import] "`...bar.fu` imported but unused"
from ...bar import fu as baz
```

## References that do not use an import

An unrelated attribute, a global declaration, or a class-level or indirectly assigned `__all__` does
not use the imported binding.

### Unrelated attribute

<!-- fmt:off -->

```py
# snapshot: unused-import
import fu; "bar".fu.baz
```

```snapshot
error[F401]: `fu` imported but unused
 --> src/mdtest_snippet.py:2:8
  |
2 | import fu; "bar".fu.baz
  |        ^^
help: Remove unused import: `fu`
  |
1 | # snapshot: unused-import
  - import fu; "bar".fu.baz
2 + "bar".fu.baz
  |
```

<!-- fmt:on -->

### Global declaration

```py
# snapshot: unused-import
import fu


def f():
    global fu
```

```snapshot
error[F401]: `fu` imported but unused
 --> src/mdtest_snippet.py:2:8
  |
2 | import fu
  |        ^^
help: Remove unused import: `fu`
  |
1 | # snapshot: unused-import
  - import fu
2 |
  |
```

### Class-level exports

```py
# snapshot: unused-import
import bar


class foo:
    __all__ = ["bar"]
```

```snapshot
error[F401]: `bar` imported but unused
 --> src/mdtest_snippet.py:2:8
  |
2 | import bar
  |        ^^^
help: Remove unused import: `bar`
  |
1 | # snapshot: unused-import
  - import bar
2 |
  |
```

### Indirect export assignment

```py
# error: [unused-import] "`bar` imported but unused"
import bar

(__all__,) = ("foo",)
```

## Annotations

An annotation that does not refer to the imported name leaves that import unused.

### Unrelated variable annotation

```py
# snapshot: unused-import
from foo import Bar

bar: str
```

```snapshot
error[F401]: `foo.Bar` imported but unused
 --> src/mdtest_snippet.py:2:17
  |
2 | from foo import Bar
  |                 ^^^
help: Remove unused import: `foo.Bar`
  |
1 | # snapshot: unused-import
  - from foo import Bar
2 |
  |
```

### Unrelated parameter annotation

```py
# error: [unused-import] "`foo.Bar` imported but unused"
from foo import Bar


def f(bar: str):
    pass
```

### Annotation without the imported type

```py
from typing_extensions import TypeAlias

# snapshot: unused-import
from foo import Bar

bar: TypeAlias
```

```snapshot
error[F401]: `foo.Bar` imported but unused
 --> src/mdtest_snippet.py:4:17
  |
4 | from foo import Bar
  |                 ^^^
help: Remove unused import: `foo.Bar`
  |
3 | # snapshot: unused-import
  - from foo import Bar
4 |
  |
```

## Lazy future import

A lazy future-feature import that is not otherwise referenced is reported.

### Unused lazy future feature

```py
# snapshot: unused-import
lazy from __future__ import annotations
```

```snapshot
error[F401]: `__future__.annotations` imported but unused
 --> src/mdtest_snippet.py:2:29
  |
2 | lazy from __future__ import annotations
  |                             ^^^^^^^^^^^
help: Remove unused import: `__future__.annotations`
  |
1 | # snapshot: unused-import
  - lazy from __future__ import annotations
  |
```

## Module deletion and a local import

Deleting the module binding does not use the separate import inside the function. Ruff reports only
that unused local import and replaces it with `pass`.

```py
import os


def f():
    # snapshot: unused-import
    import os


del os
```

```snapshot
error[F401]: `os` imported but unused
 --> src/mdtest_snippet.py:6:12
  |
6 |     import os
  |            ^^
help: Remove unused import: `os`
  |
5 |     # snapshot: unused-import
  -     import os
6 +     pass
7 |
  |
```

## Unused relative future feature

```toml
target-version = "py315"
lint.select = ["F401"]
```

In Python 3.15, a relative `.__future__` import is treated as an ordinary import, and its unused
binding is reported.

```py
# snapshot: unused-import
from .__future__ import division
```

```snapshot
error[F401]: `.__future__.division` imported but unused
 --> src/mdtest_snippet.py:2:25
  |
2 | from .__future__ import division
  |                         ^^^^^^^^
help: Remove unused import: `.__future__.division`
  |
1 | # snapshot: unused-import
  - from .__future__ import division
  |
```

## Semicolon-separated imports

```toml
target-version = "py315"
lint.select = ["F401"]
```

Deleting an unused import at the start of a semicolon-separated line preserves the following
statement, including when extra spaces separate the statements.

<!-- fmt:off -->

```py
if True:
    # snapshot: unused-import
    import foo1; x = 1
    # snapshot: unused-import
    import foo2;     x = 1

```

```snapshot
error[F401]: `foo1` imported but unused
 --> src/mdtest_snippet.py:3:12
  |
3 |     import foo1; x = 1
  |            ^^^^
help: Remove unused import: `foo1`
  |
2 |     # snapshot: unused-import
  -     import foo1; x = 1
3 +     x = 1
4 |     # snapshot: unused-import
  |


error[F401]: `foo2` imported but unused
 --> src/mdtest_snippet.py:5:12
  |
5 |     import foo2;     x = 1
  |            ^^^^
help: Remove unused import: `foo2`
  |
4 |     # snapshot: unused-import
  -     import foo2;     x = 1
5 +     x = 1
6 |
  |
```

<!-- fmt:on -->

An import between two statements is removed while both surrounding statements remain.

<!-- fmt:off -->

```py
if True:
    # snapshot: unused-import
    x = 1; import foo8; x = 1
    # snapshot: unused-import
    x = 1;     import foo9;     x = 1

```

```snapshot
error[F401]: `foo8` imported but unused
 --> src/mdtest_snippet.py:9:19
  |
9 |     x = 1; import foo8; x = 1
  |                   ^^^^
help: Remove unused import: `foo8`
   |
8  |     # snapshot: unused-import
   -     x = 1; import foo8; x = 1
9  +     x = 1; x = 1
10 |     # snapshot: unused-import
   |


error[F401]: `foo9` imported but unused
  --> src/mdtest_snippet.py:11:23
   |
11 |     x = 1;     import foo9;     x = 1
   |                       ^^^^
help: Remove unused import: `foo9`
   |
10 |     # snapshot: unused-import
   -     x = 1;     import foo9;     x = 1
11 +     x = 1;     x = 1
   |
```

<!-- fmt:on -->
