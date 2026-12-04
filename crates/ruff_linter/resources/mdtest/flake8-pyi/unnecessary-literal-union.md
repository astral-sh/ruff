# `unnecessary-literal-union` (`PYI030`)

```toml
target-version = "py315"
lint.select = ["PYI030"]
```

## Literal unions

A union of `Literal` members can be combined into a single `Literal`. Standalone literals are
accepted.

```pyi
import typing
import typing_extensions
from typing import Literal
```

```pyi
field1: Literal[1]  # OK
```

```pyi
# snapshot: unnecessary-literal-union
field2: Literal[1] | Literal[2]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
 --> src/mdtest_snippet.pyi:6:9
  |
6 | field2: Literal[1] | Literal[2]  # Error
  |         ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
  |
5 | # snapshot: unnecessary-literal-union
  - field2: Literal[1] | Literal[2]  # Error
6 + field2: Literal[1, 2]  # Error
7 | # snapshot: unnecessary-literal-union
  |
```

The same rewrite applies in function parameter and return annotations.

```pyi
# snapshot: unnecessary-literal-union
def func1(arg1: Literal[1] | Literal[2]):  # Error
    print(arg1)
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
 --> src/mdtest_snippet.pyi:8:17
  |
8 | def func1(arg1: Literal[1] | Literal[2]):  # Error
  |                 ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
  |
7 | # snapshot: unnecessary-literal-union
  - def func1(arg1: Literal[1] | Literal[2]):  # Error
8 + def func1(arg1: Literal[1, 2]):  # Error
9 |     print(arg1)
  |
```

```pyi
# snapshot: unnecessary-literal-union
def func2() -> Literal[1] | Literal[2]:  # Error
    return "my Literal[1]ing"
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:11:16
   |
11 | def func2() -> Literal[1] | Literal[2]:  # Error
   |                ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
10 | # snapshot: unnecessary-literal-union
   - def func2() -> Literal[1] | Literal[2]:  # Error
11 + def func2() -> Literal[1, 2]:  # Error
12 |     return "my Literal[1]ing"
   |
```

Other union members keep their relative positions, including when the literal members are not
adjacent.

```pyi
# snapshot: unnecessary-literal-union
field3: Literal[1] | Literal[2] | str  # Error
# snapshot: unnecessary-literal-union
field4: str | Literal[1] | Literal[2]  # Error
# snapshot: unnecessary-literal-union
field5: Literal[1] | str | Literal[2]  # Error
# error: [unnecessary-literal-union]
field6: Literal[1] | bool | Literal[2] | str  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:14:9
   |
14 | field3: Literal[1] | Literal[2] | str  # Error
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
13 | # snapshot: unnecessary-literal-union
   - field3: Literal[1] | Literal[2] | str  # Error
14 + field3: Literal[1, 2] | str  # Error
15 | # snapshot: unnecessary-literal-union
   |


error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:16:9
   |
16 | field4: str | Literal[1] | Literal[2]  # Error
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
15 | # snapshot: unnecessary-literal-union
   - field4: str | Literal[1] | Literal[2]  # Error
16 + field4: Literal[1, 2] | str  # Error
17 | # snapshot: unnecessary-literal-union
   |


error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:18:9
   |
18 | field5: Literal[1] | str | Literal[2]  # Error
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
17 | # snapshot: unnecessary-literal-union
   - field5: Literal[1] | str | Literal[2]  # Error
18 + field5: Literal[1, 2] | str  # Error
19 | # error: [unnecessary-literal-union]
   |
```

Assignments, parentheses, and generic parent expressions preserve their surrounding syntax.

```pyi
# snapshot: unnecessary-literal-union
field7 = Literal[1] | Literal[2]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:22:10
   |
22 | field7 = Literal[1] | Literal[2]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
21 | # snapshot: unnecessary-literal-union
   - field7 = Literal[1] | Literal[2]  # Error
22 + field7 = Literal[1, 2]  # Error
23 | # snapshot: unnecessary-literal-union
   |
```

```pyi
# snapshot: unnecessary-literal-union
field8: Literal[1] | (Literal[2] | str)  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:24:9
   |
24 | field8: Literal[1] | (Literal[2] | str)  # Error
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
23 | # snapshot: unnecessary-literal-union
   - field8: Literal[1] | (Literal[2] | str)  # Error
24 + field8: Literal[1, 2] | str  # Error
25 | # error: [unnecessary-literal-union]
   |
```

```pyi
# error: [unnecessary-literal-union]
field9: Literal[1] | (Literal[2] | str)  # Error
# snapshot: unnecessary-literal-union
field10: (Literal[1] | str) | Literal[2]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:28:10
   |
28 | field10: (Literal[1] | str) | Literal[2]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
27 | # snapshot: unnecessary-literal-union
   - field10: (Literal[1] | str) | Literal[2]  # Error
28 + field10: Literal[1, 2] | str  # Error
29 | # snapshot: unnecessary-literal-union
   |
```

