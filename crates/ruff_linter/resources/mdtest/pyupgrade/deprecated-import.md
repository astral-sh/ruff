# `deprecated-import` (`UP035`)

```toml
target-version = "py315"

[lint]
select = ["UP035"]
```

## Only the original module listed

Rewriting this import would make it eager, so the diagnostic has no fix.

```py
__lazy_modules__ = ["typing"]
from typing import Iterable  # snapshot: deprecated-import
```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Iterable`
 --> src/mdtest_snippet.py:2:1
  |
2 | from typing import Iterable  # snapshot: deprecated-import
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
```

## Splitting explicit lazy imports

When only some members move to another module, both resulting import statements retain the `lazy`
keyword, even when the replacement module is absent from `__lazy_modules__`.

```py
__lazy_modules__ = ["typing"]
# snapshot: deprecated-import
lazy from typing import Iterable, cast
```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Iterable`
 --> src/mdtest_snippet.py:3:1
  |
3 | lazy from typing import Iterable, cast
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
  |
2 | # snapshot: deprecated-import
  - lazy from typing import Iterable, cast
3 + lazy from typing import cast
4 + lazy from collections.abc import Iterable
  |
```

## `TypeForm`

On Python 3.15 and later, `TypeForm` can be imported from `typing`.

```py
from typing_extensions import TypeForm  # snapshot: deprecated-import
```

```snapshot
error[UP035]: Import from `typing` instead: `TypeForm`
 --> src/mdtest_snippet.py:1:1
  |
1 | from typing_extensions import TypeForm  # snapshot: deprecated-import
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
  |
  - from typing_extensions import TypeForm  # snapshot: deprecated-import
1 + from typing import TypeForm  # snapshot: deprecated-import
  |
```

## `TypeForm` before Python 3.15

```toml
target-version = "py314"

[lint]
select = ["UP035"]
```

```py
from typing_extensions import TypeForm  # ok
```

## Deprecated imports and formatting

Imports from `collections` move to `collections.abc`, including aliases, mixed imports, parentheses, and explicit continuations.

<!-- fmt:off -->

```py
# snapshot: deprecated-import
from collections import Mapping

# snapshot: deprecated-import
from collections import Mapping as MAP

# snapshot: deprecated-import
from collections import Mapping, Sequence

# snapshot: deprecated-import
from collections import Counter, Mapping

# snapshot: deprecated-import
from collections import (Counter, Mapping)

# snapshot: deprecated-import
from collections import (Counter,
                         Mapping)

# snapshot: deprecated-import
from collections import Counter, \
                         Mapping

# snapshot: deprecated-import
from collections import Counter, Mapping, Sequence

# snapshot: deprecated-import
from collections import Mapping as mapping, Counter

```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Mapping`
 --> src/mdtest_snippet.py:2:1
  |
2 | from collections import Mapping
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
  |
1 | # snapshot: deprecated-import
  - from collections import Mapping
2 + from collections.abc import Mapping
3 |
  |


error[UP035]: Import from `collections.abc` instead: `Mapping`
 --> src/mdtest_snippet.py:5:1
  |
5 | from collections import Mapping as MAP
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
  |
4 | # snapshot: deprecated-import
  - from collections import Mapping as MAP
5 + from collections.abc import Mapping as MAP
6 |
  |


error[UP035]: Import from `collections.abc` instead: `Mapping`, `Sequence`
 --> src/mdtest_snippet.py:8:1
  |
8 | from collections import Mapping, Sequence
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
  |
7 | # snapshot: deprecated-import
  - from collections import Mapping, Sequence
8 + from collections.abc import Mapping, Sequence
9 |
  |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:11:1
   |
11 | from collections import Counter, Mapping
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
10 | # snapshot: deprecated-import
   - from collections import Counter, Mapping
11 + from collections import Counter
12 + from collections.abc import Mapping
13 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:14:1
   |
14 | from collections import (Counter, Mapping)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
13 | # snapshot: deprecated-import
   - from collections import (Counter, Mapping)
14 + from collections import (Counter)
15 + from collections.abc import Mapping
16 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:17:1
   |
17 | / from collections import (Counter,
18 | |                          Mapping)
   | |_________________________________^
help: Import from `collections.abc`
   |
16 | # snapshot: deprecated-import
   - from collections import (Counter,
   -                          Mapping)
17 + from collections import (Counter)
18 + from collections.abc import Mapping
19 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:21:1
   |
21 | / from collections import Counter, \
22 | |                          Mapping
   | |________________________________^
help: Import from `collections.abc`
   |
20 | # snapshot: deprecated-import
   - from collections import Counter, \
   -                          Mapping
21 + from collections import Counter
22 + from collections.abc import Mapping
23 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`, `Sequence`
  --> src/mdtest_snippet.py:25:1
   |
