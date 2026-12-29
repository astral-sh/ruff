# Import aliases (`PLC0414`, `PLR0402`)

```toml
target-version = "py315"
lint.select = ["PLR0402", "PLC0414"]
```

## Repeating the imported name

An alias that repeats the imported name doesn't change the binding. Removing it can change
whether a type checker treats the import as a re-export, so the fix is unsafe.

```py
import collections as collections  # snapshot: useless-import-alias
from collections import OrderedDict as OrderedDict  # snapshot: useless-import-alias
from collections import OrderedDict as o_dict
```

```snapshot
error[PLC0414]: Import alias does not rename original package
 --> src/mdtest_snippet.py:1:8
  |
1 | import collections as collections  # snapshot: useless-import-alias
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove import alias
  |
  - import collections as collections  # snapshot: useless-import-alias
1 + import collections  # snapshot: useless-import-alias
2 | from collections import OrderedDict as OrderedDict  # snapshot: useless-import-alias
  |
note: This is an unsafe fix and may change runtime behavior

error[PLC0414]: Import alias does not rename original package
 --> src/mdtest_snippet.py:2:25
  |
2 | from collections import OrderedDict as OrderedDict  # snapshot: useless-import-alias
  |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove import alias
  |
1 | import collections as collections  # snapshot: useless-import-alias
  - from collections import OrderedDict as OrderedDict  # snapshot: useless-import-alias
2 + from collections import OrderedDict  # snapshot: useless-import-alias
3 | from collections import OrderedDict as o_dict
  |
note: This is an unsafe fix and may change runtime behavior
```

## Importing a submodule

In `import os.path as path`, removing the alias would bind `os` instead of `path`. A
`from` import preserves the local name.

```py
import os.path as path  # snapshot: manual-from-import
import os.path as p
```

```snapshot
error[PLR0402]: Use `from os import path` in lieu of alias
 --> src/mdtest_snippet.py:1:8
  |
1 | import os.path as path  # snapshot: manual-from-import
  |        ^^^^^^^^^^^^^^^
help: Replace with `from os import path`
  |
  - import os.path as path  # snapshot: manual-from-import
1 + from os import path  # snapshot: manual-from-import
2 | import os.path as p
  |
```

We can apply the same fix to a more deeply nested module. We still report the alias when the
statement imports `sys` too, but replacing the whole statement would lose that import.

```py
import foo.bar.foobar as foobar  # snapshot: manual-from-import
import foo.bar.foobar as foobar, sys  # snapshot: manual-from-import
```

```snapshot
error[PLR0402]: Use `from foo.bar import foobar` in lieu of alias
 --> src/mdtest_snippet.py:3:8
  |
3 | import foo.bar.foobar as foobar  # snapshot: manual-from-import
  |        ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `from foo.bar import foobar`
  |
2 | import os.path as p
  - import foo.bar.foobar as foobar  # snapshot: manual-from-import
3 + from foo.bar import foobar  # snapshot: manual-from-import
4 | import foo.bar.foobar as foobar, sys  # snapshot: manual-from-import
  |

error[PLR0402]: Use `from foo.bar import foobar` in lieu of alias
 --> src/mdtest_snippet.py:4:8
  |
4 | import foo.bar.foobar as foobar, sys  # snapshot: manual-from-import
  |        ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `from foo.bar import foobar`
```

An alias that changes only the case of the name still introduces a different binding.

```py
import os
import os as OS
from sys import version
```

## Relative imports

We compare the alias with the imported name, regardless of how many levels the relative
import crosses.

```py
from . import bar as bar  # snapshot: useless-import-alias
from . import bar as Bar
from . import bar
from ..foo import bar as bar  # snapshot: useless-import-alias
from ..foo.bar import foobar as foobar  # snapshot: useless-import-alias
from ..foo.bar import foobar as anotherfoobar
```

