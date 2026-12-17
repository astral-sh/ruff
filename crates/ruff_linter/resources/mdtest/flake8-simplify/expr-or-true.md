# `expr-or-true` (`SIM222`)

```toml
target-version = "py315"
lint.select = ["SIM222"]
```

## Boolean literal operands

In a condition, an `or` expression ending in `True` can be replaced with `True`, including a nested expression. The fix is unsafe.

```py
if a or True:  # snapshot: expr-or-true
    pass

if (a or b) or True:  # snapshot: expr-or-true
    pass

if a or (b or True):  # snapshot: expr-or-true
    pass
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
 --> src/mdtest_snippet.py:1:4
  |
1 | if a or True:  # snapshot: expr-or-true
  |    ^^^^^^^^^
help: Replace with `True`
  |
  - if a or True:  # snapshot: expr-or-true
1 + if True:  # snapshot: expr-or-true
2 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM222]: Use `True` instead of `... or True`
 --> src/mdtest_snippet.py:4:4
  |
4 | if (a or b) or True:  # snapshot: expr-or-true
  |    ^^^^^^^^^^^^^^^^
help: Replace with `True`
  |
3 |
  - if (a or b) or True:  # snapshot: expr-or-true
4 + if True:  # snapshot: expr-or-true
5 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM222]: Use `True` instead of `... or True`
 --> src/mdtest_snippet.py:7:10
  |
7 | if a or (b or True):  # snapshot: expr-or-true
  |          ^^^^^^^^^
help: Replace with `True`
  |
6 |
  - if a or (b or True):  # snapshot: expr-or-true
7 + if a or (True):  # snapshot: expr-or-true
8 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

An `and` expression and an existing literal `True` are not reported.

```py
if a and True:  # OK
    pass

if True:  # OK
    pass
```

## Short-circuit operands and contexts

An earlier call may have side effects, so Ruff does not remove it merely because `True`
follows it.

```py
def validate(self, value):
    return json.loads(value) or True  # OK
```

In a value-producing expression, Ruff preserves an unknown earlier operand. It removes
empty or false operands when a later operand determines the result, and cuts off
operands after one that is known to be truthy.

```py
# snapshot: expr-or-true
a or "" or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
 --> src/mdtest_snippet.py:4:6
  |
4 | a or "" or True  # SIM222
  |      ^^^^^^^^^^
help: Replace with `True`
  |
3 | # snapshot: expr-or-true
  - a or "" or True  # SIM222
4 + a or True  # SIM222
5 | # snapshot: expr-or-true
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or "foo" or True or "bar"  # SIM222
```

```snapshot
error[SIM222]: Use `"foo"` instead of `"foo" or ...`
 --> src/mdtest_snippet.py:6:6
  |
6 | a or "foo" or True or "bar"  # SIM222
  |      ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"foo"`
  |
5 | # snapshot: expr-or-true
  - a or "foo" or True or "bar"  # SIM222
6 + a or "foo"  # SIM222
7 | # snapshot: expr-or-true
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or 0 or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
 --> src/mdtest_snippet.py:8:6
  |
8 | a or 0 or True  # SIM222
  |      ^^^^^^^^^
help: Replace with `True`
  |
7 | # snapshot: expr-or-true
  - a or 0 or True  # SIM222
8 + a or True  # SIM222
9 | # snapshot: expr-or-true
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or 1 or True or 2  # SIM222
```

```snapshot
error[SIM222]: Use `1` instead of `1 or ...`
  --> src/mdtest_snippet.py:10:6
   |
10 | a or 1 or True or 2  # SIM222
   |      ^^^^^^^^^^^^^^
help: Replace with `1`
   |
9  | # snapshot: expr-or-true
   - a or 1 or True or 2  # SIM222
10 + a or 1  # SIM222
11 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or 0.0 or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:12:6
   |
12 | a or 0.0 or True  # SIM222
   |      ^^^^^^^^^^^
help: Replace with `True`
   |
11 | # snapshot: expr-or-true
   - a or 0.0 or True  # SIM222
12 + a or True  # SIM222
13 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or 0.1 or True or 0.2  # SIM222
```

