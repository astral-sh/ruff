# `non-pep585-annotation` (`UP006`)

```toml
target-version = "py315"
lint.select = ["UP006"]
```

## Collection annotations

Deprecated `typing` collection aliases can use their supported builtin or `collections` equivalents.

```py
import typing


# snapshot: non-pep585-annotation
def f(x: typing.List[str]) -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `typing.List` for type annotation
 --> src/mdtest_snippet.py:5:10
  |
5 | def f(x: typing.List[str]) -> None: ...
  |          ^^^^^^^^^^^
help: Replace with `list`
  |
4 | # snapshot: non-pep585-annotation
  - def f(x: typing.List[str]) -> None: ...
5 + def f(x: list[str]) -> None: ...
6 | from typing import List
  |
```

Direct and aliased imports resolve to the same builtin replacement.

```py
from typing import List


# snapshot: non-pep585-annotation
def f(x: List[str]) -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:10:10
   |
10 | def f(x: List[str]) -> None: ...
   |          ^^^^
help: Replace with `list`
   |
9  | # snapshot: non-pep585-annotation
   - def f(x: List[str]) -> None: ...
10 + def f(x: list[str]) -> None: ...
11 | import typing as t
   |
```

```py
import typing as t


# snapshot: non-pep585-annotation
def f(x: t.List[str]) -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `t.List` for type annotation
  --> src/mdtest_snippet.py:15:10
   |
15 | def f(x: t.List[str]) -> None: ...
   |          ^^^^^^
help: Replace with `list`
   |
14 | # snapshot: non-pep585-annotation
   - def f(x: t.List[str]) -> None: ...
15 + def f(x: list[str]) -> None: ...
16 | from typing import List as IList
   |
```

```py
from typing import List as IList


# snapshot: non-pep585-annotation
def f(x: IList[str]) -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `IList` for type annotation
  --> src/mdtest_snippet.py:20:10
   |
20 | def f(x: IList[str]) -> None: ...
   |          ^^^^^
help: Replace with `list`
   |
19 | # snapshot: non-pep585-annotation
   - def f(x: IList[str]) -> None: ...
20 + def f(x: list[str]) -> None: ...
21 | # snapshot: non-pep585-annotation
   |
```

Quoted, raw, and triple-quoted annotations preserve their string delimiters.

```py
# snapshot: non-pep585-annotation
def f(x: "List[str]") -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:22:11
   |
22 | def f(x: "List[str]") -> None: ...
   |           ^^^^
help: Replace with `list`
   |
21 | # snapshot: non-pep585-annotation
   - def f(x: "List[str]") -> None: ...
22 + def f(x: "list[str]") -> None: ...
23 | # snapshot: non-pep585-annotation
   |
```

```py
# snapshot: non-pep585-annotation
def f(x: r"List[str]") -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:24:12
   |
24 | def f(x: r"List[str]") -> None: ...
   |            ^^^^
help: Replace with `list`
   |
23 | # snapshot: non-pep585-annotation
   - def f(x: r"List[str]") -> None: ...
24 + def f(x: r"list[str]") -> None: ...
25 | # snapshot: non-pep585-annotation
   |
```

```py
# snapshot: non-pep585-annotation
def f(x: """List[str]""") -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:26:13
   |
26 | def f(x: """List[str]""") -> None: ...
   |             ^^^^
help: Replace with `list`
   |
25 | # snapshot: non-pep585-annotation
   - def f(x: """List[str]""") -> None: ...
26 + def f(x: """list[str]""") -> None: ...
27 | # snapshot: non-pep585-annotation
   |
```

Ruff reports an implicitly concatenated annotation without offering a fix when it cannot identify a single editable token.

<!-- fmt:off -->

```py
# snapshot: non-pep585-annotation
def f(x: "Li" "st[str]") -> None:
    ...


```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:28:10
   |
28 | def f(x: "Li" "st[str]") -> None:
   |          ^^^^^^^^^^^^^^
help: Replace with `list`
```

<!-- fmt:on -->

Nested annotations can report their outer and inner aliases independently.

```py
# snapshot: non-pep585-annotation
# snapshot: non-pep585-annotation
def f(x: "List['List[str]']") -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:34:11
   |
34 | def f(x: "List['List[str]']") -> None: ...
   |           ^^^^
help: Replace with `list`
   |
33 | # snapshot: non-pep585-annotation
   - def f(x: "List['List[str]']") -> None: ...
34 + def f(x: "list['List[str]']") -> None: ...
35 | # snapshot: non-pep585-annotation
   |


error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:34:17
   |
34 | def f(x: "List['List[str]']") -> None: ...
   |                 ^^^^
help: Replace with `list`
   |
33 | # snapshot: non-pep585-annotation
   - def f(x: "List['List[str]']") -> None: ...
34 + def f(x: "List['list[str]']") -> None: ...
35 | # snapshot: non-pep585-annotation
   |
