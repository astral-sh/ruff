# `unused-suppression-comment` (`RUF100`)

```toml
target-version = "py315"
lint.select = ["RUF100", "E501", "ERA001"]
```

## Commented-out code

A `noqa` can suppress commented-out code. An unrelated code is unused, and Ruff offers separate edits for the commented-out code and its unused suppression.

<!-- fmt:off -->

```py
#import os  # noqa
#import os  # noqa: ERA001

dictionary = {
    # "key1": 123,  # noqa: ERA001
    # "key2": 456,  # noqa
    # snapshot: commented-out-code # noqa: ERA001
    # "key3": 789,
}

# snapshot: commented-out-code # noqa: ERA001
# snapshot: unused-suppression-comment # noqa: ERA001
#import os  # noqa: E501
```

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:8:5
  |
8 |     # "key3": 789,
  |     ^^^^^^^^^^^^^^
help: Remove commented-out code
  |
7 |     # snapshot: commented-out-code # noqa: ERA001
  -     # "key3": 789,
8 | }
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
  --> src/mdtest_snippet.py:13:1
   |
13 | #import os  # noqa: E501
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove commented-out code
   |
12 | # snapshot: unused-suppression-comment # noqa: ERA001
   - #import os  # noqa: E501
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:13:13
   |
13 | #import os  # noqa: E501
   |             ^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
12 | # snapshot: unused-suppression-comment # noqa: ERA001
   - #import os  # noqa: E501
13 + #import os
   |
```

<!-- fmt:on -->

## Trailing text

Removing an unused suppression keeps a following formatter directive, but drops other unrecognized trailing text.

```py
def f():
    data = 1
    # snapshot: unused-suppression-comment # noqa: ERA001
    return data  # noqa: RET504 # fmt: skip


def f():
    data = 1
    # snapshot: unused-suppression-comment # noqa: ERA001
    return data  # noqa: RET504 - intentional incorrect noqa, will be removed
```

```snapshot
error[RUF100]: Unused `noqa` directive (non-enabled: `RET504`)
 --> src/mdtest_snippet.py:4:18
  |
4 |     return data  # noqa: RET504 # fmt: skip
  |                  ^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
  |
3 |     # snapshot: unused-suppression-comment # noqa: ERA001
  -     return data  # noqa: RET504 # fmt: skip
4 +     return data  # fmt: skip
5 |
  |


error[RUF100]: Unused `noqa` directive (non-enabled: `RET504`)
  --> src/mdtest_snippet.py:10:18
   |
10 |     return data  # noqa: RET504 - intentional incorrect noqa, will be removed
   |                  ^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
9  |     # snapshot: unused-suppression-comment # noqa: ERA001
   -     return data  # noqa: RET504 - intentional incorrect noqa, will be removed
10 +     return data
   |
```

## Commented delimiters

A suppression applies to a commented-out closing or opening delimiter just as it does to other commented-out code (regression for issue #25386).

```py
# error: [commented-out-code] # noqa: ERA001
# )
# )  # noqa: ERA001

# error: [commented-out-code] # noqa: ERA001
# (
# (  # noqa: ERA001
```

## Suppressions on imports and individual aliases

An import-level suppression covers every unused alias. A suppression on an individual alias applies only to that alias.

```toml
target-version = "py315"
lint.select = ["RUF100", "F401"]
```

```py
def f():
    from typing import (  # noqa: F401
        List,
        Sequence,
    )


def f():
    from typing import (  # noqa
        List,
        Sequence,
    )


def f():
    from typing import (
        List,  # noqa: F401
        Sequence,  # noqa: F401
    )


def f():
    from typing import (
        List,  # noqa
        Sequence,  # noqa
    )


def f():
    from typing import (  # noqa
        List,
        Sequence,
    )


def f():
    from typing import Any, AnyStr  # noqa: F401


def f():
    from typing import AsyncIterable, AsyncGenerator  # noqa
```

When the import-level directive already suppresses the unused import, a second directive on the alias is unused.

```py
def f():
    from typing import (  # noqa: F401
        # snapshot: unused-suppression-comment
        Optional,  # noqa: F401
    )
```

```snapshot
error[RUF100]: Unused `noqa` directive (unused: `F401`)
  --> src/mdtest_snippet.py:45:20
   |
45 |         Optional,  # noqa: F401
   |                    ^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
