# `duplicate-literal-member` (`PYI062`)

```toml
target-version = "py315"
lint.select = ["PYI062"]
```

## Duplicate values

Ruff reports each duplicate literal member and can remove duplicates in a single fix.

```pyi
from typing import Literal
import typing as t
import typing_extensions

# snapshot: duplicate-literal-member
# error: 31 [duplicate-literal-member] "Duplicate literal member `False`"
x: Literal[True, False, True, False]  # PYI062 twice here
```

```snapshot
error[PYI062]: Duplicate literal member `True`
 --> src/mdtest_snippet.pyi:7:25
  |
7 | x: Literal[True, False, True, False]  # PYI062 twice here
  |                         ^^^^
help: Remove duplicates
  |
6 | # error: 31 [duplicate-literal-member] "Duplicate literal member `False`"
  - x: Literal[True, False, True, False]  # PYI062 twice here
7 + x: Literal[True, False]  # PYI062 twice here
8 | # snapshot: duplicate-literal-member
  |
```

Nested literal members are flattened when their duplicated values are removed.

```pyi
# snapshot: duplicate-literal-member
y: Literal[1, print("hello"), 3, Literal[4, 1]]  # PYI062 on the last 1
```

```snapshot
error[PYI062]: Duplicate literal member `1`
 --> src/mdtest_snippet.pyi:9:45
  |
9 | y: Literal[1, print("hello"), 3, Literal[4, 1]]  # PYI062 on the last 1
  |                                             ^
help: Remove duplicates
   |
8  | # snapshot: duplicate-literal-member
   - y: Literal[1, print("hello"), 3, Literal[4, 1]]  # PYI062 on the last 1
9  + y: Literal[1, print("hello"), 3, 4]  # PYI062 on the last 1
10 | # snapshot: duplicate-literal-member
   |
```

<!-- fmt:off -->

```pyi
# snapshot: duplicate-literal-member
z: Literal[{1, 3, 5}, "foobar", {1,3,5}]  # PYI062 on the set literal
```

```snapshot
error[PYI062]: Duplicate literal member `{1, 3, 5}`
  --> src/mdtest_snippet.pyi:11:33
   |
11 | z: Literal[{1, 3, 5}, "foobar", {1,3,5}]  # PYI062 on the set literal
   |                                 ^^^^^^^
help: Remove duplicates
   |
10 | # snapshot: duplicate-literal-member
   - z: Literal[{1, 3, 5}, "foobar", {1,3,5}]  # PYI062 on the set literal
11 + z: Literal[{1, 3, 5}, "foobar"]  # PYI062 on the set literal
12 | # snapshot: duplicate-literal-member
   |
```

<!-- fmt:on -->

```pyi
# snapshot: duplicate-literal-member
Literal[1, Literal[1]]  # once
```

```snapshot
error[PYI062]: Duplicate literal member `1`
  --> src/mdtest_snippet.pyi:13:20
   |
13 | Literal[1, Literal[1]]  # once
   |                    ^
help: Remove duplicates
   |
12 | # snapshot: duplicate-literal-member
   - Literal[1, Literal[1]]  # once
13 + Literal[1]  # once
14 | # error: 23 [duplicate-literal-member] "Duplicate literal member `1`"
   |
```

```pyi
# error: 23 [duplicate-literal-member] "Duplicate literal member `1`"
# error: 26 [duplicate-literal-member] "Duplicate literal member `2`"
Literal[1, 2, Literal[1, 2]]  # twice
# error: 20 [duplicate-literal-member] "Duplicate literal member `1`"
# error: 32 [duplicate-literal-member] "Duplicate literal member `1`"
Literal[1, Literal[1], Literal[1]]  # twice
# error: 32 [duplicate-literal-member] "Duplicate literal member `2`"
Literal[1, Literal[2], Literal[2]]  # once
```

Qualified `Literal` imports and `typing_extensions` are recognized too.

```pyi
# snapshot: duplicate-literal-member
t.Literal[1, t.Literal[2, t.Literal[1]]]  # once
```

```snapshot
error[PYI062]: Duplicate literal member `1`
  --> src/mdtest_snippet.pyi:23:37
   |
23 | t.Literal[1, t.Literal[2, t.Literal[1]]]  # once
   |                                     ^
help: Remove duplicates
   |
22 | # snapshot: duplicate-literal-member
   - t.Literal[1, t.Literal[2, t.Literal[1]]]  # once
23 + t.Literal[1, 2]  # once
24 | # snapshot: duplicate-literal-member
   |
```