```pyi
# snapshot: unnecessary-literal-union
field11: dict[Literal[1] | Literal[2], str]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:30:15
   |
30 | field11: dict[Literal[1] | Literal[2], str]  # Error
   |               ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
29 | # snapshot: unnecessary-literal-union
   - field11: dict[Literal[1] | Literal[2], str]  # Error
30 + field11: dict[Literal[1, 2], str]  # Error
31 | # snapshot: unnecessary-literal-union
   |
```

Three or more literal members can be combined, even alongside another union member or when their
values have different types.

```pyi
# snapshot: unnecessary-literal-union
field12: Literal[1] | Literal[2] | Literal[3]  # Error
# error: [unnecessary-literal-union]
field13: Literal[1] | Literal[2] | Literal[3] | Literal[4]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2, 3]`
  --> src/mdtest_snippet.pyi:32:10
   |
32 | field12: Literal[1] | Literal[2] | Literal[3]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
31 | # snapshot: unnecessary-literal-union
   - field12: Literal[1] | Literal[2] | Literal[3]  # Error
32 + field12: Literal[1, 2, 3]  # Error
33 | # error: [unnecessary-literal-union]
   |
```

```pyi
# snapshot: unnecessary-literal-union
field14: Literal[1] | Literal[2] | str | Literal[3]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2, 3]`
  --> src/mdtest_snippet.pyi:36:10
   |
36 | field14: Literal[1] | Literal[2] | str | Literal[3]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
35 | # snapshot: unnecessary-literal-union
   - field14: Literal[1] | Literal[2] | str | Literal[3]  # Error
36 + field14: Literal[1, 2, 3] | str  # Error
37 | # snapshot: unnecessary-literal-union
   |
```

```pyi
# snapshot: unnecessary-literal-union
field15: Literal[1] | Literal["foo"] | Literal[True]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, "foo", True]`
  --> src/mdtest_snippet.pyi:38:10
   |
38 | field15: Literal[1] | Literal["foo"] | Literal[True]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
37 | # snapshot: unnecessary-literal-union
   - field15: Literal[1] | Literal["foo"] | Literal[True]  # Error
38 + field15: Literal[1, "foo", True]  # Error
39 | # snapshot: unnecessary-literal-union
   |
```

A repeated value is still reported here; literals in separate generic arguments are not combined.

```pyi
# snapshot: unnecessary-literal-union
field16: Literal[1] | Literal[1]  # OK
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 1]`
  --> src/mdtest_snippet.pyi:40:10
   |
40 | field16: Literal[1] | Literal[1]  # OK
   |          ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
39 | # snapshot: unnecessary-literal-union
   - field16: Literal[1] | Literal[1]  # OK
40 + field16: Literal[1, 1]  # OK
41 | field17: Literal[1] | dict[Literal[2], str]  # OK
   |
```

```pyi
field17: Literal[1] | dict[Literal[2], str]  # OK

# Shouldn't emit if not in a union parent
field18: dict[Literal[1], Literal[2]]  # OK
```

The first literal’s spelling is used for the replacement.

```pyi
# snapshot: unnecessary-literal-union
field19: typing.Literal[1] | typing.Literal[2]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:46:10
   |
46 | field19: typing.Literal[1] | typing.Literal[2]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
45 | # snapshot: unnecessary-literal-union
   - field19: typing.Literal[1] | typing.Literal[2]  # Error
46 + field19: typing.Literal[1, 2]  # Error
47 | # snapshot: unnecessary-literal-union
   |
```

Comments removed from a multiline literal make the fix unsafe.

```pyi
# snapshot: unnecessary-literal-union
field20: typing.Union[
    Literal[
        1  # test
    ],
    Literal[2],
]  # Error, newline and comment will not be emitted in message
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:48:10
   |
48 |   field20: typing.Union[
   |  __________^
49 | |     Literal[
50 | |         1  # test
51 | |     ],
52 | |     Literal[2],
53 | | ]  # Error, newline and comment will not be emitted in message
   | |_^
help: Replace with a single `Literal`
   |
47 | # snapshot: unnecessary-literal-union
   - field20: typing.Union[
   -     Literal[
   -         1  # test
   -     ],
   -     Literal[2],
   - ]  # Error, newline and comment will not be emitted in message
48 + field20: Literal[1, 2]  # Error, newline and comment will not be emitted in message
49 | # snapshot: unnecessary-literal-union
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiple literal values, `typing.Union`, and `typing_extensions.Literal` are supported.

```pyi
# snapshot: unnecessary-literal-union
field21: Literal[1, 2] | Literal[3, 4]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2, 3, 4]`
  --> src/mdtest_snippet.pyi:55:10
   |
55 | field21: Literal[1, 2] | Literal[3, 4]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
54 | # snapshot: unnecessary-literal-union
   - field21: Literal[1, 2] | Literal[3, 4]  # Error
55 + field21: Literal[1, 2, 3, 4]  # Error
56 | # snapshot: unnecessary-literal-union
   |
```

```pyi
# snapshot: unnecessary-literal-union
field22: typing.Union[Literal[1], Literal[2]]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:57:10
   |
57 | field22: typing.Union[Literal[1], Literal[2]]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
56 | # snapshot: unnecessary-literal-union
   - field22: typing.Union[Literal[1], Literal[2]]  # Error
57 + field22: Literal[1, 2]  # Error
58 | # snapshot: unnecessary-literal-union
   |
```

