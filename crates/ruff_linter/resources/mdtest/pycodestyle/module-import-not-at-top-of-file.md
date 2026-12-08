# `module-import-not-at-top-of-file` (`E402`)

```toml
target-version = "py315"
lint.select = ["E402"]
lint.preview = true
```

## Import after a module docstring

In preview, the unsafe fix moves a late import just after the module docstring.

```py
"""module docstring"""

print("something")

# snapshot: module-import-not-at-top-of-file
import os
```

```snapshot
error[E402]: Module level import not at top of file
 --> src/mdtest_snippet.py:6:1
  |
6 | import os
  | ^^^^^^^^^
help: Move module level imports to top of file
  |
1 | """module docstring"""
2 + import os
3 |
4 | print("something")
5 |
6 | # snapshot: module-import-not-at-top-of-file
  - import os
  |
note: This is an unsafe fix and may change runtime behavior
```

## Import after a future import

A late ordinary import is moved after the existing future import.

```py
from __future__ import annotations

print("something")

# snapshot: module-import-not-at-top-of-file
import os
```

```snapshot
error[E402]: Module level import not at top of file
 --> src/mdtest_snippet.py:6:1
  |
6 | import os
  | ^^^^^^^^^
help: Move module level imports to top of file
  |
1 | from __future__ import annotations
2 + import os
3 |
4 | print("something")
5 |
6 | # snapshot: module-import-not-at-top-of-file
  - import os
  |
note: This is an unsafe fix and may change runtime behavior
```

## Import after a shebang

A shebang remains the first physical line when the late import is moved.

```py
#!/usr/bin/python3

print("something")

# snapshot: module-import-not-at-top-of-file
import os
```

```snapshot
error[E402]: Module level import not at top of file
 --> src/mdtest_snippet.py:6:1
  |
6 | import os
  | ^^^^^^^^^
help: Move module level imports to top of file
  |
2 |
3 + import os
4 | print("something")
5 |
6 | # snapshot: module-import-not-at-top-of-file
  - import os
  |
note: This is an unsafe fix and may change runtime behavior
```

## Shebang, docstring, and future import

With all three present, the import is inserted after the future import.

```py
#!/usr/bin/python3

"""docstring"""

from __future__ import annotations

print("something")

# snapshot: module-import-not-at-top-of-file
import os
```

```snapshot
error[E402]: Module level import not at top of file
  --> src/mdtest_snippet.py:10:1
   |
10 | import os
   | ^^^^^^^^^
help: Move module level imports to top of file
   |
5  | from __future__ import annotations
6  + import os
7  |
8  | print("something")
9  |
10 | # snapshot: module-import-not-at-top-of-file
   - import os
   |
note: This is an unsafe fix and may change runtime behavior
```

## Comments on moved imports

The fix moves each late import ahead of executable code while retaining comments attached to
the import or its parenthesized members.

```py
import os

print("something")
```

The ordinary late import is moved before the existing import.

```py
# snapshot: module-import-not-at-top-of-file
import last
```

```snapshot
error[E402]: Module level import not at top of file
 --> src/mdtest_snippet.py:5:1
  |
5 | import last
  | ^^^^^^^^^^^
help: Move module level imports to top of file
  |
1 + import last
2 | import os
3 |
4 | print("something")
5 | # snapshot: module-import-not-at-top-of-file
  - import last
6 | # snapshot: module-import-not-at-top-of-file
  |
note: This is an unsafe fix and may change runtime behavior
```

An inline comment moves with its import.

```py
# snapshot: module-import-not-at-top-of-file
import late  # comment-late
```

```snapshot
error[E402]: Module level import not at top of file
 --> src/mdtest_snippet.py:7:1
  |
7 | import late  # comment-late
  | ^^^^^^^^^^^
help: Move module level imports to top of file
  |
1 + import late  # comment-late
2 | import os
--------------------------------------------------------------------------------
7 | # snapshot: module-import-not-at-top-of-file
  - import late  # comment-late
8 | # snapshot: module-import-not-at-top-of-file
  |
note: This is an unsafe fix and may change runtime behavior
```

A comment on the opening parenthesis stays attached.

<!-- fmt:off -->

```py
# snapshot: module-import-not-at-top-of-file
from late_paren1 import (  # comment-late_paren1
    value
)

```