25 | from collections import Counter, Mapping, Sequence
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
24 | # snapshot: deprecated-import
   - from collections import Counter, Mapping, Sequence
25 + from collections import Counter
26 + from collections.abc import Mapping, Sequence
27 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:28:1
   |
28 | from collections import Mapping as mapping, Counter
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
27 | # snapshot: deprecated-import
   - from collections import Mapping as mapping, Counter
28 + from collections import Counter
29 + from collections.abc import Mapping as mapping
30 |
   |
```

<!-- fmt:on -->

The replacement preserves the enclosing statement, indentation, and remaining import members.

<!-- fmt:off -->

```py
if True:
    # snapshot: deprecated-import
    from collections import Mapping, Counter

if True:
    if True:
        pass
    # snapshot: deprecated-import
    from collections import Mapping, Counter

# snapshot: deprecated-import
if True: from collections import Mapping

import os
# snapshot: deprecated-import
from collections import Counter, Mapping
import sys

if True:
    # snapshot: deprecated-import
    from collections import (
        Mapping,
        Callable,
        Bad,
        Good,
    )

# snapshot: deprecated-import
# snapshot: deprecated-import
# snapshot: deprecated-import
# snapshot: deprecated-import
# snapshot: deprecated-import
# snapshot: deprecated-import
from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager

# snapshot: deprecated-import
if True: from collections import (
    Mapping, Counter)

```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:32:5
   |
32 |     from collections import Mapping, Counter
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
31 |     # snapshot: deprecated-import
   -     from collections import Mapping, Counter
32 +     from collections import Counter
33 +     from collections.abc import Mapping
34 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:38:5
   |
38 |     from collections import Mapping, Counter
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
37 |     # snapshot: deprecated-import
   -     from collections import Mapping, Counter
38 +     from collections import Counter
39 +     from collections.abc import Mapping
40 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:41:10
   |
41 | if True: from collections import Mapping
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
40 | # snapshot: deprecated-import
   - if True: from collections import Mapping
41 + if True: from collections.abc import Mapping
42 |
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:45:1
   |
45 | from collections import Counter, Mapping
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
44 | # snapshot: deprecated-import
   - from collections import Counter, Mapping
45 + from collections import Counter
46 + from collections.abc import Mapping
47 | import sys
   |


error[UP035]: Import from `collections.abc` instead: `Mapping`, `Callable`
  --> src/mdtest_snippet.py:50:5
   |
50 | /     from collections import (
51 | |         Mapping,
52 | |         Callable,
53 | |         Bad,
54 | |         Good,
55 | |     )
   | |_____^
help: Import from `collections.abc`
   |
50 |     from collections import (
   -         Mapping,
   -         Callable,
51 |         Bad,
52 |         Good,
53 |     )
54 +     from collections.abc import Mapping, Callable
55 |
   |


error[UP035]: Import from `collections.abc` instead: `Callable`
  --> src/mdtest_snippet.py:63:1
   |
63 | from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
62 | # snapshot: deprecated-import
   - from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
63 + from typing import Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
64 + from collections.abc import Callable
65 |
   |


error[UP035]: Import from `collections` instead: `OrderedDict`
  --> src/mdtest_snippet.py:63:1
   |
63 | from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections`
   |
