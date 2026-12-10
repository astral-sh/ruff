# `unnecessary-nested-literal` (`RUF041`)

```toml
target-version = "py315"
lint.select = ["RUF041"]
```

## Flattening nested literals

Ruff expands nested `Literal` arguments without removing other literal members or evaluating expressions. Qualified `typing.Literal` is recognized as well.

```py
from typing import Literal
import typing as t
import typing_extensions


# snapshot: unnecessary-nested-literal
y: Literal[1, print("hello"), 3, Literal[4, 1]]
# snapshot: unnecessary-nested-literal
Literal[1, Literal[1]]
# snapshot: unnecessary-nested-literal
Literal[1, 2, Literal[1, 2]]
# error: [unnecessary-nested-literal]
Literal[1, Literal[1], Literal[1]]
# error: [unnecessary-nested-literal]
Literal[1, Literal[2], Literal[2]]
# snapshot: unnecessary-nested-literal
t.Literal[1, t.Literal[2, t.Literal[1]]]
```

```snapshot
error[RUF041]: Unnecessary nested `Literal`
 --> src/mdtest_snippet.py:7:4
  |
7 | y: Literal[1, print("hello"), 3, Literal[4, 1]]
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
  |
6 | # snapshot: unnecessary-nested-literal
  - y: Literal[1, print("hello"), 3, Literal[4, 1]]
7 + y: Literal[1, print("hello"), 3, 4, 1]
8 | # snapshot: unnecessary-nested-literal
  |


error[RUF041]: Unnecessary nested `Literal`
 --> src/mdtest_snippet.py:9:1
  |
9 | Literal[1, Literal[1]]
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
   |
8  | # snapshot: unnecessary-nested-literal
   - Literal[1, Literal[1]]
9  + Literal[1, 1]
10 | # snapshot: unnecessary-nested-literal
   |


error[RUF041]: Unnecessary nested `Literal`
  --> src/mdtest_snippet.py:11:1
   |
11 | Literal[1, 2, Literal[1, 2]]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
   |
10 | # snapshot: unnecessary-nested-literal
   - Literal[1, 2, Literal[1, 2]]
11 + Literal[1, 2, 1, 2]
12 | # error: [unnecessary-nested-literal]
   |


error[RUF041]: Unnecessary nested `Literal`
  --> src/mdtest_snippet.py:17:1
   |
17 | t.Literal[1, t.Literal[2, t.Literal[1]]]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
   |
16 | # snapshot: unnecessary-nested-literal
   - t.Literal[1, t.Literal[2, t.Literal[1]]]
17 + t.Literal[1, 2, 1]
18 | # snapshot: unnecessary-nested-literal
   |
```

Removing comments from a nested literal makes the fix unsafe.

<!-- fmt:off -->

```py
# snapshot: unnecessary-nested-literal
Literal[
    1, # comment 1
    Literal[ # another comment
        1 # yet another comment
    ]
]  # once
```

```snapshot
error[RUF041]: Unnecessary nested `Literal`
  --> src/mdtest_snippet.py:19:1
   |
19 | / Literal[
20 | |     1, # comment 1
21 | |     Literal[ # another comment
22 | |         1 # yet another comment
23 | |     ]
24 | | ]  # once
   | |_^
help: Replace with flattened `Literal`
   |
18 | # snapshot: unnecessary-nested-literal
   - Literal[
   -     1, # comment 1
   -     Literal[ # another comment
   -         1 # yet another comment
   -     ]
   - ]  # once
19 + Literal[1, 1]  # once
20 | # Ensure issue is only raised once, even on nested literals
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Nested literals are reported once per outer expression, including when nesting is recursive.

```py
# Ensure issue is only raised once, even on nested literals
# snapshot: unnecessary-nested-literal
MyType = Literal["foo", Literal[True, False, True], "bar"]

# nested literals, all equivalent to `Literal[1]`
# snapshot: unnecessary-nested-literal
Literal[Literal[1]]
# snapshot: unnecessary-nested-literal
Literal[Literal[Literal[1], Literal[1]]]
# error: [unnecessary-nested-literal]
Literal[Literal[1], Literal[Literal[Literal[1]]]]
```

```snapshot
error[RUF041]: Unnecessary nested `Literal`
  --> src/mdtest_snippet.py:27:10
   |
27 | MyType = Literal["foo", Literal[True, False, True], "bar"]
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
   |
26 | # snapshot: unnecessary-nested-literal
   - MyType = Literal["foo", Literal[True, False, True], "bar"]
27 + MyType = Literal["foo", True, False, True, "bar"]
28 |
   |


error[RUF041]: Unnecessary nested `Literal`
  --> src/mdtest_snippet.py:31:1
   |
31 | Literal[Literal[1]]
   | ^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
   |
30 | # snapshot: unnecessary-nested-literal
   - Literal[Literal[1]]
31 + Literal[1]
32 | # snapshot: unnecessary-nested-literal
   |


error[RUF041]: Unnecessary nested `Literal`
  --> src/mdtest_snippet.py:33:1
   |
33 | Literal[Literal[Literal[1], Literal[1]]]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
   |
32 | # snapshot: unnecessary-nested-literal
   - Literal[Literal[Literal[1], Literal[1]]]
33 + Literal[1, 1]
34 | # error: [unnecessary-nested-literal]
   |
```

Literals without nested `Literal` arguments are accepted, including repetitions and nonliteral members.

```py
# OK
x: Literal[True, False, True, False]
z: Literal[{1, 3, 5}, "foobar", {1, 3, 5}]
typing_extensions.Literal[1, 1, 1]
n: Literal["No", "duplicates", "here", 1, "1"]
```

## Non-literal subscript members

Subscripted expressions in the outer `Literal[...]` are preserved when flattening static nested `Literal`s, while nested `Literal`s containing non-static expressions are left untouched.

```py
from typing import Literal

values = [(1, 2)]
it = iter([])


class Obj:
    attr = (1, 2)


# snapshot: unnecessary-nested-literal
sub_outer: Literal[Literal[1], values[0]]

# OK: flattening a nested non-static expression can alter tuple unpacking or side effects
sub_nested: Literal[Literal[values[0]], 3]
attr_nested: Literal[Literal[Obj.attr], 3]
call_attr_nested: Literal[Literal[next(it).attr], 3]
```

```snapshot
error[RUF041]: Unnecessary nested `Literal`
  --> src/mdtest_snippet.py:12:12
   |
12 | sub_outer: Literal[Literal[1], values[0]]
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with flattened `Literal`
   |
11 | # snapshot: unnecessary-nested-literal
   - sub_outer: Literal[Literal[1], values[0]]
12 + sub_outer: Literal[1, values[0]]
13 |
   |
```