```

```py
# snapshot: non-pep585-annotation
# snapshot: non-pep585-annotation
def f(x: "List['Li' 'st[str]']") -> None: ...
```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:37:11
   |
37 | def f(x: "List['Li' 'st[str]']") -> None: ...
   |           ^^^^
help: Replace with `list`
   |
36 | # snapshot: non-pep585-annotation
   - def f(x: "List['Li' 'st[str]']") -> None: ...
37 + def f(x: "list['Li' 'st[str]']") -> None: ...
38 | # snapshot: non-pep585-annotation
   |


error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:37:16
   |
37 | def f(x: "List['Li' 'st[str]']") -> None: ...
   |                ^^^^^^^^^^^^^^
help: Replace with `list`
```

<!-- fmt:off -->

```py
# snapshot: non-pep585-annotation
# error: 10 [non-pep585-annotation] "Use `list` instead of `List` for type annotation"
def f(x: "Li" "st['List[str]']") -> None:
    ...


```

```snapshot
error[UP006]: Use `list` instead of `List` for type annotation
  --> src/mdtest_snippet.py:40:10
   |
40 | def f(x: "Li" "st['List[str]']") -> None:
   |          ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `list`
```

<!-- fmt:on -->

Aliases for `deque` and `defaultdict` require an import from `collections`.

```py
# snapshot: non-pep585-annotation
def f(x: typing.Deque[str]) -> None: ...
```

```snapshot
error[UP006]: Use `collections.deque` instead of `typing.Deque` for type annotation
  --> src/mdtest_snippet.py:45:10
   |
45 | def f(x: typing.Deque[str]) -> None: ...
   |          ^^^^^^^^^^^^
help: Replace with `collections.deque`
   |
16 | from typing import List as IList
17 + from collections import deque
18 |
--------------------------------------------------------------------------------
45 | # snapshot: non-pep585-annotation
   - def f(x: typing.Deque[str]) -> None: ...
46 + def f(x: deque[str]) -> None: ...
47 | # snapshot: non-pep585-annotation
   |
```

```py
# snapshot: non-pep585-annotation
def f(x: typing.DefaultDict[str, str]) -> None: ...
```

```snapshot
error[UP006]: Use `collections.defaultdict` instead of `typing.DefaultDict` for type annotation
  --> src/mdtest_snippet.py:47:10
   |
47 | def f(x: typing.DefaultDict[str, str]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^
help: Replace with `collections.defaultdict`
   |
16 | from typing import List as IList
17 + from collections import defaultdict
18 |
--------------------------------------------------------------------------------
47 | # snapshot: non-pep585-annotation
   - def f(x: typing.DefaultDict[str, str]) -> None: ...
48 + def f(x: defaultdict[str, str]) -> None: ...
   |
```

## Conditional import with postponed annotations

With postponed annotations, Ruff reuses the `defaultdict` import guarded by `TYPE_CHECKING`.

```py
from __future__ import annotations

import typing

if typing.TYPE_CHECKING:
    from collections import defaultdict


# snapshot: non-pep585-annotation
def f(x: typing.DefaultDict[str, str]) -> None: ...
```

```snapshot
error[UP006]: Use `collections.defaultdict` instead of `typing.DefaultDict` for type annotation
  --> src/mdtest_snippet.py:10:10
   |
10 | def f(x: typing.DefaultDict[str, str]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^
help: Replace with `collections.defaultdict`
   |
9  | # snapshot: non-pep585-annotation
   - def f(x: typing.DefaultDict[str, str]) -> None: ...
10 + def f(x: defaultdict[str, str]) -> None: ...
   |
```

## Conditional import without postponed annotations

Ruff also reuses the guarded import for an unquoted annotation without postponed evaluation.

```py
import typing

if typing.TYPE_CHECKING:
    from collections import defaultdict


# snapshot: non-pep585-annotation
def f(x: typing.DefaultDict[str, str]) -> None: ...
```

```snapshot
error[UP006]: Use `collections.defaultdict` instead of `typing.DefaultDict` for type annotation
 --> src/mdtest_snippet.py:8:10
  |
8 | def f(x: typing.DefaultDict[str, str]) -> None: ...
  |          ^^^^^^^^^^^^^^^^^^
help: Replace with `collections.defaultdict`
  |
7 | # snapshot: non-pep585-annotation
  - def f(x: typing.DefaultDict[str, str]) -> None: ...
8 + def f(x: defaultdict[str, str]) -> None: ...
  |
```

## Quoted annotation with a conditional import

The same guarded import is used inside a quoted annotation, leaving the quotes intact.

```py
import typing

if typing.TYPE_CHECKING:
    from collections import defaultdict


# snapshot: non-pep585-annotation
def f(x: "typing.DefaultDict[str, str]") -> None: ...
```

```snapshot
error[UP006]: Use `collections.defaultdict` instead of `typing.DefaultDict` for type annotation
 --> src/mdtest_snippet.py:8:11
  |
8 | def f(x: "typing.DefaultDict[str, str]") -> None: ...
  |           ^^^^^^^^^^^^^^^^^^
help: Replace with `collections.defaultdict`
  |
7 | # snapshot: non-pep585-annotation
  - def f(x: "typing.DefaultDict[str, str]") -> None: ...
8 + def f(x: "defaultdict[str, str]") -> None: ...
  |
```