62 | # snapshot: deprecated-import
   - from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
63 + from typing import Callable, Match, Pattern, List, AbstractSet, ContextManager
64 + from collections import OrderedDict
65 |
   |


error[UP035]: Import from `re` instead: `Match`, `Pattern`
  --> src/mdtest_snippet.py:63:1
   |
63 | from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `re`
   |
62 | # snapshot: deprecated-import
   - from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
63 + from typing import Callable, List, OrderedDict, AbstractSet, ContextManager
64 + from re import Match, Pattern
65 |
   |


error[UP035]: `typing.AbstractSet` is deprecated, use `collections.abc.Set` instead
  --> src/mdtest_snippet.py:63:1
   |
63 | from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[UP035]: `typing.ContextManager` is deprecated, use `contextlib.AbstractContextManager` instead
  --> src/mdtest_snippet.py:63:1
   |
63 | from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[UP035]: `typing.List` is deprecated, use `list` instead
  --> src/mdtest_snippet.py:63:1
   |
63 | from typing import Callable, Match, Pattern, List, OrderedDict, AbstractSet, ContextManager
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[UP035]: Import from `collections.abc` instead: `Mapping`
  --> src/mdtest_snippet.py:66:10
   |
66 |   if True: from collections import (
   |  __________^
67 | |     Mapping, Counter)
   | |_____________________^
help: Import from `collections.abc`
```

<!-- fmt:on -->

Deprecated `typing` aliases move to their current standard-library modules. Imports without a replacement remain accepted.

```py
# snapshot: deprecated-import
from typing import ContextManager

# snapshot: deprecated-import
from typing import OrderedDict

# snapshot: deprecated-import
from typing_extensions import OrderedDict

# snapshot: deprecated-import
from typing import Callable
from typing import ByteString

# snapshot: deprecated-import
from typing import Container

# snapshot: deprecated-import
from typing import Hashable

# snapshot: deprecated-import
from typing import ItemsView

# snapshot: deprecated-import
from typing import Iterable

# snapshot: deprecated-import
from typing import Iterator

# snapshot: deprecated-import
from typing import KeysView
```

```snapshot
error[UP035]: `typing.ContextManager` is deprecated, use `contextlib.AbstractContextManager` instead
  --> src/mdtest_snippet.py:70:1
   |
70 | from typing import ContextManager
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[UP035]: Import from `collections` instead: `OrderedDict`
  --> src/mdtest_snippet.py:73:1
   |
73 | from typing import OrderedDict
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections`
   |
72 | # snapshot: deprecated-import
   - from typing import OrderedDict
73 + from collections import OrderedDict
74 |
   |


error[UP035]: Import from `typing` instead: `OrderedDict`
  --> src/mdtest_snippet.py:76:1
   |
76 | from typing_extensions import OrderedDict
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
   |
75 | # snapshot: deprecated-import
   - from typing_extensions import OrderedDict
76 + from typing import OrderedDict
77 |
   |


error[UP035]: Import from `collections.abc` instead: `Callable`
  --> src/mdtest_snippet.py:79:1
   |
79 | from typing import Callable
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
78 | # snapshot: deprecated-import
   - from typing import Callable
79 + from collections.abc import Callable
80 | from typing import ByteString
   |


error[UP035]: Import from `collections.abc` instead: `Container`
  --> src/mdtest_snippet.py:83:1
   |
83 | from typing import Container
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
82 | # snapshot: deprecated-import
   - from typing import Container
83 + from collections.abc import Container
84 |
   |


error[UP035]: Import from `collections.abc` instead: `Hashable`
  --> src/mdtest_snippet.py:86:1
   |
86 | from typing import Hashable
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
85 | # snapshot: deprecated-import
   - from typing import Hashable
86 + from collections.abc import Hashable
87 |
   |


error[UP035]: Import from `collections.abc` instead: `ItemsView`
  --> src/mdtest_snippet.py:89:1
   |
89 | from typing import ItemsView
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
88 | # snapshot: deprecated-import
   - from typing import ItemsView
89 + from collections.abc import ItemsView
90 |
   |


error[UP035]: Import from `collections.abc` instead: `Iterable`
  --> src/mdtest_snippet.py:92:1
   |
92 | from typing import Iterable
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
91 | # snapshot: deprecated-import
   - from typing import Iterable
92 + from collections.abc import Iterable
93 |
   |


error[UP035]: Import from `collections.abc` instead: `Iterator`
  --> src/mdtest_snippet.py:95:1
   |
95 | from typing import Iterator
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
94 | # snapshot: deprecated-import
   - from typing import Iterator
95 + from collections.abc import Iterator
96 |
   |


error[UP035]: Import from `collections.abc` instead: `KeysView`
  --> src/mdtest_snippet.py:98:1
   |
98 | from typing import KeysView
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
   |
97 | # snapshot: deprecated-import
   - from typing import KeysView
98 + from collections.abc import KeysView
99 | # snapshot: deprecated-import
   |
```