44 |         # snapshot: unused-suppression-comment
   -         Optional,  # noqa: F401
45 +         Optional,
46 |     )
   |
```

```py
def f():
    from typing import (  # noqa
        # error: 20 [unused-suppression-comment] "Unused `noqa` directive (unused: `F401`)"
        Optional,  # noqa: F401
    )
```

A directive naming a disabled rule is unused whether it appears on the import or an individual alias.

```py
def f():
    from typing import (  # noqa: F401
        # snapshot: unused-suppression-comment
        Dict,  # noqa: F501
    )
```

```snapshot
error[RUF100]: Unused `noqa` directive (non-enabled: `F501`)
  --> src/mdtest_snippet.py:55:16
   |
55 |         Dict,  # noqa: F501
   |                ^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
54 |         # snapshot: unused-suppression-comment
   -         Dict,  # noqa: F501
55 +         Dict,
56 |     )
   |
```

```py
def f():
    # snapshot: unused-suppression-comment
    from typing import (  # noqa: F501
        Tuple,  # noqa: F401
    )
```

```snapshot
error[RUF100]: Unused `noqa` directive (non-enabled: `F501`)
  --> src/mdtest_snippet.py:59:27
   |
59 |     from typing import (  # noqa: F501
   |                           ^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
58 |     # snapshot: unused-suppression-comment
   -     from typing import (  # noqa: F501
59 +     from typing import (
60 |         Tuple,  # noqa: F401
   |
```

An unrelated directive suppresses neither unused import. Ruff can remove either the unused import statement or its unused directive.

```py
def f():
    # snapshot: unused-import
    # error: 35 [unused-import] "`typing.AwaitableGenerator` imported but unused"
    # snapshot: unused-suppression-comment
    from typing import Awaitable, AwaitableGenerator  # noqa: F501
```

```snapshot
error[F401]: `typing.Awaitable` imported but unused
  --> src/mdtest_snippet.py:66:24
   |
66 |     from typing import Awaitable, AwaitableGenerator  # noqa: F501
   |                        ^^^^^^^^^
help: Remove unused import
   |
65 |     # snapshot: unused-suppression-comment
   -     from typing import Awaitable, AwaitableGenerator  # noqa: F501
66 +     pass  # noqa: F501
   |


error[RUF100]: Unused `noqa` directive (non-enabled: `F501`)
  --> src/mdtest_snippet.py:66:55
   |
66 |     from typing import Awaitable, AwaitableGenerator  # noqa: F501
   |                                                       ^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
65 |     # snapshot: unused-suppression-comment
   -     from typing import Awaitable, AwaitableGenerator  # noqa: F501
66 +     from typing import Awaitable, AwaitableGenerator
   |
```

## File-level suppression

A file-level suppression can disable unused-suppression diagnostics while other rules remain selected.

```toml
target-version = "py315"
lint.select = ["RUF100", "F401"]
```

```py
# ruff: noqa: RUF100

import os  # noqa: F401

print(os.sep)
```

## Blanket and code-specific directives

Ruff removes unused blanket directives and preserves a following comment only when it begins with
its own `#`. A blanket directive attached to `print(a)` remains in use because it suppresses `F821`.

```toml
target-version = "py315"
lint.select = ["RUF100", "E501", "F821"]
```

```py
# snapshot: unused-suppression-comment
print()  # noqa
# snapshot: unused-suppression-comment
print()  # noqa # comment
# snapshot: unused-suppression-comment
print()  # noqa  # comment
# snapshot: unused-suppression-comment
print()  # noqa comment
# error: [unused-suppression-comment]
print()  # noqa  comment
print(a)  # noqa
print(a)  # noqa # comment
print(a)  # noqa  # comment
print(a)  # noqa comment
print(a)  # noqa  comment
```

```snapshot
error[RUF100]: Unused blanket `noqa` directive
 --> src/mdtest_snippet.py:2:10
  |
2 | print()  # noqa
  |          ^^^^^^
help: Remove unused `noqa` directive
  |
1 | # snapshot: unused-suppression-comment
  - print()  # noqa
2 + print()
3 | # snapshot: unused-suppression-comment
  |


error[RUF100]: Unused blanket `noqa` directive
 --> src/mdtest_snippet.py:4:10
  |
4 | print()  # noqa # comment
  |          ^^^^^^
help: Remove unused `noqa` directive
  |
3 | # snapshot: unused-suppression-comment
  - print()  # noqa # comment
4 + print()  # comment
5 | # snapshot: unused-suppression-comment
  |


error[RUF100]: Unused blanket `noqa` directive
 --> src/mdtest_snippet.py:6:10
  |
6 | print()  # noqa  # comment
  |          ^^^^^^
help: Remove unused `noqa` directive
  |
5 | # snapshot: unused-suppression-comment
  - print()  # noqa  # comment
6 + print()  # comment
7 | # snapshot: unused-suppression-comment
  |


error[RUF100]: Unused blanket `noqa` directive
 --> src/mdtest_snippet.py:8:10
  |
8 | print()  # noqa comment
  |          ^^^^^^
help: Remove unused `noqa` directive
  |
7 | # snapshot: unused-suppression-comment
  - print()  # noqa comment
8 + print()
9 | # error: [unused-suppression-comment]
  |
```

A code-specific directive is removed when none of its selected rules reports a diagnostic. A
trailing comment remains only when it begins with a second `#`.

```py
# snapshot: unused-suppression-comment
# noqa: E501, F821
# snapshot: unused-suppression-comment
# noqa: E501, F821 # comment
# snapshot: unused-suppression-comment
print()  # noqa: E501, F821
# snapshot: unused-suppression-comment
print()  # noqa: E501, F821 # comment
# snapshot: unused-suppression-comment
print()  # noqa: E501, F821  # comment
# snapshot: unused-suppression-comment
print()  # noqa: E501, F821 comment
# error: [unused-suppression-comment]
print()  # noqa: E501, F821  comment
```

```snapshot
error[RUF100]: Unused `noqa` directive (unused: `E501`, `F821`)
  --> src/mdtest_snippet.py:17:1
   |
17 | # noqa: E501, F821
   | ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
16 | # snapshot: unused-suppression-comment
   - # noqa: E501, F821
17 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`, `F821`)
  --> src/mdtest_snippet.py:19:1
   |
19 | # noqa: E501, F821 # comment
   | ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
18 | # snapshot: unused-suppression-comment
   - # noqa: E501, F821 # comment
19 + # comment
20 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`, `F821`)
  --> src/mdtest_snippet.py:21:10
   |
21 | print()  # noqa: E501, F821
   |          ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
20 | # snapshot: unused-suppression-comment
   - print()  # noqa: E501, F821
21 + print()
22 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`, `F821`)
  --> src/mdtest_snippet.py:23:10
   |
23 | print()  # noqa: E501, F821 # comment
   |          ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
22 | # snapshot: unused-suppression-comment
   - print()  # noqa: E501, F821 # comment
23 + print()  # comment
24 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`, `F821`)
  --> src/mdtest_snippet.py:25:10
   |
25 | print()  # noqa: E501, F821  # comment
   |          ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
24 | # snapshot: unused-suppression-comment
   - print()  # noqa: E501, F821  # comment
25 + print()  # comment
26 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`, `F821`)
  --> src/mdtest_snippet.py:27:10
   |