```pyi
# snapshot: duplicate-literal-member
# error: 33 [duplicate-literal-member] "Duplicate literal member `1`"
typing_extensions.Literal[1, 1, 1]  # twice
```

```snapshot
error[PYI062]: Duplicate literal member `1`
  --> src/mdtest_snippet.pyi:26:30
   |
26 | typing_extensions.Literal[1, 1, 1]  # twice
   |                              ^
help: Remove duplicates
   |
25 | # error: 33 [duplicate-literal-member] "Duplicate literal member `1`"
   - typing_extensions.Literal[1, 1, 1]  # twice
26 + typing_extensions.Literal[1]  # twice
   |
```

## Nested aliases

A duplicate inside an inner literal is reported only once, even when the literal appears in a larger
alias. Literals without duplicated values are accepted.

```pyi
from typing import Literal

# snapshot: duplicate-literal-member
MyType = Literal["foo", Literal[True, False, True], "bar"]  # PYI062
```

```snapshot
error[PYI062]: Duplicate literal member `True`
 --> src/mdtest_snippet.pyi:4:46
  |
4 | MyType = Literal["foo", Literal[True, False, True], "bar"]  # PYI062
  |                                              ^^^^
help: Remove duplicates
  |
3 | # snapshot: duplicate-literal-member
  - MyType = Literal["foo", Literal[True, False, True], "bar"]  # PYI062
4 + MyType = Literal["foo", True, False, "bar"]  # PYI062
5 | n: Literal["No", "duplicates", "here", 1, "1"]
  |
```

```pyi
n: Literal["No", "duplicates", "here", 1, "1"]
Literal[Literal[1]]  # no duplicate
# snapshot: duplicate-literal-member
Literal[Literal[Literal[1], Literal[1]]]  # once
```

```snapshot
error[PYI062]: Duplicate literal member `1`
 --> src/mdtest_snippet.pyi:8:37
  |
8 | Literal[Literal[Literal[1], Literal[1]]]  # once
  |                                     ^
help: Remove duplicates
  |
7 | # snapshot: duplicate-literal-member
  - Literal[Literal[Literal[1], Literal[1]]]  # once
8 + Literal[1]  # once
9 | # error: 45 [duplicate-literal-member] "Duplicate literal member `1`"
  |
```

```pyi
# error: 45 [duplicate-literal-member] "Duplicate literal member `1`"
Literal[Literal[1], Literal[Literal[Literal[1]]]]  # once
```

## Non-literal subscript members and side effects

Non-`Literal` subscript expressions are preserved when deduplicating other members, while
expressions with potential side effects are not deduplicated.

```py
from typing import Literal, get_args

values = ["a"]
# snapshot: duplicate-literal-member
x: Literal[1, 1, values[0]]

it = iter("ab")
print(get_args(Literal[next(it)[0], next(it)[0]]))
print(get_args(Literal[values[0], values[0]]))

pairs = [(1, 2)]
# snapshot: duplicate-literal-member
y: Literal[Literal[pairs[0]], 1, 1]

t = (1, 2)
# snapshot: duplicate-literal-member
z: Literal[Literal[t], t]
```

```snapshot
error[PYI062]: Duplicate literal member `1`
 --> src/mdtest_snippet.py:5:15
  |
5 | x: Literal[1, 1, values[0]]
  |               ^
help: Remove duplicates
  |
4 | # snapshot: duplicate-literal-member
  - x: Literal[1, 1, values[0]]
5 + x: Literal[1, values[0]]
6 |
  |

error[PYI062]: Duplicate literal member `1`
  --> src/mdtest_snippet.py:13:34
   |
13 | y: Literal[Literal[pairs[0]], 1, 1]
   |                                  ^
help: Remove duplicates
   |
12 | # snapshot: duplicate-literal-member
   - y: Literal[Literal[pairs[0]], 1, 1]
13 + y: Literal[pairs[0], 1]
14 |
   |
note: This is an unsafe fix and may change runtime behavior

error[PYI062]: Duplicate literal member `t`
  --> src/mdtest_snippet.py:17:24
   |
17 | z: Literal[Literal[t], t]
   |                        ^
help: Remove duplicates
   |
16 | # snapshot: duplicate-literal-member
   - z: Literal[Literal[t], t]
17 + z: Literal[t]
   |
note: This is an unsafe fix and may change runtime behavior
```