```pyi
# snapshot: unnecessary-literal-union
field23: typing_extensions.Literal[1] | typing_extensions.Literal[2]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:59:10
   |
59 | field23: typing_extensions.Literal[1] | typing_extensions.Literal[2]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
58 | # snapshot: unnecessary-literal-union
   - field23: typing_extensions.Literal[1] | typing_extensions.Literal[2]  # Error
59 + field23: typing_extensions.Literal[1, 2]  # Error
60 | # snapshot: unnecessary-literal-union
   |
```

Nested and mixed union spellings are reported once and flattened in the replacement. The first
literal subscript determines the replacement’s qualifier.

```pyi
# snapshot: unnecessary-literal-union
field24: typing.Union[Literal[1], typing.Union[Literal[2], str]]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:61:10
   |
61 | field24: typing.Union[Literal[1], typing.Union[Literal[2], str]]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
60 | # snapshot: unnecessary-literal-union
   - field24: typing.Union[Literal[1], typing.Union[Literal[2], str]]  # Error
61 + field24: typing.Union[Literal[1, 2], str]  # Error
62 | # snapshot: unnecessary-literal-union
   |
```

```pyi
# snapshot: unnecessary-literal-union
field25: typing.Union[Literal[1], Literal[2] | str]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2]`
  --> src/mdtest_snippet.pyi:63:10
   |
63 | field25: typing.Union[Literal[1], Literal[2] | str]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
62 | # snapshot: unnecessary-literal-union
   - field25: typing.Union[Literal[1], Literal[2] | str]  # Error
63 + field25: typing.Union[Literal[1, 2], str]  # Error
64 | # snapshot: unnecessary-literal-union
   |
```

<!-- fmt:off -->

```pyi
# snapshot: unnecessary-literal-union
field24: typing.Union[Literal[1], typing.Union[Literal[2], typing.Union[Literal[3], Literal[4]]]]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2, 3, 4]`
  --> src/mdtest_snippet.pyi:65:10
   |
65 | field24: typing.Union[Literal[1], typing.Union[Literal[2], typing.Union[Literal[3], Literal[4]]]]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
64 | # snapshot: unnecessary-literal-union
   - field24: typing.Union[Literal[1], typing.Union[Literal[2], typing.Union[Literal[3], Literal[4]]]]  # Error
65 + field24: Literal[1, 2, 3, 4]  # Error
66 | # snapshot: unnecessary-literal-union
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
# snapshot: unnecessary-literal-union
field25: typing.Union[typing_extensions.Literal[1], typing.Union[Literal[2], typing.Union[Literal[3], Literal[4]]], str]  # Error
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal[1, 2, 3, 4]`
  --> src/mdtest_snippet.pyi:67:10
   |
67 | field25: typing.Union[typing_extensions.Literal[1], typing.Union[Literal[2], typing.Union[Literal[3], Literal[4]]], str]  # Error
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with a single `Literal`
   |
66 | # snapshot: unnecessary-literal-union
   - field25: typing.Union[typing_extensions.Literal[1], typing.Union[Literal[2], typing.Union[Literal[3], Literal[4]]], str]  # Error
67 + field25: typing.Union[typing_extensions.Literal[1, 2, 3, 4], str]  # Error
68 | field26: (
   |
```

<!-- fmt:on -->

An unsafe fix is required when combining the members removes either own-line or trailing comments.

```pyi
field26: (
    # snapshot: unnecessary-literal-union # First comment
    Literal["a", "b"]
    # Second comment
    | Literal["c", "d"]
)
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal["a", "b", "c", "d"]`
  --> src/mdtest_snippet.pyi:70:5
   |
70 | /     Literal["a", "b"]
71 | |     # Second comment
72 | |     | Literal["c", "d"]
   | |_______________________^
help: Replace with a single `Literal`
   |
69 |     # snapshot: unnecessary-literal-union # First comment
   -     Literal["a", "b"]
   -     # Second comment
   -     | Literal["c", "d"]
70 +     Literal["a", "b", "c", "d"]
71 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
field27: (
    Literal["a", "b"]  # snapshot: unnecessary-literal-union # First comment
    | Literal["c", "d"]  # Second comment
)
```

```snapshot
error[PYI030]: Multiple literal members in a union. Use a single literal, e.g. `Literal["a", "b", "c", "d"]`
  --> src/mdtest_snippet.pyi:75:5
   |
75 | /     Literal["a", "b"]  # snapshot: unnecessary-literal-union # First comment
76 | |     | Literal["c", "d"]  # Second comment
   | |_______________________^
help: Replace with a single `Literal`
   |
74 | field27: (
   -     Literal["a", "b"]  # snapshot: unnecessary-literal-union # First comment
   -     | Literal["c", "d"]  # Second comment
75 +     Literal["a", "b", "c", "d"]  # Second comment
76 | )
   |
note: This is an unsafe fix and may change runtime behavior
```