```snapshot
error[SIM222]: Use `0.1` instead of `0.1 or ...`
  --> src/mdtest_snippet.py:14:6
   |
14 | a or 0.1 or True or 0.2  # SIM222
   |      ^^^^^^^^^^^^^^^^^^
help: Replace with `0.1`
   |
13 | # snapshot: expr-or-true
   - a or 0.1 or True or 0.2  # SIM222
14 + a or 0.1  # SIM222
15 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

Lists and calls to `list` are handled according to whether their contents are known to
be empty or nonempty.

```py
# snapshot: expr-or-true
a or [] or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:16:6
   |
16 | a or [] or True  # SIM222
   |      ^^^^^^^^^^
help: Replace with `True`
   |
15 | # snapshot: expr-or-true
   - a or [] or True  # SIM222
16 + a or True  # SIM222
17 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or list([]) or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:18:6
   |
18 | a or list([]) or True  # SIM222
   |      ^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
17 | # snapshot: expr-or-true
   - a or list([]) or True  # SIM222
18 + a or True  # SIM222
19 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or [1] or True or [2]  # SIM222
```

```snapshot
error[SIM222]: Use `[1]` instead of `[1] or ...`
  --> src/mdtest_snippet.py:20:6
   |
20 | a or [1] or True or [2]  # SIM222
   |      ^^^^^^^^^^^^^^^^^^
help: Replace with `[1]`
   |
19 | # snapshot: expr-or-true
   - a or [1] or True or [2]  # SIM222
20 + a or [1]  # SIM222
21 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or list([1]) or True or list([2])  # SIM222
```

```snapshot
error[SIM222]: Use `list([1])` instead of `list([1]) or ...`
  --> src/mdtest_snippet.py:22:6
   |
22 | a or list([1]) or True or list([2])  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `list([1])`
   |
21 | # snapshot: expr-or-true
   - a or list([1]) or True or list([2])  # SIM222
22 + a or list([1])  # SIM222
23 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

The same distinction applies to dictionaries and calls to `dict`.

```py
# snapshot: expr-or-true
a or {} or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:24:6
   |
24 | a or {} or True  # SIM222
   |      ^^^^^^^^^^
help: Replace with `True`
   |
23 | # snapshot: expr-or-true
   - a or {} or True  # SIM222
24 + a or True  # SIM222
25 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or dict() or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:26:6
   |
26 | a or dict() or True  # SIM222
   |      ^^^^^^^^^^^^^^
help: Replace with `True`
   |
25 | # snapshot: expr-or-true
   - a or dict() or True  # SIM222
26 + a or True  # SIM222
27 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or {1: 1} or True or {2: 2}  # SIM222
```

```snapshot
error[SIM222]: Use `{1: 1}` instead of `{1: 1} or ...`
  --> src/mdtest_snippet.py:28:6
   |
28 | a or {1: 1} or True or {2: 2}  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `{1: 1}`
   |
27 | # snapshot: expr-or-true
   - a or {1: 1} or True or {2: 2}  # SIM222
28 + a or {1: 1}  # SIM222
29 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or dict({1: 1}) or True or dict({2: 2})  # SIM222
```

```snapshot
error[SIM222]: Use `dict({1: 1})` instead of `dict({1: 1}) or ...`
  --> src/mdtest_snippet.py:30:6
   |
30 | a or dict({1: 1}) or True or dict({2: 2})  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict({1: 1})`
   |
29 | # snapshot: expr-or-true
   - a or dict({1: 1}) or True or dict({2: 2})  # SIM222
30 + a or dict({1: 1})  # SIM222
31 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

Empty and nonempty sets, including nested constructor calls, are recognized.

```py
# snapshot: expr-or-true
a or set() or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:32:6
   |
32 | a or set() or True  # SIM222
   |      ^^^^^^^^^^^^^
help: Replace with `True`
   |
31 | # snapshot: expr-or-true
   - a or set() or True  # SIM222
32 + a or True  # SIM222
33 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or set(set()) or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:34:6
   |
34 | a or set(set()) or True  # SIM222
   |      ^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
33 | # snapshot: expr-or-true
   - a or set(set()) or True  # SIM222
34 + a or True  # SIM222
35 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or {1} or True or {2}  # SIM222
```

