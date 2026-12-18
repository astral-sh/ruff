# `duplicate-union-member` (`PYI016`)

```toml
target-version = "py315"
lint.select = ["PYI016"]
```

## Union members

A duplicate type in an annotation is reported and removed. Non-union annotations and runtime
expressions using `|` are accepted.

```pyi
field1: str
```

```pyi
# snapshot: duplicate-union-member
field2: str | str  # PYI016: Duplicate union member `str`
```

```snapshot
error[PYI016]: Duplicate union member `str`
 --> src/mdtest_snippet.pyi:3:15
  |
3 | field2: str | str  # PYI016: Duplicate union member `str`
  |               ^^^
help: Remove duplicate union member `str`
  |
2 | # snapshot: duplicate-union-member
  - field2: str | str  # PYI016: Duplicate union member `str`
3 + field2: str  # PYI016: Duplicate union member `str`
4 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
def func1(arg1: int | int):  # PYI016: Duplicate union member `int`
    print(arg1)
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.pyi:5:23
  |
5 | def func1(arg1: int | int):  # PYI016: Duplicate union member `int`
  |                       ^^^
help: Remove duplicate union member `int`
  |
4 | # snapshot: duplicate-union-member
  - def func1(arg1: int | int):  # PYI016: Duplicate union member `int`
5 + def func1(arg1: int):  # PYI016: Duplicate union member `int`
6 |     print(arg1)
  |
```

```pyi
# snapshot: duplicate-union-member
def func2() -> str | str:  # PYI016: Duplicate union member `str`
    return "my string"
```

```snapshot
error[PYI016]: Duplicate union member `str`
 --> src/mdtest_snippet.pyi:8:22
  |
8 | def func2() -> str | str:  # PYI016: Duplicate union member `str`
  |                      ^^^
help: Remove duplicate union member `str`
  |
7 | # snapshot: duplicate-union-member
  - def func2() -> str | str:  # PYI016: Duplicate union member `str`
8 + def func2() -> str:  # PYI016: Duplicate union member `str`
9 |     return "my string"
  |
```

Duplicates can be adjacent or separated by another member.

```pyi
# snapshot: duplicate-union-member
field3: str | str | int  # PYI016: Duplicate union member `str`
```

```snapshot
error[PYI016]: Duplicate union member `str`
  --> src/mdtest_snippet.pyi:11:15
   |
11 | field3: str | str | int  # PYI016: Duplicate union member `str`
   |               ^^^
help: Remove duplicate union member `str`
   |
10 | # snapshot: duplicate-union-member
   - field3: str | str | int  # PYI016: Duplicate union member `str`
11 + field3: str | int  # PYI016: Duplicate union member `str`
12 | # error: [duplicate-union-member] "Duplicate union member `int`"
   |
```

```pyi
# error: [duplicate-union-member] "Duplicate union member `int`"
field4: int | int | str  # PYI016: Duplicate union member `int`
```

```pyi
# snapshot: duplicate-union-member
field5: str | int | str  # PYI016: Duplicate union member `str`
```

```snapshot
error[PYI016]: Duplicate union member `str`
  --> src/mdtest_snippet.pyi:15:21
   |
15 | field5: str | int | str  # PYI016: Duplicate union member `str`
   |                     ^^^
help: Remove duplicate union member `str`
   |
14 | # snapshot: duplicate-union-member
   - field5: str | int | str  # PYI016: Duplicate union member `str`
15 + field5: str | int  # PYI016: Duplicate union member `str`
16 | # error: [duplicate-union-member] "Duplicate union member `int`"
   |
```

```pyi
# error: [duplicate-union-member] "Duplicate union member `int`"
field6: int | bool | str | int  # PYI016: Duplicate union member `int`
```

```pyi
field7 = str | str
```

Parentheses in nested unions are removed or retained as needed by the fix.