```snapshot
error[E402]: Module level import not at top of file
  --> src/mdtest_snippet.py:9:1
   |
 9 | / from late_paren1 import (  # comment-late_paren1
10 | |     value
11 | | )
   | |_^
help: Move module level imports to top of file
   |
1  + from late_paren1 import (  # comment-late_paren1
2  +     value
3  + )
4  | import os
--------------------------------------------------------------------------------
11 | # snapshot: module-import-not-at-top-of-file
   - from late_paren1 import (  # comment-late_paren1
   -     value
   - )
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A comment on an imported member is preserved.

<!-- fmt:off -->

```py
# snapshot: module-import-not-at-top-of-file
from late_paren2 import (
    value  # comment-late_paren2
)

```

```snapshot
error[E402]: Module level import not at top of file
  --> src/mdtest_snippet.py:14:1
   |
14 | / from late_paren2 import (
15 | |     value  # comment-late_paren2
16 | | )
   | |_^
help: Move module level imports to top of file
   |
1  + from late_paren2 import (
2  +     value  # comment-late_paren2
3  + )
4  | import os
--------------------------------------------------------------------------------
16 | # snapshot: module-import-not-at-top-of-file
   - from late_paren2 import (
   -     value  # comment-late_paren2
   - )
17 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A comment on the closing parenthesis is preserved.

<!-- fmt:off -->

```py
# snapshot: module-import-not-at-top-of-file
from late_paren3 import (
    value
)  # comment-late_paren3

```

```snapshot
error[E402]: Module level import not at top of file
  --> src/mdtest_snippet.py:19:1
   |
19 | / from late_paren3 import (
20 | |     value
21 | | )  # comment-late_paren3
   | |_^
help: Move module level imports to top of file
   |
1  + from late_paren3 import (
2  +     value
3  + )  # comment-late_paren3
4  | import os
--------------------------------------------------------------------------------
21 | # snapshot: module-import-not-at-top-of-file
   - from late_paren3 import (
   -     value
   - )  # comment-late_paren3
22 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Comments on individual members also move with a multiline import.

```py
# snapshot: module-import-not-at-top-of-file
from late_paren4 import (
    value1,
    value2,  # comment-late_paren4
    value3,
)
```

```snapshot
error[E402]: Module level import not at top of file
  --> src/mdtest_snippet.py:24:1
   |
24 | / from late_paren4 import (
25 | |     value1,
26 | |     value2,  # comment-late_paren4
27 | |     value3,
28 | | )
   | |_^
help: Move module level imports to top of file
   |
1  + from late_paren4 import (
2  +     value1,
3  +     value2,  # comment-late_paren4
4  +     value3,
5  + )
6  | import os
--------------------------------------------------------------------------------
28 | # snapshot: module-import-not-at-top-of-file
   - from late_paren4 import (
   -     value1,
   -     value2,  # comment-late_paren4
   -     value3,
   - )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Imports after environment setup

```toml
target-version = "py315"
lint.select = ["E402"]
```

### Environment variables

Changes to environment variables before an import are accepted in both stable and preview modes.

```py
import os

os.environ["WORLD_SIZE"] = "1"
os.putenv("CUDA_VISIBLE_DEVICES", "4")
del os.environ["WORLD_SIZE"]

import torch
```

### Optional test dependencies

`pytest.importorskip` can check an optional dependency before subsequent imports.

```py
import pytest

pytest.importorskip("foo.bar")

import re
from sys import version

from numpy import *
```

### Updating the import path

Updating `sys.path` before importing a package is accepted.

```py
import os
import sys

sys.path += [os.path.dirname(__file__)]
sys.path += ["../"]

from package import module
```

### Adding a site directory

Adding a site directory before importing the package installed there is accepted.

```py
# Issue: https://github.com/astral-sh/ruff/issues/16247#event-16362806498

import os
import site
import sys
import sysconfig

site.addsitedir(
    os.path.join(
        os.path.dirname(os.path.dirname(__file__)),
        sysconfig.get_path("purelib", vars={"base": "."}),
    )
)

from mypkg.__main__ import main

if __name__ == "__main__":
    sys.argv[0] = sys.argv[0].removesuffix(".py")
    sys.exit(main())
```