```snapshot
error[SIM222]: Use `{1}` instead of `{1} or ...`
  --> src/mdtest_snippet.py:36:6
   |
36 | a or {1} or True or {2}  # SIM222
   |      ^^^^^^^^^^^^^^^^^^
help: Replace with `{1}`
   |
35 | # snapshot: expr-or-true
   - a or {1} or True or {2}  # SIM222
36 + a or {1}  # SIM222
37 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or set({1}) or True or set({2})  # SIM222
```

```snapshot
error[SIM222]: Use `set({1})` instead of `set({1}) or ...`
  --> src/mdtest_snippet.py:38:6
   |
38 | a or set({1}) or True or set({2})  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `set({1})`
   |
37 | # snapshot: expr-or-true
   - a or set({1}) or True or set({2})  # SIM222
38 + a or set({1})  # SIM222
39 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

Tuple literals and calls to `tuple` follow the same truthiness distinction.

```py
# snapshot: expr-or-true
a or () or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:40:6
   |
40 | a or () or True  # SIM222
   |      ^^^^^^^^^^
help: Replace with `True`
   |
39 | # snapshot: expr-or-true
   - a or () or True  # SIM222
40 + a or True  # SIM222
41 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or tuple(()) or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:42:6
   |
42 | a or tuple(()) or True  # SIM222
   |      ^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
41 | # snapshot: expr-or-true
   - a or tuple(()) or True  # SIM222
42 + a or True  # SIM222
43 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or (1,) or True or (2,)  # SIM222
```

```snapshot
error[SIM222]: Use `(1,)` instead of `(1,) or ...`
  --> src/mdtest_snippet.py:44:6
   |
44 | a or (1,) or True or (2,)  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^
help: Replace with `(1,)`
   |
43 | # snapshot: expr-or-true
   - a or (1,) or True or (2,)  # SIM222
44 + a or (1,)  # SIM222
45 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or tuple((1,)) or True or tuple((2,))  # SIM222
```

```snapshot
error[SIM222]: Use `tuple((1,))` instead of `tuple((1,)) or ...`
  --> src/mdtest_snippet.py:46:6
   |
46 | a or tuple((1,)) or True or tuple((2,))  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `tuple((1,))`
   |
45 | # snapshot: expr-or-true
   - a or tuple((1,)) or True or tuple((2,))  # SIM222
46 + a or tuple((1,))  # SIM222
47 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff also recognizes empty and nonempty `frozenset` calls.

```py
# snapshot: expr-or-true
a or frozenset() or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:48:6
   |
48 | a or frozenset() or True  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
47 | # snapshot: expr-or-true
   - a or frozenset() or True  # SIM222
48 + a or True  # SIM222
49 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or frozenset(frozenset()) or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
  --> src/mdtest_snippet.py:50:6
   |
50 | a or frozenset(frozenset()) or True  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
49 | # snapshot: expr-or-true
   - a or frozenset(frozenset()) or True  # SIM222
50 + a or True  # SIM222
51 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or frozenset({1}) or True or frozenset({2})  # SIM222
```

```snapshot
error[SIM222]: Use `frozenset({1})` instead of `frozenset({1}) or ...`
  --> src/mdtest_snippet.py:52:6
   |
52 | a or frozenset({1}) or True or frozenset({2})  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `frozenset({1})`
   |
51 | # snapshot: expr-or-true
   - a or frozenset({1}) or True or frozenset({2})  # SIM222
52 + a or frozenset({1})  # SIM222
53 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
a or frozenset(frozenset({1})) or True or frozenset(frozenset({2}))  # SIM222
```

```snapshot
error[SIM222]: Use `frozenset(frozenset({1}))` instead of `frozenset(frozenset({1})) or ...`
  --> src/mdtest_snippet.py:54:6
   |
54 | a or frozenset(frozenset({1})) or True or frozenset(frozenset({2}))  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `frozenset(frozenset({1}))`
   |
53 | # snapshot: expr-or-true
   - a or frozenset(frozenset({1})) or True or frozenset(frozenset({2}))  # SIM222
54 + a or frozenset(frozenset({1}))  # SIM222
55 | # Inside test `a` is simplified.
   |
note: This is an unsafe fix and may change runtime behavior
```