27 | print()  # noqa: E501, F821 comment
   |          ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
26 | # snapshot: unused-suppression-comment
   - print()  # noqa: E501, F821 comment
27 + print()
28 | # error: [unused-suppression-comment]
   |
```

When only `F821` is used, Ruff removes `E501` and retains `F821`, normalizing malformed separators while preserving any suffix.

```py
# snapshot: unused-suppression-comment
print(a)  # noqa: E501, F821
# snapshot: unused-suppression-comment
print(a)  # noqa: E501, F821 # comment
# snapshot: unused-suppression-comment
print(a)  # noqa: E501, F821  # comment
# snapshot: unused-suppression-comment
print(a)  # noqa: E501, F821 comment
# snapshot: unused-suppression-comment
print(a)  # noqa: E501, F821  comment
# snapshot: unused-suppression-comment
print(a)  # noqa: E501,,F821  comment
# snapshot: unused-suppression-comment
print(a)  # noqa: E501, ,F821  comment
# snapshot: unused-suppression-comment
print(a)  # noqa: E501 F821  comment
```

```snapshot
error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:31:11
   |
31 | print(a)  # noqa: E501, F821
   |           ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
30 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501, F821
31 + print(a)  # noqa: F821
32 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:33:11
   |
33 | print(a)  # noqa: E501, F821 # comment
   |           ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