```py
# snapshot: deprecated-import
from typing import Mapping

# snapshot: deprecated-import
from typing import MappingView

# snapshot: deprecated-import
from typing import MutableMapping

# snapshot: deprecated-import
from typing import MutableSequence

# snapshot: deprecated-import
from typing import MutableSet

# snapshot: deprecated-import
from typing import Sequence

# snapshot: deprecated-import
from typing import Sized

# snapshot: deprecated-import
from typing import ValuesView

# snapshot: deprecated-import
from typing import Awaitable

# snapshot: deprecated-import
from typing import AsyncIterator

# snapshot: deprecated-import
from typing import AsyncIterable

# snapshot: deprecated-import
from typing import Coroutine

# snapshot: deprecated-import
from typing import Collection

# snapshot: deprecated-import
from typing import AsyncGenerator

# snapshot: deprecated-import
from typing import Reversible

# snapshot: deprecated-import
from typing import Generator

# snapshot: deprecated-import
from typing import Callable
from typing import cast
```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Mapping`
   --> src/mdtest_snippet.py:100:1
    |
100 | from typing import Mapping
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
99  | # snapshot: deprecated-import
    - from typing import Mapping
100 + from collections.abc import Mapping
101 |
    |


error[UP035]: Import from `collections.abc` instead: `MappingView`
   --> src/mdtest_snippet.py:103:1
    |
103 | from typing import MappingView
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
102 | # snapshot: deprecated-import
    - from typing import MappingView
103 + from collections.abc import MappingView
104 |
    |


error[UP035]: Import from `collections.abc` instead: `MutableMapping`
   --> src/mdtest_snippet.py:106:1
    |
106 | from typing import MutableMapping
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
105 | # snapshot: deprecated-import
    - from typing import MutableMapping
106 + from collections.abc import MutableMapping
107 |
    |


error[UP035]: Import from `collections.abc` instead: `MutableSequence`
   --> src/mdtest_snippet.py:109:1
    |
109 | from typing import MutableSequence
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
108 | # snapshot: deprecated-import
    - from typing import MutableSequence
109 + from collections.abc import MutableSequence
110 |
    |


error[UP035]: Import from `collections.abc` instead: `MutableSet`
   --> src/mdtest_snippet.py:112:1
    |
112 | from typing import MutableSet
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
111 | # snapshot: deprecated-import
    - from typing import MutableSet
112 + from collections.abc import MutableSet
113 |
    |


error[UP035]: Import from `collections.abc` instead: `Sequence`
   --> src/mdtest_snippet.py:115:1
    |
115 | from typing import Sequence
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
114 | # snapshot: deprecated-import
    - from typing import Sequence
115 + from collections.abc import Sequence
116 |
    |


error[UP035]: Import from `collections.abc` instead: `Sized`
   --> src/mdtest_snippet.py:118:1
    |
118 | from typing import Sized
    | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
117 | # snapshot: deprecated-import
    - from typing import Sized
118 + from collections.abc import Sized
119 |
    |


error[UP035]: Import from `collections.abc` instead: `ValuesView`
   --> src/mdtest_snippet.py:121:1
    |
121 | from typing import ValuesView
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
120 | # snapshot: deprecated-import
    - from typing import ValuesView
121 + from collections.abc import ValuesView
122 |
    |


error[UP035]: Import from `collections.abc` instead: `Awaitable`
   --> src/mdtest_snippet.py:124:1
    |
124 | from typing import Awaitable
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
123 | # snapshot: deprecated-import
    - from typing import Awaitable
124 + from collections.abc import Awaitable
125 |
    |


error[UP035]: Import from `collections.abc` instead: `AsyncIterator`
   --> src/mdtest_snippet.py:127:1
    |
127 | from typing import AsyncIterator
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
126 | # snapshot: deprecated-import
    - from typing import AsyncIterator
127 + from collections.abc import AsyncIterator
128 |
    |


error[UP035]: Import from `collections.abc` instead: `AsyncIterable`
   --> src/mdtest_snippet.py:130:1
    |
130 | from typing import AsyncIterable
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
129 | # snapshot: deprecated-import
    - from typing import AsyncIterable
130 + from collections.abc import AsyncIterable
131 |
    |


error[UP035]: Import from `collections.abc` instead: `Coroutine`
   --> src/mdtest_snippet.py:133:1
    |
133 | from typing import Coroutine
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
132 | # snapshot: deprecated-import
    - from typing import Coroutine
133 + from collections.abc import Coroutine
134 |
    |


error[UP035]: Import from `collections.abc` instead: `Collection`
   --> src/mdtest_snippet.py:136:1
    |
136 | from typing import Collection
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
135 | # snapshot: deprecated-import
    - from typing import Collection
136 + from collections.abc import Collection
137 |
    |


error[UP035]: Import from `collections.abc` instead: `AsyncGenerator`
   --> src/mdtest_snippet.py:139:1
    |
139 | from typing import AsyncGenerator
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
138 | # snapshot: deprecated-import
    - from typing import AsyncGenerator
139 + from collections.abc import AsyncGenerator
140 |
    |


error[UP035]: Import from `collections.abc` instead: `Reversible`
   --> src/mdtest_snippet.py:142:1
    |
142 | from typing import Reversible
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
141 | # snapshot: deprecated-import
    - from typing import Reversible
142 + from collections.abc import Reversible
143 |
    |


error[UP035]: Import from `collections.abc` instead: `Generator`
   --> src/mdtest_snippet.py:145:1
    |
145 | from typing import Generator
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
144 | # snapshot: deprecated-import
    - from typing import Generator
145 + from collections.abc import Generator
146 |
    |


error[UP035]: Import from `collections.abc` instead: `Callable`
   --> src/mdtest_snippet.py:148:1
    |
148 | from typing import Callable
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
147 | # snapshot: deprecated-import
    - from typing import Callable
148 + from collections.abc import Callable
149 | from typing import cast
    |
```