When the expression is used as a boolean test, Ruff can simplify the whole tested
expression to `True`. Both independently editable expressions in one condition are
reported.

```py
# Inside test `a` is simplified.

# snapshot: expr-or-true
bool(a or [1] or True or [2])  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:58:6
   |
58 | bool(a or [1] or True or [2])  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
57 | # snapshot: expr-or-true
   - bool(a or [1] or True or [2])  # SIM222
58 + bool(True)  # SIM222
59 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
assert a or [1] or True or [2]  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:60:8
   |
60 | assert a or [1] or True or [2]  # SIM222
   |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
59 | # snapshot: expr-or-true
   - assert a or [1] or True or [2]  # SIM222
60 + assert True  # SIM222
61 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
# snapshot: expr-or-true
if (a or [1] or True or [2]) and (a or [1] or True or [2]):  # SIM222
    pass
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:63:5
   |
63 | if (a or [1] or True or [2]) and (a or [1] or True or [2]):  # SIM222
   |     ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
62 | # snapshot: expr-or-true
   - if (a or [1] or True or [2]) and (a or [1] or True or [2]):  # SIM222
63 + if (True) and (a or [1] or True or [2]):  # SIM222
64 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:63:35
   |
63 | if (a or [1] or True or [2]) and (a or [1] or True or [2]):  # SIM222
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
62 | # snapshot: expr-or-true
   - if (a or [1] or True or [2]) and (a or [1] or True or [2]):  # SIM222
63 + if (a or [1] or True or [2]) and (True):  # SIM222
64 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
0 if a or [1] or True or [2] else 1  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:66:6
   |
66 | 0 if a or [1] or True or [2] else 1  # SIM222
   |      ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
65 | # snapshot: expr-or-true
   - 0 if a or [1] or True or [2] else 1  # SIM222
66 + 0 if True else 1  # SIM222
67 | # snapshot: expr-or-true
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
while a or [1] or True or [2]:  # SIM222
    pass
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:68:7
   |
68 | while a or [1] or True or [2]:  # SIM222
   |       ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
67 | # snapshot: expr-or-true
   - while a or [1] or True or [2]:  # SIM222
68 + while True:  # SIM222
69 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Each filter in a comprehension is a boolean test. List, set, dictionary, and generator
comprehensions all receive the same treatment.

```py
[
    0
    for a in range(10)
    for b in range(10)
    # snapshot: expr-or-true
    if a or [1] or True or [2]  # SIM222
    # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
    if b or [1] or True or [2]  # SIM222
]
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:75:8
   |
75 |     if a or [1] or True or [2]  # SIM222
   |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
74 |     # snapshot: expr-or-true
   -     if a or [1] or True or [2]  # SIM222
75 +     if True  # SIM222
76 |     # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
{
    0
    for a in range(10)
    for b in range(10)
    # snapshot: expr-or-true
    if a or [1] or True or [2]  # SIM222
    # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
    if b or [1] or True or [2]  # SIM222
}
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:84:8
   |
84 |     if a or [1] or True or [2]  # SIM222
   |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
83 |     # snapshot: expr-or-true
   -     if a or [1] or True or [2]  # SIM222
84 +     if True  # SIM222
85 |     # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
{
    0: 0
    for a in range(10)
    for b in range(10)
    # snapshot: expr-or-true
    if a or [1] or True or [2]  # SIM222
    # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
    if b or [1] or True or [2]  # SIM222
}
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:93:8
   |
93 |     if a or [1] or True or [2]  # SIM222
   |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
92 |     # snapshot: expr-or-true
   -     if a or [1] or True or [2]  # SIM222