32 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501, F821 # comment
33 + print(a)  # noqa: F821 # comment
34 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:35:11
   |
35 | print(a)  # noqa: E501, F821  # comment
   |           ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
34 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501, F821  # comment
35 + print(a)  # noqa: F821  # comment
36 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:37:11
   |
37 | print(a)  # noqa: E501, F821 comment
   |           ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
36 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501, F821 comment
37 + print(a)  # noqa: F821 comment
38 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:39:11
   |
39 | print(a)  # noqa: E501, F821  comment
   |           ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
38 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501, F821  comment
39 + print(a)  # noqa: F821  comment
40 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:41:11
   |
41 | print(a)  # noqa: E501,,F821  comment
   |           ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
40 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501,,F821  comment
41 + print(a)  # noqa: F821  comment
42 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:43:11
   |
43 | print(a)  # noqa: E501, ,F821  comment
   |           ^^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
42 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501, ,F821  comment
43 + print(a)  # noqa: F821  comment
44 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:45:11
   |
45 | print(a)  # noqa: E501 F821  comment
   |           ^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
44 | # snapshot: unused-suppression-comment
   - print(a)  # noqa: E501 F821  comment
45 + print(a)  # noqa: F821  comment
46 | # error: 7 [undefined-name] "Undefined name `a`"
   |
```

A directive later in a comment containing Unicode is found and removed independently of the earlier text.

```py
# error: 7 [undefined-name] "Undefined name `a`"
# snapshot: unused-suppression-comment
print(a)  # comment with unicode µ    # noqa: E501
# snapshot: unused-suppression-comment
print(a)  # comment with unicode µ    # noqa: E501, F821
```

```snapshot
error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:48:39
   |
48 | print(a)  # comment with unicode µ    # noqa: E501
   |                                       ^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
47 | # snapshot: unused-suppression-comment
   - print(a)  # comment with unicode µ    # noqa: E501
48 + print(a)  # comment with unicode µ
49 | # snapshot: unused-suppression-comment
   |


error[RUF100]: Unused `noqa` directive (unused: `E501`)
  --> src/mdtest_snippet.py:50:39
   |
50 | print(a)  # comment with unicode µ    # noqa: E501, F821
   |                                       ^^^^^^^^^^^^^^^^^^
help: Remove unused `noqa` directive
   |
49 | # snapshot: unused-suppression-comment
   - print(a)  # comment with unicode µ    # noqa: E501, F821
50 + print(a)  # comment with unicode µ    # noqa: F821
   |
```

## Suppression on one alias in a multiline import

Suppressing `F401` on one alias leaves the other unused alias reportable. Its safe fix keeps the
suppressed `Mapping` import but reindents the closing parenthesis after removing `Union`.

```toml
target-version = "py315"
lint.select = ["RUF100", "F401"]
```

<!-- fmt:off -->

```py
def f():
    # This should ignore the first error.
    from typing import (
        Mapping,  # noqa: F401
        Union,  # snapshot: unused-import
    )


pass

```

```snapshot
error[F401]: `typing.Union` imported but unused
 --> src/mdtest_snippet.py:5:9
  |
5 |         Union,  # snapshot: unused-import
  |         ^^^^^
help: Remove unused import: `typing.Union`
  |
4 |         Mapping,  # noqa: F401
  -         Union,  # snapshot: unused-import
  -     )
5 +         )
6 |
  |
```

<!-- fmt:on -->

## A per-file ignore makes a directive unnecessary

A `noqa: F401` is unused when `F401` is already ignored for that filename.

```toml
target-version = "py315"
lint.select = ["RUF100", "F401"]
lint.per-file-ignores = { "RUF100_2.py" = ["F401"] }
```

`RUF100_2.py`:

```py
# snapshot: unused-suppression-comment
import itertools  # noqa: F401
```

```snapshot
error[RUF100]: Unused `noqa` directive (non-enabled: `F401`)
 --> src/RUF100_2.py:2:19
  |
2 | import itertools  # noqa: F401
  |                   ^^^^^^^^^^^^
help: Remove unused `noqa` directive
  |
1 | # snapshot: unused-suppression-comment
  - import itertools  # noqa: F401
2 + import itertools
  |
```