Backported names can be imported from the standard library once the target Python version supports them.

```py
from a import b

# snapshot: deprecated-import
from typing_extensions import SupportsIndex

# snapshot: deprecated-import
from typing_extensions import NamedTuple

# snapshot: deprecated-import
from typing_extensions import dataclass_transform

# snapshot: deprecated-import
from backports.strenum import StrEnum

# snapshot: deprecated-import
from typing_extensions import override

# snapshot: deprecated-import
from typing_extensions import Buffer

# snapshot: deprecated-import
from typing_extensions import get_original_bases
```

```snapshot
error[UP035]: Import from `typing` instead: `SupportsIndex`
   --> src/mdtest_snippet.py:153:1
    |
153 | from typing_extensions import SupportsIndex
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
152 | # snapshot: deprecated-import
    - from typing_extensions import SupportsIndex
153 + from typing import SupportsIndex
154 |
    |


error[UP035]: Import from `typing` instead: `NamedTuple`
   --> src/mdtest_snippet.py:156:1
    |
156 | from typing_extensions import NamedTuple
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
155 | # snapshot: deprecated-import
    - from typing_extensions import NamedTuple
156 + from typing import NamedTuple
157 |
    |


error[UP035]: Import from `typing` instead: `dataclass_transform`
   --> src/mdtest_snippet.py:159:1
    |
159 | from typing_extensions import dataclass_transform
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
158 | # snapshot: deprecated-import
    - from typing_extensions import dataclass_transform
159 + from typing import dataclass_transform
160 |
    |


error[UP035]: Import from `enum` instead: `StrEnum`
   --> src/mdtest_snippet.py:162:1
    |
162 | from backports.strenum import StrEnum
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `enum`
    |
161 | # snapshot: deprecated-import
    - from backports.strenum import StrEnum
162 + from enum import StrEnum
163 |
    |


error[UP035]: Import from `typing` instead: `override`
   --> src/mdtest_snippet.py:165:1
    |
165 | from typing_extensions import override
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
164 | # snapshot: deprecated-import
    - from typing_extensions import override
165 + from typing import override
166 |
    |


error[UP035]: Import from `collections.abc` instead: `Buffer`
   --> src/mdtest_snippet.py:168:1
    |
168 | from typing_extensions import Buffer
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
167 | # snapshot: deprecated-import
    - from typing_extensions import Buffer
168 + from collections.abc import Buffer
169 |
    |


error[UP035]: Import from `types` instead: `get_original_bases`
   --> src/mdtest_snippet.py:171:1
    |
171 | from typing_extensions import get_original_bases
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `types`
    |
170 | # snapshot: deprecated-import
    - from typing_extensions import get_original_bases
171 + from types import get_original_bases
172 | # snapshot: deprecated-import
    |
```

