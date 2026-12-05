# `deprecated-mock-import` (`UP026`)

```toml
target-version = "py315"

[lint]
select = ["UP026"]
```

## Only the original module listed

When `unittest` is absent from `__lazy_modules__`, the replacement would make the import eager, so
the diagnostic has no fix.

```py
__lazy_modules__ = ["mock"]
import mock  # snapshot: deprecated-mock-import
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
 --> src/mdtest_snippet.py:2:8
  |
2 | import mock  # snapshot: deprecated-mock-import
  |        ^^^^
help: Import from `unittest.mock` instead
```

## Splitting an import with one replacement module listed

Listing `unittest` preserves laziness for `mock`, but the fix would make `patch` eager because
`unittest.mock` is not listed. The diagnostic has no fix.

```py
__lazy_modules__ = ["mock", "unittest"]
from mock import mock, patch  # snapshot: deprecated-mock-import
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
 --> src/mdtest_snippet.py:2:1
  |
2 | from mock import mock, patch  # snapshot: deprecated-mock-import
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
```

## Explicit lazy imports

The replacement imports retain `lazy`, including when a `from` import is split.

```py
lazy from mock import mock, patch  # snapshot: deprecated-mock-import
lazy import mock  # snapshot: deprecated-mock-import
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
 --> src/mdtest_snippet.py:1:1
  |
1 | lazy from mock import mock, patch  # snapshot: deprecated-mock-import
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
  |
  - lazy from mock import mock, patch  # snapshot: deprecated-mock-import
1 + lazy from unittest.mock import patch
2 + lazy from unittest import mock  # snapshot: deprecated-mock-import
3 | lazy import mock  # snapshot: deprecated-mock-import
  |


error[UP026]: `mock` is deprecated, use `unittest.mock`
 --> src/mdtest_snippet.py:2:13
  |
2 | lazy import mock  # snapshot: deprecated-mock-import
  |             ^^^^
help: Import from `unittest.mock` instead
  |
1 | lazy from mock import mock, patch  # snapshot: deprecated-mock-import
  - lazy import mock  # snapshot: deprecated-mock-import
2 + lazy from unittest import mock  # snapshot: deprecated-mock-import
  |
```

## Eager imports and attribute access

The safe fix replaces eager imports of the third-party `mock` package with imports from `unittest.mock`.

```py
if True:
    # snapshot: deprecated-mock-import
    import mock
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
 --> src/mdtest_snippet.py:3:12
  |
3 |     import mock
  |            ^^^^
help: Import from `unittest.mock` instead
  |
2 |     # snapshot: deprecated-mock-import
  -     import mock
3 +     from unittest import mock
4 | if True:
  |
```

When an import also contains another module, that module remains in its own import statement.

```py
if True:
    # snapshot: deprecated-mock-import
    import mock, sys
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
 --> src/mdtest_snippet.py:6:12
  |
6 |     import mock, sys
  |            ^^^^
help: Import from `unittest.mock` instead
  |
5 |     # snapshot: deprecated-mock-import
  -     import mock, sys
6 +     import sys
7 +     from unittest import mock
8 | if True:
  |
```

Wildcard and dotted imports are rewritten to their corresponding standard-library form.

```py
if True:
    # snapshot: deprecated-mock-import
    from mock import *
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
 --> src/mdtest_snippet.py:9:5
  |
9 |     from mock import *
  |     ^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
8  |     # snapshot: deprecated-mock-import
   -     from mock import *
9  +     from unittest.mock import *
10 | # snapshot: deprecated-mock-import
   |
```

```py
# snapshot: deprecated-mock-import
import mock.mock
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:11:8
   |
11 | import mock.mock
   |        ^^^^^^^^^
help: Import from `unittest.mock` instead
   |
10 | # snapshot: deprecated-mock-import
   - import mock.mock
11 + from unittest import mock
12 | # snapshot: deprecated-mock-import
   |
```

Other modules and following source statements are preserved.