```pyi
# snapshot: duplicate-union-member
field8: int | (str | int)  # PYI016: Duplicate union member `int`
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:20:22
   |
20 | field8: int | (str | int)  # PYI016: Duplicate union member `int`
   |                      ^^^
help: Remove duplicate union member `int`
   |
19 | # snapshot: duplicate-union-member
   - field8: int | (str | int)  # PYI016: Duplicate union member `int`
20 + field8: int | str  # PYI016: Duplicate union member `int`
21 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field9: int | (int | str)  # PYI016: Duplicate union member `int`
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:22:16
   |
22 | field9: int | (int | str)  # PYI016: Duplicate union member `int`
   |                ^^^
help: Remove duplicate union member `int`
   |
21 | # snapshot: duplicate-union-member
   - field9: int | (int | str)  # PYI016: Duplicate union member `int`
22 + field9: int | str  # PYI016: Duplicate union member `int`
23 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field10: (str | int) | str  # PYI016: Duplicate union member `str`
```

```snapshot
error[PYI016]: Duplicate union member `str`
  --> src/mdtest_snippet.pyi:24:24
   |
24 | field10: (str | int) | str  # PYI016: Duplicate union member `str`
   |                        ^^^
help: Remove duplicate union member `str`
   |
23 | # snapshot: duplicate-union-member
   - field10: (str | int) | str  # PYI016: Duplicate union member `str`
24 + field10: str | int  # PYI016: Duplicate union member `str`
25 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field11: dict[int | int, str]
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:26:21
   |
26 | field11: dict[int | int, str]
   |                     ^^^
help: Remove duplicate union member `int`
   |
25 | # snapshot: duplicate-union-member
   - field11: dict[int | int, str]
26 + field11: dict[int, str]
27 | import typing
   |
```

Parameterized types can themselves be union members. A repeated literal type is removed, while an
occurrence nested inside a different parent type is accepted.

```pyi
import typing
```

```pyi
# snapshot: duplicate-union-member
field15: typing.Literal[1] | typing.Literal[1]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `typing.Literal[1]`
  --> src/mdtest_snippet.pyi:29:30
   |
29 | field15: typing.Literal[1] | typing.Literal[1]  # Error
   |                              ^^^^^^^^^^^^^^^^^
help: Remove duplicate union member `typing.Literal[1]`
   |
28 | # snapshot: duplicate-union-member
   - field15: typing.Literal[1] | typing.Literal[1]  # Error
29 + field15: typing.Literal[1]  # Error
30 | field16: int | dict[int, str]  # OK
   |
```

```pyi
field16: int | dict[int, str]  # OK
field17: dict[int, int]  # OK
```

## `typing.Union` forms

Nested `typing.Union` expressions and mixtures with `|` are flattened when Ruff removes a duplicate.

```pyi
import typing
```

```pyi
# snapshot: duplicate-union-member
field19: typing.Union[int, int]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.pyi:3:28
  |
3 | field19: typing.Union[int, int]  # Error
  |                            ^^^
help: Remove duplicate union member `int`
  |
2 | # snapshot: duplicate-union-member
  - field19: typing.Union[int, int]  # Error
3 + field19: int  # Error
4 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
field20: typing.Union[int, typing.Union[int, str]]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.pyi:5:41
  |
5 | field20: typing.Union[int, typing.Union[int, str]]  # Error
  |                                         ^^^
help: Remove duplicate union member `int`
  |
4 | # snapshot: duplicate-union-member
  - field20: typing.Union[int, typing.Union[int, str]]  # Error
5 + field20: typing.Union[int, str]  # Error
6 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
field21: typing.Union[int, int | str]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.pyi:7:28
  |
7 | field21: typing.Union[int, int | str]  # Error
  |                            ^^^
help: Remove duplicate union member `int`
  |
6 | # snapshot: duplicate-union-member
  - field21: typing.Union[int, int | str]  # Error
7 + field21: int | str  # Error
8 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
field26: typing.Union[typing.Union[int, int]]  # PYI016: Duplicate union member `int`
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.pyi:9:41
  |
9 | field26: typing.Union[typing.Union[int, int]]  # PYI016: Duplicate union member `int`
  |                                         ^^^
help: Remove duplicate union member `int`
   |
8  | # snapshot: duplicate-union-member
   - field26: typing.Union[typing.Union[int, int]]  # PYI016: Duplicate union member `int`
9  + field26: int  # PYI016: Duplicate union member `int`
10 | # snapshot: duplicate-union-member
   |
```