Python 3.13 additions and the older `typing.io` and `typing.re` aliases use their supported locations. Names removed in Python 3.15 are not moved to `typing`.

```py
# snapshot: deprecated-import
from typing_extensions import TypeVar

# snapshot: deprecated-import
from typing_extensions import CapsuleType

# snapshot: deprecated-import
from typing_extensions import deprecated

# snapshot: deprecated-import
from typing_extensions import get_type_hints

from typing_extensions import is_typeddict
from typing_extensions import TypedDict

# snapshot: deprecated-import
from typing.io import BinaryIO

# snapshot: deprecated-import
from typing.io import IO

# snapshot: deprecated-import
from typing.io import TextIO

# snapshot: deprecated-import
from typing.re import Match

# snapshot: deprecated-import
from typing.re import Pattern

from typing_extensions import no_type_check_decorator

# snapshot: deprecated-import
from typing_extensions import no_type_check, no_type_check_decorator
```

```snapshot
error[UP035]: Import from `typing` instead: `TypeVar`
   --> src/mdtest_snippet.py:173:1
    |
173 | from typing_extensions import TypeVar
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
172 | # snapshot: deprecated-import
    - from typing_extensions import TypeVar
173 + from typing import TypeVar
174 |
    |


error[UP035]: Import from `types` instead: `CapsuleType`
   --> src/mdtest_snippet.py:176:1
    |
176 | from typing_extensions import CapsuleType
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `types`
    |
175 | # snapshot: deprecated-import
    - from typing_extensions import CapsuleType
176 + from types import CapsuleType
177 |
    |


error[UP035]: Import from `warnings` instead: `deprecated`
   --> src/mdtest_snippet.py:179:1
    |
179 | from typing_extensions import deprecated
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `warnings`
    |
178 | # snapshot: deprecated-import
    - from typing_extensions import deprecated
179 + from warnings import deprecated
180 |
    |


error[UP035]: Import from `typing` instead: `get_type_hints`
   --> src/mdtest_snippet.py:182:1
    |
182 | from typing_extensions import get_type_hints
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
181 | # snapshot: deprecated-import
    - from typing_extensions import get_type_hints
182 + from typing import get_type_hints
183 |
    |


error[UP035]: Import from `typing` instead: `BinaryIO`
   --> src/mdtest_snippet.py:188:1
    |
188 | from typing.io import BinaryIO
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
187 | # snapshot: deprecated-import
    - from typing.io import BinaryIO
188 + from typing import BinaryIO
189 |
    |


error[UP035]: Import from `typing` instead: `IO`
   --> src/mdtest_snippet.py:191:1
    |
191 | from typing.io import IO
    | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
190 | # snapshot: deprecated-import
    - from typing.io import IO
191 + from typing import IO
192 |
    |


error[UP035]: Import from `typing` instead: `TextIO`
   --> src/mdtest_snippet.py:194:1
    |
194 | from typing.io import TextIO
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
193 | # snapshot: deprecated-import
    - from typing.io import TextIO
194 + from typing import TextIO
195 |
    |


error[UP035]: Import from `re` instead: `Match`
   --> src/mdtest_snippet.py:197:1
    |
197 | from typing.re import Match
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `re`
    |
196 | # snapshot: deprecated-import
    - from typing.re import Match
197 + from re import Match
198 |
    |


error[UP035]: Import from `re` instead: `Pattern`
   --> src/mdtest_snippet.py:200:1
    |
200 | from typing.re import Pattern
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `re`
    |
199 | # snapshot: deprecated-import
    - from typing.re import Pattern
200 + from re import Pattern
201 |
    |


error[UP035]: Import from `typing` instead: `no_type_check`
   --> src/mdtest_snippet.py:205:1
    |
205 | from typing_extensions import no_type_check, no_type_check_decorator
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `typing`
    |
204 | # snapshot: deprecated-import
    - from typing_extensions import no_type_check, no_type_check_decorator
205 + from typing_extensions import no_type_check_decorator
206 + from typing import no_type_check
207 | # snapshot: deprecated-import
    |
```