```py
# snapshot: deprecated-mock-import
import contextlib, mock, sys
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:13:20
   |
13 | import contextlib, mock, sys
   |                    ^^^^
help: Import from `unittest.mock` instead
   |
12 | # snapshot: deprecated-mock-import
   - import contextlib, mock, sys
13 + import contextlib, sys
14 + from unittest import mock
15 | # snapshot: deprecated-mock-import
   |
```

```py
# snapshot: deprecated-mock-import
import mock, sys

x = "This code should be preserved one line below the mock"
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:15:8
   |
15 | import mock, sys
   |        ^^^^
help: Import from `unittest.mock` instead
   |
14 | # snapshot: deprecated-mock-import
   - import mock, sys
15 + import sys
16 + from unittest import mock
17 |
   |
```

Importing `mock` from the package becomes an import from `unittest`.

```py
# snapshot: deprecated-mock-import
from mock import mock
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:19:1
   |
19 | from mock import mock
   | ^^^^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
18 | # snapshot: deprecated-mock-import
   - from mock import mock
19 + from unittest import mock
20 | # snapshot: deprecated-mock-import
   |
```

When other members share the import, they remain imported from `unittest.mock`. A trailing comma
is preserved.

```py
# snapshot: deprecated-mock-import
from mock import (
    mock,
    a,
    b,
    c,
)
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:21:1
   |
21 | / from mock import (
22 | |     mock,
23 | |     a,
24 | |     b,
25 | |     c,
26 | | )
   | |_^
help: Import from `unittest.mock` instead
   |
20 | # snapshot: deprecated-mock-import
   - from mock import (
   -     mock,
21 + from unittest.mock import (
22 |     a,
23 |     b,
24 |     c,
25 | )
26 + from unittest import mock
27 | # snapshot: deprecated-mock-import
   |
```

```py
# snapshot: deprecated-mock-import
from mock import (
    a,
    b,
    c,
    mock,
)
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:28:1
   |
28 | / from mock import (
29 | |     a,
30 | |     b,
31 | |     c,
32 | |     mock,
33 | | )
   | |_^
help: Import from `unittest.mock` instead
   |
27 | # snapshot: deprecated-mock-import
   - from mock import (
28 + from unittest.mock import (
29 |     a,
30 |     b,
31 |     c,
   -     mock,
32 | )
33 + from unittest import mock
34 |
   |
```

An import without a trailing comma remains without one after removing `mock`.

<!-- fmt:off -->

```py

# snapshot: deprecated-mock-import
from mock import (
    mock,
    a,
    b,
    c
)
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:36:1
   |
36 | / from mock import (
37 | |     mock,
38 | |     a,
39 | |     b,
40 | |     c
41 | | )
   | |_^
help: Import from `unittest.mock` instead
   |
35 | # snapshot: deprecated-mock-import
   - from mock import (
   -     mock,
36 + from unittest.mock import (
37 |     a,
38 |     b,
39 |     c
40 | )
41 + from unittest import mock
42 | # snapshot: deprecated-mock-import
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: deprecated-mock-import
from mock import (
    a,
    b,
    c,
    mock
)
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:43:1
   |
43 | / from mock import (
44 | |     a,
45 | |     b,
46 | |     c,
47 | |     mock
48 | | )
   | |_^
help: Import from `unittest.mock` instead
   |
42 | # snapshot: deprecated-mock-import
   - from mock import (
43 + from unittest.mock import (
44 |     a,
45 |     b,
   -     c,
   -     mock
46 +     c
47 | )
48 + from unittest import mock
49 | # snapshot: deprecated-mock-import
   |
```

<!-- fmt:on -->

```py
# snapshot: deprecated-mock-import
from mock import mock, a, b, c
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:50:1
   |
50 | from mock import mock, a, b, c
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
49 | # snapshot: deprecated-mock-import
   - from mock import mock, a, b, c
50 + from unittest.mock import a, b, c
51 + from unittest import mock
52 | # snapshot: deprecated-mock-import
   |
```

```py
# snapshot: deprecated-mock-import
from mock import a, b, c, mock
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:52:1
   |
52 | from mock import a, b, c, mock
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
51 | # snapshot: deprecated-mock-import
   - from mock import a, b, c, mock
52 + from unittest.mock import a, b, c
53 + from unittest import mock
54 | if True:
   |
```