93 +     if True  # SIM222
94 |     # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
(
    0
    for a in range(10)
    for b in range(10)
    # snapshot: expr-or-true
    if a or [1] or True or [2]  # SIM222
    # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
    if b or [1] or True or [2]  # SIM222
)
```

```snapshot
error[SIM222]: Use `True` instead of `... or True or ...`
   --> src/mdtest_snippet.py:102:8
    |
102 |     if a or [1] or True or [2]  # SIM222
    |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
    |
101 |     # snapshot: expr-or-true
    -     if a or [1] or True or [2]  # SIM222
102 +     if True  # SIM222
103 |     # error: 8 [expr-or-true] "Use `True` instead of `... or True or ...`"
    |
note: This is an unsafe fix and may change runtime behavior
```

Outside a boolean test, Ruff keeps value-producing operands. A comparison operand or an
argument to a function is still a value-producing expression, even if its enclosing
statement is a condition.

```py
# Outside test `a` is not simplified.


# snapshot: expr-or-true
if (a or [1] or True or [2]) == (a or [1]):  # SIM222
    pass
```

```snapshot
error[SIM222]: Use `[1]` instead of `[1] or ...`
   --> src/mdtest_snippet.py:110:10
    |
110 | if (a or [1] or True or [2]) == (a or [1]):  # SIM222
    |          ^^^^^^^^^^^^^^^^^^
help: Replace with `[1]`
    |
109 | # snapshot: expr-or-true
    - if (a or [1] or True or [2]) == (a or [1]):  # SIM222
110 + if (a or [1]) == (a or [1]):  # SIM222
111 |     pass
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
if f(a or [1] or True or [2]):  # SIM222
    pass
```

```snapshot
error[SIM222]: Use `[1]` instead of `[1] or ...`
   --> src/mdtest_snippet.py:113:11
    |
113 | if f(a or [1] or True or [2]):  # SIM222
    |           ^^^^^^^^^^^^^^^^^^
help: Replace with `[1]`
    |
112 | # snapshot: expr-or-true
    - if f(a or [1] or True or [2]):  # SIM222
113 + if f(a or [1]):  # SIM222
114 |     pass
    |
note: This is an unsafe fix and may change runtime behavior
```

A tuple in a return annotation is truthy, including when the annotation has surrounding
parentheses.

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7099
# snapshot: expr-or-true
def secondToTime(s0: int) -> (int, int, int) or str:
    m, s = divmod(s0, 60)
```

```snapshot
error[SIM222]: Use `(int, int, int)` instead of `(int, int, int) or ...`
   --> src/mdtest_snippet.py:117:30
    |
117 | def secondToTime(s0: int) -> (int, int, int) or str:
    |                              ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `(int, int, int)`
    |
116 | # snapshot: expr-or-true
    - def secondToTime(s0: int) -> (int, int, int) or str:
117 + def secondToTime(s0: int) -> (int, int, int):
118 |     m, s = divmod(s0, 60)
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: expr-or-true
def secondToTime(s0: int) -> ((int, int, int) or str):
    m, s = divmod(s0, 60)


```

<!-- fmt:on -->

```snapshot
error[SIM222]: Use `(int, int, int)` instead of `(int, int, int) or ...`
   --> src/mdtest_snippet.py:120:31
    |
120 | def secondToTime(s0: int) -> ((int, int, int) or str):
    |                               ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `(int, int, int)`
    |
119 | # snapshot: expr-or-true
    - def secondToTime(s0: int) -> ((int, int, int) or str):
120 + def secondToTime(s0: int) -> ((int, int, int)):
121 |     m, s = divmod(s0, 60)
    |
note: This is an unsafe fix and may change runtime behavior
```

An f-string is known to be truthy when Ruff can determine that at least one part is
nonempty. Unknown interpolations alone do not establish that.

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/9479
print(f"{a}{b}" or "bar")
print(f"{a}{''}" or "bar")
```

```py
# snapshot: expr-or-true
print(f"{''}{''}" or "bar")
```

```snapshot
error[SIM222]: Use `"bar"` instead of `... or "bar"`
   --> src/mdtest_snippet.py:128:7
    |
128 | print(f"{''}{''}" or "bar")
    |       ^^^^^^^^^^^^^^^^^^^^
help: Replace with `"bar"`
    |