<!-- fmt:off -->

```pyi
# snapshot: duplicate-union-member
field27: typing.Union[typing.Union[typing.Union[int, int]]]  # PYI016: Duplicate union member `int`
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:11:54
   |
11 | field27: typing.Union[typing.Union[typing.Union[int, int]]]  # PYI016: Duplicate union member `int`
   |                                                      ^^^
help: Remove duplicate union member `int`
   |
10 | # snapshot: duplicate-union-member
   - field27: typing.Union[typing.Union[typing.Union[int, int]]]  # PYI016: Duplicate union member `int`
11 + field27: int  # PYI016: Duplicate union member `int`
12 | # snapshot: duplicate-union-member
   |
```

<!-- fmt:on -->

```pyi
# snapshot: duplicate-union-member
field28: typing.Union[int | int]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:13:29
   |
13 | field28: typing.Union[int | int]  # Error
   |                             ^^^
help: Remove duplicate union member `int`
   |
12 | # snapshot: duplicate-union-member
   - field28: typing.Union[int | int]  # Error
13 + field28: int  # Error
14 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field30: typing.Union[int, typing.Union[typing.Union[int, str]]]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:15:54
   |
15 | field30: typing.Union[int, typing.Union[typing.Union[int, str]]]  # Error
   |                                                      ^^^
help: Remove duplicate union member `int`
   |
14 | # snapshot: duplicate-union-member
   - field30: typing.Union[int, typing.Union[typing.Union[int, str]]]  # Error
15 + field30: typing.Union[int, str]  # Error
16 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field31: typing.Union[float, typing.Union[int | int]]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:17:49
   |
17 | field31: typing.Union[float, typing.Union[int | int]]  # Error
   |                                                 ^^^
help: Remove duplicate union member `int`
   |
16 | # snapshot: duplicate-union-member
   - field31: typing.Union[float, typing.Union[int | int]]  # Error
17 + field31: float | int  # Error
18 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field34: typing.Union[list[int], str] | typing.Union[bytes, list[int]]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `list[int]`
  --> src/mdtest_snippet.pyi:19:61
   |
19 | field34: typing.Union[list[int], str] | typing.Union[bytes, list[int]]  # Error
   |                                                             ^^^^^^^^^
help: Remove duplicate union member `list[int]`
   |
18 | # snapshot: duplicate-union-member
   - field34: typing.Union[list[int], str] | typing.Union[bytes, list[int]]  # Error
19 + field34: typing.Union[list[int], str, bytes]  # Error
   |
```

## Optional members

`typing.Optional[T]` contributes both `T` and `None` to the union. Repeated `None` members are
removed even when the equivalent types use different union spellings.

```pyi
import typing
```

```pyi
field37: typing.Optional[int]
field38: typing.Union[int, None]
```

```pyi
# snapshot: duplicate-union-member
field39: typing.Optional[None]
```

```snapshot
error[PYI016]: Duplicate union member `None`
 --> src/mdtest_snippet.pyi:5:26
  |
5 | field39: typing.Optional[None]
  |                          ^^^^
help: Remove duplicate union member `None`
  |
4 | # snapshot: duplicate-union-member
  - field39: typing.Optional[None]
5 + field39: None
6 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
field40: typing.Union[typing.Optional[int], None]
```