Indented imports receive the same member split.

<!-- fmt:off -->

```py
if True:
    if False:
        # snapshot: deprecated-mock-import
        from mock import (
            mock,
            a,
            b,
            c
        )
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:56:9
   |
56 | /         from mock import (
57 | |             mock,
58 | |             a,
59 | |             b,
60 | |             c
61 | |         )
   | |_________^
help: Import from `unittest.mock` instead
   |
55 |         # snapshot: deprecated-mock-import
   -         from mock import (
   -             mock,
56 +         from unittest.mock import (
57 |             a,
58 |             b,
59 |             c
60 |         )
61 +         from unittest import mock
62 | # OK
   |
```

<!-- fmt:on -->

An unrelated import is accepted. Repeated imports of `mock` each receive a diagnostic for the same
rewritten statement.

```py
# OK
import os, io

# snapshot: deprecated-mock-import
# error: 14 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
import mock, mock
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:67:8
   |
67 | import mock, mock
   |        ^^^^
help: Import from `unittest.mock` instead
   |
66 | # error: 14 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
   - import mock, mock
67 + from unittest import mock
68 + from unittest import mock
69 | # snapshot: deprecated-mock-import
   |
```

Import aliases are preserved.

```py
# snapshot: deprecated-mock-import
import mock as foo
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:69:8
   |
69 | import mock as foo
   |        ^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
68 | # snapshot: deprecated-mock-import
   - import mock as foo
69 + from unittest import mock as foo
70 | # snapshot: deprecated-mock-import
   |
```

```py
# snapshot: deprecated-mock-import
from mock import mock as foo
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:71:1
   |
71 | from mock import mock as foo
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
70 | # snapshot: deprecated-mock-import
   - from mock import mock as foo
71 + from unittest import mock as foo
72 | if True:
   |
```

Multiple aliases are emitted as separate imports, and unrelated modules remain in place.

```py
if True:
    # snapshot: deprecated-mock-import
    # error: 25 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
    # error: 38 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
    import mock as foo, mock as bar, mock

    # snapshot: deprecated-mock-import
    # error: 25 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
    # error: 38 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
    import mock as foo, mock as bar, mock, os
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:76:12
   |
76 |     import mock as foo, mock as bar, mock
   |            ^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
75 |     # error: 38 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
   -     import mock as foo, mock as bar, mock
76 +     from unittest import mock as foo
77 +     from unittest import mock as bar
78 +     from unittest import mock
79 |
   |


error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:81:12
   |
81 |     import mock as foo, mock as bar, mock, os
   |            ^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
80 |     # error: 38 [deprecated-mock-import] "`mock` is deprecated, use `unittest.mock`"
   -     import mock as foo, mock as bar, mock, os
81 +     import os
82 +     from unittest import mock as foo
83 +     from unittest import mock as bar
84 +     from unittest import mock
85 | if True:
   |
```

```py
if True:
    # snapshot: deprecated-mock-import
    from mock import mock as foo, mock as bar, mock
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:84:5
   |
84 |     from mock import mock as foo, mock as bar, mock
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `unittest.mock` instead
   |
83 |     # snapshot: deprecated-mock-import
   -     from mock import mock as foo, mock as bar, mock
84 +     from unittest import mock as foo
85 +     from unittest import mock as bar
86 +     from unittest import mock
87 | # OK.
   |
```

The public `mock.Mock()` access is accepted; a redundant `mock.mock.Mock()` access is simplified.

```py
# OK.
x = mock.Mock()

# snapshot: deprecated-mock-import
x = mock.mock.Mock()
```

```snapshot
error[UP026]: `mock` is deprecated, use `unittest.mock`
  --> src/mdtest_snippet.py:89:5
   |
89 | x = mock.mock.Mock()
   |     ^^^^^^^^^
help: Replace `mock.mock` with `mock`
   |
88 | # snapshot: deprecated-mock-import
   - x = mock.mock.Mock()
89 + x = mock.Mock()
   |
```