127 | # snapshot: expr-or-true
    - print(f"{''}{''}" or "bar")
128 + print("bar")
129 | # snapshot: expr-or-true
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
print(f"{1}{''}" or "bar")
```

```snapshot
error[SIM222]: Use `f"{1}{''}"` instead of `f"{1}{''}" or ...`
   --> src/mdtest_snippet.py:130:7
    |
130 | print(f"{1}{''}" or "bar")
    |       ^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{1}{''}"`
    |
129 | # snapshot: expr-or-true
    - print(f"{1}{''}" or "bar")
130 + print(f"{1}{''}")
131 | # Regression test for: https://github.com/astral-sh/ruff/issues/14237
    |
note: This is an unsafe fix and may change runtime behavior
```

Unpacking may produce an empty collection, so these fallback expressions are not
reported.

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/14237
for x in [*a] or [None]:
    pass

for x in {*a} or [None]:
    pass

for x in (*a,) or [None]:
    pass

for x in {**a} or [None]:
    pass

for x in [*a, *b] or [None]:
    pass

for x in {*a, *b} or [None]:
    pass

for x in (*a, *b) or [None]:
    pass

for x in {**a, **b} or [None]:
    pass
```

Quoted annotations are not evaluated as ordinary boolean expressions.

```py
# https://github.com/astral-sh/ruff/issues/7127
def f(a: "'b' or 'c'"): ...
```

Bytes interpolations, debug expressions, lambdas, and generator expressions have their
own known-truthiness cases.

```py
# https://github.com/astral-sh/ruff/issues/20703
# snapshot: expr-or-true
print(f"{b''}" or "bar")  # SIM222
```

```snapshot
error[SIM222]: Use `f"{b''}"` instead of `f"{b''}" or ...`
   --> src/mdtest_snippet.py:159:7
    |
159 | print(f"{b''}" or "bar")  # SIM222
    |       ^^^^^^^^^^^^^^^^^
help: Replace with `f"{b''}"`
    |
158 | # snapshot: expr-or-true
    - print(f"{b''}" or "bar")  # SIM222
159 + print(f"{b''}")  # SIM222
160 | x = 1
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
x = 1
```

```py
# snapshot: expr-or-true
print(f"{x=}" or "bar")  # SIM222
```

```snapshot
error[SIM222]: Use `f"{x=}"` instead of `f"{x=}" or ...`
   --> src/mdtest_snippet.py:162:7
    |
162 | print(f"{x=}" or "bar")  # SIM222
    |       ^^^^^^^^^^^^^^^^
help: Replace with `f"{x=}"`
    |
161 | # snapshot: expr-or-true
    - print(f"{x=}" or "bar")  # SIM222
162 + print(f"{x=}")  # SIM222
163 | # snapshot: expr-or-true
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
(lambda: 1) or True  # SIM222
```

```snapshot
error[SIM222]: Use `lambda: 1` instead of `lambda: 1 or ...`
   --> src/mdtest_snippet.py:164:1
    |
164 | (lambda: 1) or True  # SIM222
    | ^^^^^^^^^^^^^^^^^^^
help: Replace with `lambda: 1`
    |
163 | # snapshot: expr-or-true
    - (lambda: 1) or True  # SIM222
164 + lambda: 1  # SIM222
165 | # snapshot: expr-or-true
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-or-true
(i for i in range(1)) or "bar"  # SIM222
```

```snapshot
error[SIM222]: Use `(i for i in range(1))` instead of `(i for i in range(1)) or ...`
   --> src/mdtest_snippet.py:166:1
    |
166 | (i for i in range(1)) or "bar"  # SIM222
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `(i for i in range(1))`
    |
165 | # snapshot: expr-or-true
    - (i for i in range(1)) or "bar"  # SIM222
166 + (i for i in range(1))  # SIM222
167 | # https://github.com/astral-sh/ruff/issues/21136
    |
note: This is an unsafe fix and may change runtime behavior
```

Constructing a tuple from a comprehension or generator does not establish that it
contains any items.