```snapshot
error[PYI016]: Duplicate union member `None`
 --> src/mdtest_snippet.pyi:7:45
  |
7 | field40: typing.Union[typing.Optional[int], None]
  |                                             ^^^^
help: Remove duplicate union member `None`
  |
6 | # snapshot: duplicate-union-member
  - field40: typing.Union[typing.Optional[int], None]
7 + field40: typing.Union[None, int]
8 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
field41: typing.Optional[typing.Union[int, None]]
```

```snapshot
error[PYI016]: Duplicate union member `None`
 --> src/mdtest_snippet.pyi:9:44
  |
9 | field41: typing.Optional[typing.Union[int, None]]
  |                                            ^^^^
help: Remove duplicate union member `None`
   |
8  | # snapshot: duplicate-union-member
   - field41: typing.Optional[typing.Union[int, None]]
9  + field41: typing.Union[None, int]
10 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field43: typing.Optional[int] | None
```

```snapshot
error[PYI016]: Duplicate union member `None`
  --> src/mdtest_snippet.pyi:11:33
   |
11 | field43: typing.Optional[int] | None
   |                                 ^^^^
help: Remove duplicate union member `None`
   |
10 | # snapshot: duplicate-union-member
   - field43: typing.Optional[int] | None
11 + field43: None | int
12 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field44: typing.Optional[int | None]
```

```snapshot
error[PYI016]: Duplicate union member `None`
  --> src/mdtest_snippet.pyi:13:32
   |
13 | field44: typing.Optional[int | None]
   |                                ^^^^
help: Remove duplicate union member `None`
   |
12 | # snapshot: duplicate-union-member
   - field44: typing.Optional[int | None]
13 + field44: None | int
14 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field46: typing.Union[typing.Optional[int], typing.Optional[dict]]
```

```snapshot
error[PYI016]: Duplicate union member `None`
  --> src/mdtest_snippet.pyi:15:45
   |
15 | field46: typing.Union[typing.Optional[int], typing.Optional[dict]]
   |                                             ^^^^^^^^^^^^^^^
help: Remove duplicate union member `None`
   |
14 | # snapshot: duplicate-union-member
   - field46: typing.Union[typing.Optional[int], typing.Optional[dict]]
15 + field46: typing.Union[None, int, dict]
16 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
field47: typing.Optional[int] | typing.Optional[dict]
```

```snapshot
error[PYI016]: Duplicate union member `None`
  --> src/mdtest_snippet.pyi:17:33
   |
17 | field47: typing.Optional[int] | typing.Optional[dict]
   |                                 ^^^^^^^^^^^^^^^
help: Remove duplicate union member `None`
   |
16 | # snapshot: duplicate-union-member
   - field47: typing.Optional[int] | typing.Optional[dict]
17 + field47: typing.Union[None, int, dict]
   |
```

## Quoted annotations

A duplicate inside a quoted annotation can be removed. A quoted expression used as one member of a larger union is left unchanged; that expression requires postponed annotations to avoid evaluation at runtime.

```py
# snapshot: duplicate-union-member
field35: "int | str | int"  # Error
field36: "int | str" | int  # Ok
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.py:2:23
  |
2 | field35: "int | str | int"  # Error
  |                       ^^^
help: Remove duplicate union member `int`
  |
1 | # snapshot: duplicate-union-member
  - field35: "int | str | int"  # Error
2 + field35: "int | str"  # Error
3 | field36: "int | str" | int  # Ok
  |
```

## Multiple duplicate members

Ruff reports each repeated member and removes all duplicates in one fix. Nonadjacent duplicates are removed without discarding the intervening member.

```pyi
# snapshot: duplicate-union-member
# error: 22 [duplicate-union-member] "Duplicate union member `int`"
field12: int | int | int  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.pyi:3:16
  |
3 | field12: int | int | int  # Error
  |                ^^^
help: Remove duplicate union member `int`
  |
2 | # error: 22 [duplicate-union-member] "Duplicate union member `int`"
  - field12: int | int | int  # Error
3 + field12: int  # Error
4 | # error: 16 [duplicate-union-member] "Duplicate union member `int`"
  |
```