```snapshot
error[PLC0414]: Import alias does not rename original package
 --> src/mdtest_snippet.py:1:15
  |
1 | from . import bar as bar  # snapshot: useless-import-alias
  |               ^^^^^^^^^^
help: Remove import alias
  |
  - from . import bar as bar  # snapshot: useless-import-alias
1 + from . import bar  # snapshot: useless-import-alias
2 | from . import bar as Bar
  |
note: This is an unsafe fix and may change runtime behavior

error[PLC0414]: Import alias does not rename original package
 --> src/mdtest_snippet.py:4:19
  |
4 | from ..foo import bar as bar  # snapshot: useless-import-alias
  |                   ^^^^^^^^^^
help: Remove import alias
  |
3 | from . import bar
  - from ..foo import bar as bar  # snapshot: useless-import-alias
4 + from ..foo import bar  # snapshot: useless-import-alias
5 | from ..foo.bar import foobar as foobar  # snapshot: useless-import-alias
  |
note: This is an unsafe fix and may change runtime behavior

error[PLC0414]: Import alias does not rename original package
 --> src/mdtest_snippet.py:5:23
  |
5 | from ..foo.bar import foobar as foobar  # snapshot: useless-import-alias
  |                       ^^^^^^^^^^^^^^^^
help: Remove import alias
  |
4 | from ..foo import bar as bar  # snapshot: useless-import-alias
  - from ..foo.bar import foobar as foobar  # snapshot: useless-import-alias
5 + from ..foo.bar import foobar  # snapshot: useless-import-alias
6 | from ..foo.bar import foobar as anotherfoobar
  |
note: This is an unsafe fix and may change runtime behavior
```

Each imported name can have its own alias. We remove only the redundant one.

```py
from . import foo as foo, foo2 as bar2  # snapshot: useless-import-alias
from . import foo as bar, foo2 as foo2  # snapshot: useless-import-alias
from . import foo as bar, foo2 as bar2
```

```snapshot
error[PLC0414]: Import alias does not rename original package
 --> src/mdtest_snippet.py:7:15
  |
7 | from . import foo as foo, foo2 as bar2  # snapshot: useless-import-alias
  |               ^^^^^^^^^^
help: Remove import alias
  |
6 | from ..foo.bar import foobar as anotherfoobar
  - from . import foo as foo, foo2 as bar2  # snapshot: useless-import-alias
7 + from . import foo, foo2 as bar2  # snapshot: useless-import-alias
8 | from . import foo as bar, foo2 as foo2  # snapshot: useless-import-alias
  |
note: This is an unsafe fix and may change runtime behavior

error[PLC0414]: Import alias does not rename original package
 --> src/mdtest_snippet.py:8:27
  |
8 | from . import foo as bar, foo2 as foo2  # snapshot: useless-import-alias
  |                           ^^^^^^^^^^^^
help: Remove import alias
  |
7 | from . import foo as foo, foo2 as bar2  # snapshot: useless-import-alias
  - from . import foo as bar, foo2 as foo2  # snapshot: useless-import-alias
8 + from . import foo as bar, foo2  # snapshot: useless-import-alias
9 | from . import foo as bar, foo2 as bar2
  |
note: This is an unsafe fix and may change runtime behavior
```

The same check applies to absolute imports. The depth of a relative import on its own doesn't
trigger either rule.

```py
from foo.bar import foobar as foobar  # snapshot: useless-import-alias
from foo.bar import foobar as foo
from .foo.bar import f as foobar
from ............a import b
```

```snapshot
error[PLC0414]: Import alias does not rename original package
  --> src/mdtest_snippet.py:10:21
   |
10 | from foo.bar import foobar as foobar  # snapshot: useless-import-alias
   |                     ^^^^^^^^^^^^^^^^
help: Remove import alias
   |
9  | from . import foo as bar, foo2 as bar2
   - from foo.bar import foobar as foobar  # snapshot: useless-import-alias
10 + from foo.bar import foobar  # snapshot: useless-import-alias
11 | from foo.bar import foobar as foo
   |
note: This is an unsafe fix and may change runtime behavior
```