```py
# https://github.com/astral-sh/ruff/issues/21136
def get_items():
    return tuple(item for item in Item.objects.all()) or None  # OK


def get_items_list():
    return tuple([item for item in items]) or None  # OK


def get_items_set():
    return tuple({item for item in items}) or None  # OK
```

An empty string gives `tuple` a known empty input. Ruff does not make the same inference
for the other arguments shown here.

```py
# https://github.com/astral-sh/ruff/issues/21473
# snapshot: expr-or-true
tuple("") or True  # SIM222
```

```snapshot
error[SIM222]: Use `True` instead of `... or True`
   --> src/mdtest_snippet.py:180:1
    |
180 | tuple("") or True  # SIM222
    | ^^^^^^^^^^^^^^^^^
help: Replace with `True`
    |
179 | # snapshot: expr-or-true
    - tuple("") or True  # SIM222
180 + True  # SIM222
181 | tuple(t"") or True  # OK
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
tuple(t"") or True  # OK
tuple(0) or True  # OK
tuple(1) or True  # OK
tuple(False) or True  # OK
tuple(None) or True  # OK
tuple(...) or True  # OK
tuple(lambda x: x) or True  # OK
tuple(x for x in range(0)) or True  # OK
```

A nonempty literal part makes an f-string truthy, but an empty concatenated part and
potentially empty formatted values do not.

```py
# An f-string is guaranteed non-empty if any element is non-empty, even if others are indeterminate
# snapshot: expr-or-true
print(f"{x}abc" or "bar")  # SIM222
```

```snapshot
error[SIM222]: Use `f"{x}abc"` instead of `f"{x}abc" or ...`
   --> src/mdtest_snippet.py:191:7
    |
191 | print(f"{x}abc" or "bar")  # SIM222
    |       ^^^^^^^^^^^^^^^^^^
help: Replace with `f"{x}abc"`
    |
190 | # snapshot: expr-or-true
    - print(f"{x}abc" or "bar")  # SIM222
191 + print(f"{x}abc")  # SIM222
192 | # An empty f-string part in an implicit concatenation guarantees nothing
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# An empty f-string part in an implicit concatenation guarantees nothing
print(f"" f"{x}" or "bar")  # OK

# Regression test for: https://github.com/astral-sh/ruff/issues/21048
print(f"{'x':.0}" or "bar")  # OK
print(f"{x > y}" or "bar")  # OK

```

<!-- fmt:on -->

## Selecting only SIM222

Short-circuiting expressions for the selected rule are reported; expressions for `SIM223` are accepted when only `SIM222` is enabled.

```py
if a or f() or b or g() or True:  # OK
    pass

# snapshot: expr-or-true
if a or f() or True or g() or b:  # SIM222
    pass

# snapshot: expr-or-true
if True or f() or a or g() or b:  # SIM222
    pass

# snapshot: expr-or-true
if a or True or f() or b or g():  # SIM222
    pass


if a and f() and b and g() and False:  # OK
    pass

if a and f() and False and g() and b:  # OK
    pass

if False and f() and a and g() and b:  # OK
    pass

if a and False and f() and b and g():  # OK
    pass
```

```snapshot
error[SIM222]: Use `True` instead of `True or ...`
 --> src/mdtest_snippet.py:5:16
  |
5 | if a or f() or True or g() or b:  # SIM222
  |                ^^^^^^^^^^^^^^^^
help: Replace with `True`
  |
4 | # snapshot: expr-or-true
  - if a or f() or True or g() or b:  # SIM222
5 + if a or f() or True:  # SIM222
6 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM222]: Use `True` instead of `True or ...`
 --> src/mdtest_snippet.py:9:4
  |
9 | if True or f() or a or g() or b:  # SIM222
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
8  | # snapshot: expr-or-true
   - if True or f() or a or g() or b:  # SIM222
9  + if True:  # SIM222
10 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM222]: Use `True` instead of `... or True or ...`
  --> src/mdtest_snippet.py:13:4
   |
13 | if a or True or f() or b or g():  # SIM222
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `True`
   |
12 | # snapshot: expr-or-true
   - if a or True or f() or b or g():  # SIM222
13 + if True:  # SIM222
14 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```