```pyi
# error: 16 [duplicate-union-member] "Duplicate union member `int`"
# error: 22 [duplicate-union-member] "Duplicate union member `int`"
# error: 28 [duplicate-union-member] "Duplicate union member `int`"
field13: int | int | int | int  # Error
```

```pyi
# snapshot: duplicate-union-member
# error: 28 [duplicate-union-member] "Duplicate union member `int`"
field14: int | int | str | int  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:10:16
   |
10 | field14: int | int | str | int  # Error
   |                ^^^
help: Remove duplicate union member `int`
   |
9  | # error: 28 [duplicate-union-member] "Duplicate union member `int`"
   - field14: int | int | str | int  # Error
10 + field14: int | str  # Error
   |
```

## Nested unions with repeated members

Nested `typing.Union` and `|` expressions are flattened before duplicates are removed. Each duplicate is reported once, including members reached through nested expressions.

```pyi
import typing
```

```pyi
# snapshot: duplicate-union-member
# error: 59 [duplicate-union-member] "Duplicate union member `int`"
# error: 64 [duplicate-union-member] "Duplicate union member `int`"
field22: typing.Union[int, typing.Union[int, typing.Union[int, int]]]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
 --> src/mdtest_snippet.pyi:5:41
  |
5 | field22: typing.Union[int, typing.Union[int, typing.Union[int, int]]]  # Error
  |                                         ^^^
help: Remove duplicate union member `int`
  |
4 | # error: 64 [duplicate-union-member] "Duplicate union member `int`"
  - field22: typing.Union[int, typing.Union[int, typing.Union[int, int]]]  # Error
5 + field22: int  # Error
6 | # error: 41 [duplicate-union-member] "Duplicate union member `int`"
  |
```

<!-- fmt:off -->

```pyi
# error: 41 [duplicate-union-member] "Duplicate union member `int`"
# error: 46 [duplicate-union-member] "Duplicate union member `int`"
field24: typing.Union[int, typing.Union[int, int]]  # PYI016: Duplicate union member `int`
```

<!-- fmt:on -->

```pyi
# snapshot: duplicate-union-member
# error: 34 [duplicate-union-member] "Duplicate union member `int`"
field25: typing.Union[int, int | int]  # PYI016: Duplicate union member `int`
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:11:28
   |
11 | field25: typing.Union[int, int | int]  # PYI016: Duplicate union member `int`
   |                            ^^^
help: Remove duplicate union member `int`
   |
10 | # error: 34 [duplicate-union-member] "Duplicate union member `int`"
   - field25: typing.Union[int, int | int]  # PYI016: Duplicate union member `int`
11 + field25: int  # PYI016: Duplicate union member `int`
12 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
# error: 59 [duplicate-union-member] "Duplicate union member `int`"
field29: typing.Union[int, typing.Union[typing.Union[int, int]]]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:14:54
   |
14 | field29: typing.Union[int, typing.Union[typing.Union[int, int]]]  # Error
   |                                                      ^^^
help: Remove duplicate union member `int`
   |
13 | # error: 59 [duplicate-union-member] "Duplicate union member `int`"
   - field29: typing.Union[int, typing.Union[typing.Union[int, int]]]  # Error
14 + field29: int  # Error
15 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
# error: 55 [duplicate-union-member] "Duplicate union member `int`"
field32: typing.Union[float, typing.Union[int | int | int]]  # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:17:49
   |
17 | field32: typing.Union[float, typing.Union[int | int | int]]  # Error
   |                                                 ^^^
help: Remove duplicate union member `int`
   |
16 | # error: 55 [duplicate-union-member] "Duplicate union member `int`"
   - field32: typing.Union[float, typing.Union[int | int | int]]  # Error
17 + field32: float | int  # Error
18 | # snapshot: duplicate-union-member
   |
```