Comments inside an import make the rewrite unsafe, even when a mixed import can retain the comment.

```py
# snapshot: deprecated-import
from typing import (  # noqa: F401
    Awaitable as Awaitable,
)
```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Awaitable`
   --> src/mdtest_snippet.py:207:1
    |
207 | / from typing import (  # noqa: F401
208 | |     Awaitable as Awaitable,
209 | | )
    | |_^
help: Import from `collections.abc`
    |
206 | # snapshot: deprecated-import
    - from typing import (  # noqa: F401
    -     Awaitable as Awaitable,
    - )
207 + from collections.abc import Awaitable as Awaitable
208 | # snapshot: deprecated-import
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: deprecated-import
from typing import (
    Awaitable,  # keep me
    Callable,
)
```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Awaitable`, `Callable`
   --> src/mdtest_snippet.py:211:1
    |
211 | / from typing import (
212 | |     Awaitable,  # keep me
213 | |     Callable,
214 | | )
    | |_^
help: Import from `collections.abc`
    |
210 | # snapshot: deprecated-import
    - from typing import (
    -     Awaitable,  # keep me
    -     Callable,
    - )
211 + from collections.abc import Awaitable, Callable
212 | # snapshot: deprecated-import
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: deprecated-import
from typing import (
    # keep me
    Awaitable,
    cast,
)
```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Awaitable`
   --> src/mdtest_snippet.py:216:1
    |
216 | / from typing import (
217 | |     # keep me
218 | |     Awaitable,
219 | |     cast,
220 | | )
    | |_^
help: Import from `collections.abc`
    |
217 |     # keep me
    -     Awaitable,
218 |     cast,
219 | )
220 + from collections.abc import Awaitable
221 | # snapshot: deprecated-import
    |
note: This is an unsafe fix and may change runtime behavior
```

A trailing comment outside the import can be kept by a safe fix.

```py
# snapshot: deprecated-import
from typing import Awaitable  # keep me
```

```snapshot
error[UP035]: Import from `collections.abc` instead: `Awaitable`
   --> src/mdtest_snippet.py:222:1
    |
222 | from typing import Awaitable  # keep me
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Import from `collections.abc`
    |
221 | # snapshot: deprecated-import
    - from typing import Awaitable  # keep me
222 + from collections.abc import Awaitable  # keep me
    |
```