<!-- fmt:off -->

```pyi
# snapshot: duplicate-union-member
# error: 62 [duplicate-union-member] "Duplicate union member `int`"
# error: 68 [duplicate-union-member] "Duplicate union member `int`"
field33: typing.Union[typing.Union[int | int] | typing.Union[int | int]] # Error
```

```snapshot
error[PYI016]: Duplicate union member `int`
  --> src/mdtest_snippet.pyi:21:42
   |
21 | field33: typing.Union[typing.Union[int | int] | typing.Union[int | int]] # Error
   |                                          ^^^
help: Remove duplicate union member `int`
   |
20 | # error: 68 [duplicate-union-member] "Duplicate union member `int`"
   - field33: typing.Union[typing.Union[int | int] | typing.Union[int | int]] # Error
21 + field33: int # Error
   |
```

<!-- fmt:on -->

## Duplicates introduced by `Optional`

Expanding `Optional[T]` introduces a `None` member. Ruff removes both repeated `None` members and repeated explicit members, choosing the appropriate spelling for the remaining union.

```pyi
import typing
```

```pyi
# snapshot: duplicate-union-member
# error: 61 [duplicate-union-member] "Duplicate union member `int`"
field42: typing.Union[typing.Optional[int], typing.Optional[int]]
```

```snapshot
error[PYI016]: Duplicate union member `None`
 --> src/mdtest_snippet.pyi:4:45
  |
4 | field42: typing.Union[typing.Optional[int], typing.Optional[int]]
  |                                             ^^^^^^^^^^^^^^^
help: Remove duplicate union member `None`
  |
3 | # error: 61 [duplicate-union-member] "Duplicate union member `int`"
  - field42: typing.Union[typing.Optional[int], typing.Optional[int]]
4 + field42: typing.Union[None, int]
5 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
# error: 49 [duplicate-union-member] "Duplicate union member `int`"
field45: typing.Optional[int] | typing.Optional[int]
```

```snapshot
error[PYI016]: Duplicate union member `None`
 --> src/mdtest_snippet.pyi:7:33
  |
7 | field45: typing.Optional[int] | typing.Optional[int]
  |                                 ^^^^^^^^^^^^^^^
help: Remove duplicate union member `None`
  |
6 | # error: 49 [duplicate-union-member] "Duplicate union member `int`"
  - field45: typing.Optional[int] | typing.Optional[int]
7 + field45: typing.Union[None, int]
8 | # snapshot: duplicate-union-member
  |
```

```pyi
# snapshot: duplicate-union-member
# error: 72 [duplicate-union-member] "Duplicate union member `complex`"
field48: typing.Union[typing.Optional[typing.Union[complex, complex]], complex]
```

```snapshot
error[PYI016]: Duplicate union member `complex`
  --> src/mdtest_snippet.pyi:10:61
   |
10 | field48: typing.Union[typing.Optional[typing.Union[complex, complex]], complex]
   |                                                             ^^^^^^^
help: Remove duplicate union member `complex`
   |
9  | # error: 72 [duplicate-union-member] "Duplicate union member `complex`"
   - field48: typing.Union[typing.Optional[typing.Union[complex, complex]], complex]
10 + field48: typing.Union[None, complex]
11 | # snapshot: duplicate-union-member
   |
```

```pyi
# snapshot: duplicate-union-member
# error: 47 [duplicate-union-member] "Duplicate union member `complex`"
field49: typing.Optional[complex | complex] | complex
```

```snapshot
error[PYI016]: Duplicate union member `complex`
  --> src/mdtest_snippet.pyi:13:36
   |
13 | field49: typing.Optional[complex | complex] | complex
   |                                    ^^^^^^^
help: Remove duplicate union member `complex`
   |
12 | # error: 47 [duplicate-union-member] "Duplicate union member `complex`"
   - field49: typing.Optional[complex | complex] | complex
13 + field49: None | complex
   |
```
