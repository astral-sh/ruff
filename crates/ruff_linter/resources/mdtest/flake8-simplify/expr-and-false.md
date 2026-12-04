# `expr-and-false` (`SIM223`)

```toml
target-version = "py315"
lint.select = ["SIM223"]
```

## Boolean literal operands

In a condition, an `and` expression ending in `False` can be replaced with `False`, including a nested expression. The fix is unsafe.

```py
if a and False:  # snapshot: expr-and-false
    pass

if (a or b) and False:  # snapshot: expr-and-false
    pass

if a or (b and False):  # snapshot: expr-and-false
    pass
```

```snapshot
error[SIM223]: Use `False` instead of `... and False`
 --> src/mdtest_snippet.py:1:4
  |
1 | if a and False:  # snapshot: expr-and-false
  |    ^^^^^^^^^^^
help: Replace with `False`
  |
  - if a and False:  # snapshot: expr-and-false
1 + if False:  # snapshot: expr-and-false
2 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM223]: Use `False` instead of `... and False`
 --> src/mdtest_snippet.py:4:4
  |
4 | if (a or b) and False:  # snapshot: expr-and-false
  |    ^^^^^^^^^^^^^^^^^^
help: Replace with `False`
  |
3 |
  - if (a or b) and False:  # snapshot: expr-and-false
4 + if False:  # snapshot: expr-and-false
5 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM223]: Use `False` instead of `... and False`
 --> src/mdtest_snippet.py:7:10
  |
7 | if a or (b and False):  # snapshot: expr-and-false
  |          ^^^^^^^^^^^
help: Replace with `False`
  |
6 |
  - if a or (b and False):  # snapshot: expr-and-false
7 + if a or (False):  # snapshot: expr-and-false
8 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

An `or` expression and an existing literal `False` are not reported.

```py
if a or False:
    pass

if False:
    pass
```

## Short-circuit operands and contexts

Ruff offers an unsafe fix for redundant `and` operands. In a value-producing expression,
Ruff preserves an unknown earlier operand. It removes truthy operands when a later
operand determines the result, and cuts off operands after one that is known to be
falsy.

```py
# snapshot: expr-and-false
a and "" and False  # SIM223
```

```snapshot
error[SIM223]: Use `""` instead of `"" and ...`
 --> src/mdtest_snippet.py:2:7
  |
2 | a and "" and False  # SIM223
  |       ^^^^^^^^^^^^
help: Replace with `""`
  |
1 | # snapshot: expr-and-false
  - a and "" and False  # SIM223
2 + a and ""  # SIM223
3 | # snapshot: expr-and-false
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and "foo" and False and "bar"  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
 --> src/mdtest_snippet.py:4:7
  |
4 | a and "foo" and False and "bar"  # SIM223
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
  |
3 | # snapshot: expr-and-false
  - a and "foo" and False and "bar"  # SIM223
4 + a and False  # SIM223
5 | # snapshot: expr-and-false
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and 0 and False  # SIM223
```

```snapshot
error[SIM223]: Use `0` instead of `0 and ...`
 --> src/mdtest_snippet.py:6:7
  |
6 | a and 0 and False  # SIM223
  |       ^^^^^^^^^^^
help: Replace with `0`
  |
5 | # snapshot: expr-and-false
  - a and 0 and False  # SIM223
6 + a and 0  # SIM223
7 | # snapshot: expr-and-false
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and 1 and False and 2  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
 --> src/mdtest_snippet.py:8:7
  |
8 | a and 1 and False and 2  # SIM223
  |       ^^^^^^^^^^^^^^^^^
help: Replace with `False`
  |
7 | # snapshot: expr-and-false
  - a and 1 and False and 2  # SIM223
8 + a and False  # SIM223
9 | # snapshot: expr-and-false
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and 0.0 and False  # SIM223
```

```snapshot
error[SIM223]: Use `0.0` instead of `0.0 and ...`
  --> src/mdtest_snippet.py:10:7
   |
10 | a and 0.0 and False  # SIM223
   |       ^^^^^^^^^^^^^
help: Replace with `0.0`
   |
9  | # snapshot: expr-and-false
   - a and 0.0 and False  # SIM223
10 + a and 0.0  # SIM223
11 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and 0.1 and False and 0.2  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:12:7
   |
12 | a and 0.1 and False and 0.2  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
11 | # snapshot: expr-and-false
   - a and 0.1 and False and 0.2  # SIM223
12 + a and False  # SIM223
13 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

Lists and calls to `list` are handled according to whether their contents are known to
be empty or nonempty.

```py
# snapshot: expr-and-false
a and [] and False  # SIM223
```

```snapshot
error[SIM223]: Use `[]` instead of `[] and ...`
  --> src/mdtest_snippet.py:14:7
   |
14 | a and [] and False  # SIM223
   |       ^^^^^^^^^^^^
help: Replace with `[]`
   |
13 | # snapshot: expr-and-false
   - a and [] and False  # SIM223
14 + a and []  # SIM223
15 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and list([]) and False  # SIM223
```

```snapshot
error[SIM223]: Use `list([])` instead of `list([]) and ...`
  --> src/mdtest_snippet.py:16:7
   |
16 | a and list([]) and False  # SIM223
   |       ^^^^^^^^^^^^^^^^^^
help: Replace with `list([])`
   |
15 | # snapshot: expr-and-false
   - a and list([]) and False  # SIM223
16 + a and list([])  # SIM223
17 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and [1] and False and [2]  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:18:7
   |
18 | a and [1] and False and [2]  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
17 | # snapshot: expr-and-false
   - a and [1] and False and [2]  # SIM223
18 + a and False  # SIM223
19 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and list([1]) and False and list([2])  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:20:7
   |
20 | a and list([1]) and False and list([2])  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
19 | # snapshot: expr-and-false
   - a and list([1]) and False and list([2])  # SIM223
20 + a and False  # SIM223
21 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

The same distinction applies to dictionaries and calls to `dict`.

```py
# snapshot: expr-and-false
a and {} and False  # SIM223
```

```snapshot
error[SIM223]: Use `{}` instead of `{} and ...`
  --> src/mdtest_snippet.py:22:7
   |
22 | a and {} and False  # SIM223
   |       ^^^^^^^^^^^^
help: Replace with `{}`
   |
21 | # snapshot: expr-and-false
   - a and {} and False  # SIM223
22 + a and {}  # SIM223
23 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and dict() and False  # SIM223
```

```snapshot
error[SIM223]: Use `dict()` instead of `dict() and ...`
  --> src/mdtest_snippet.py:24:7
   |
24 | a and dict() and False  # SIM223
   |       ^^^^^^^^^^^^^^^^
help: Replace with `dict()`
   |
23 | # snapshot: expr-and-false
   - a and dict() and False  # SIM223
24 + a and dict()  # SIM223
25 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and {1: 1} and False and {2: 2}  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:26:7
   |
26 | a and {1: 1} and False and {2: 2}  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
25 | # snapshot: expr-and-false
   - a and {1: 1} and False and {2: 2}  # SIM223
26 + a and False  # SIM223
27 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and dict({1: 1}) and False and dict({2: 2})  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:28:7
   |
28 | a and dict({1: 1}) and False and dict({2: 2})  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
27 | # snapshot: expr-and-false
   - a and dict({1: 1}) and False and dict({2: 2})  # SIM223
28 + a and False  # SIM223
29 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

Empty and nonempty sets, including nested constructor calls, are recognized.

```py
# snapshot: expr-and-false
a and set() and False  # SIM223
```

```snapshot
error[SIM223]: Use `set()` instead of `set() and ...`
  --> src/mdtest_snippet.py:30:7
   |
30 | a and set() and False  # SIM223
   |       ^^^^^^^^^^^^^^^
help: Replace with `set()`
   |
29 | # snapshot: expr-and-false
   - a and set() and False  # SIM223
30 + a and set()  # SIM223
31 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and set(set()) and False  # SIM223
```

```snapshot
error[SIM223]: Use `set(set())` instead of `set(set()) and ...`
  --> src/mdtest_snippet.py:32:7
   |
32 | a and set(set()) and False  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^
help: Replace with `set(set())`
   |
31 | # snapshot: expr-and-false
   - a and set(set()) and False  # SIM223
32 + a and set(set())  # SIM223
33 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and {1} and False and {2}  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:34:7
   |
34 | a and {1} and False and {2}  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
33 | # snapshot: expr-and-false
   - a and {1} and False and {2}  # SIM223
34 + a and False  # SIM223
35 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and set({1}) and False and set({2})  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:36:7
   |
36 | a and set({1}) and False and set({2})  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
35 | # snapshot: expr-and-false
   - a and set({1}) and False and set({2})  # SIM223
36 + a and False  # SIM223
37 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

Tuple literals and calls to `tuple` follow the same truthiness distinction.

```py
# snapshot: expr-and-false
a and () and False  # SIM223
```

```snapshot
error[SIM223]: Use `()` instead of `() and ...`
  --> src/mdtest_snippet.py:38:7
   |
38 | a and () and False  # SIM223
   |       ^^^^^^^^^^^^
help: Replace with `()`
   |
37 | # snapshot: expr-and-false
   - a and () and False  # SIM223
38 + a and ()  # SIM223
39 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and tuple(()) and False  # SIM223
```

```snapshot
error[SIM223]: Use `tuple(())` instead of `tuple(()) and ...`
  --> src/mdtest_snippet.py:40:7
   |
40 | a and tuple(()) and False  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^
help: Replace with `tuple(())`
   |
39 | # snapshot: expr-and-false
   - a and tuple(()) and False  # SIM223
40 + a and tuple(())  # SIM223
41 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and (1,) and False and (2,)  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:42:7
   |
42 | a and (1,) and False and (2,)  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
41 | # snapshot: expr-and-false
   - a and (1,) and False and (2,)  # SIM223
42 + a and False  # SIM223
43 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and tuple((1,)) and False and tuple((2,))  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:44:7
   |
44 | a and tuple((1,)) and False and tuple((2,))  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
43 | # snapshot: expr-and-false
   - a and tuple((1,)) and False and tuple((2,))  # SIM223
44 + a and False  # SIM223
45 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff also recognizes empty and nonempty `frozenset` calls.

```py
# snapshot: expr-and-false
a and frozenset() and False  # SIM223
```

```snapshot
error[SIM223]: Use `frozenset()` instead of `frozenset() and ...`
  --> src/mdtest_snippet.py:46:7
   |
46 | a and frozenset() and False  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `frozenset()`
   |
45 | # snapshot: expr-and-false
   - a and frozenset() and False  # SIM223
46 + a and frozenset()  # SIM223
47 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and frozenset(frozenset()) and False  # SIM223
```

```snapshot
error[SIM223]: Use `frozenset(frozenset())` instead of `frozenset(frozenset()) and ...`
  --> src/mdtest_snippet.py:48:7
   |
48 | a and frozenset(frozenset()) and False  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `frozenset(frozenset())`
   |
47 | # snapshot: expr-and-false
   - a and frozenset(frozenset()) and False  # SIM223
48 + a and frozenset(frozenset())  # SIM223
49 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and frozenset({1}) and False and frozenset({2})  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:50:7
   |
50 | a and frozenset({1}) and False and frozenset({2})  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
49 | # snapshot: expr-and-false
   - a and frozenset({1}) and False and frozenset({2})  # SIM223
50 + a and False  # SIM223
51 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
a and frozenset(frozenset({1})) and False and frozenset(frozenset({2}))  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:52:7
   |
52 | a and frozenset(frozenset({1})) and False and frozenset(frozenset({2}))  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
51 | # snapshot: expr-and-false
   - a and frozenset(frozenset({1})) and False and frozenset(frozenset({2}))  # SIM223
52 + a and False  # SIM223
53 | # Inside test `a` is simplified.
   |
note: This is an unsafe fix and may change runtime behavior
```

When the expression is used as a boolean test, Ruff can simplify the whole tested
expression to `False`. Both independently editable expressions in one condition are
reported.

```py
# Inside test `a` is simplified.

# snapshot: expr-and-false
bool(a and [] and False and [])  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:56:6
   |
56 | bool(a and [] and False and [])  # SIM223
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
55 | # snapshot: expr-and-false
   - bool(a and [] and False and [])  # SIM223
56 + bool(False)  # SIM223
57 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
assert a and [] and False and []  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:58:8
   |
58 | assert a and [] and False and []  # SIM223
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
57 | # snapshot: expr-and-false
   - assert a and [] and False and []  # SIM223
58 + assert False  # SIM223
59 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
# snapshot: expr-and-false
if (a and [] and False and []) or (a and [] and False and []):  # SIM223
    pass
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:61:5
   |
61 | if (a and [] and False and []) or (a and [] and False and []):  # SIM223
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
60 | # snapshot: expr-and-false
   - if (a and [] and False and []) or (a and [] and False and []):  # SIM223
61 + if (False) or (a and [] and False and []):  # SIM223
62 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:61:36
   |
61 | if (a and [] and False and []) or (a and [] and False and []):  # SIM223
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
60 | # snapshot: expr-and-false
   - if (a and [] and False and []) or (a and [] and False and []):  # SIM223
61 + if (a and [] and False and []) or (False):  # SIM223
62 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
0 if a and [] and False and [] else 1  # SIM223
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:64:6
   |
64 | 0 if a and [] and False and [] else 1  # SIM223
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
63 | # snapshot: expr-and-false
   - 0 if a and [] and False and [] else 1  # SIM223
64 + 0 if False else 1  # SIM223
65 | # snapshot: expr-and-false
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
while a and [] and False and []:  # SIM223
    pass
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:66:7
   |
66 | while a and [] and False and []:  # SIM223
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
65 | # snapshot: expr-and-false
   - while a and [] and False and []:  # SIM223
66 + while False:  # SIM223
67 |     pass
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
    # snapshot: expr-and-false
    if a and [] and False and []  # SIM223
    # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
    if b and [] and False and []  # SIM223
]
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:73:8
   |
73 |     if a and [] and False and []  # SIM223
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
72 |     # snapshot: expr-and-false
   -     if a and [] and False and []  # SIM223
73 +     if False  # SIM223
74 |     # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
{
    0
    for a in range(10)
    for b in range(10)
    # snapshot: expr-and-false
    if a and [] and False and []  # SIM223
    # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
    if b and [] and False and []  # SIM223
}
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:82:8
   |
82 |     if a and [] and False and []  # SIM223
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
81 |     # snapshot: expr-and-false
   -     if a and [] and False and []  # SIM223
82 +     if False  # SIM223
83 |     # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
{
    0: 0
    for a in range(10)
    for b in range(10)
    # snapshot: expr-and-false
    if a and [] and False and []  # SIM223
    # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
    if b and [] and False and []  # SIM223
}
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:91:8
   |
91 |     if a and [] and False and []  # SIM223
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
90 |     # snapshot: expr-and-false
   -     if a and [] and False and []  # SIM223
91 +     if False  # SIM223
92 |     # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
(
    0
    for a in range(10)
    for b in range(10)
    # snapshot: expr-and-false
    if a and [] and False and []  # SIM223
    # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
    if b and [] and False and []  # SIM223
)
```

```snapshot
error[SIM223]: Use `False` instead of `... and False and ...`
   --> src/mdtest_snippet.py:100:8
    |
100 |     if a and [] and False and []  # SIM223
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
    |
99  |     # snapshot: expr-and-false
    -     if a and [] and False and []  # SIM223
100 +     if False  # SIM223
101 |     # error: 8 [expr-and-false] "Use `False` instead of `... and False and ...`"
    |
note: This is an unsafe fix and may change runtime behavior
```

Outside a boolean test, Ruff keeps value-producing operands. A comparison operand or an
argument to a function is still a value-producing expression, even if its enclosing
statement is a condition.

```py
# Outside test `a` is not simplified.

# snapshot: expr-and-false
a and [] and False and []  # SIM223
```

```snapshot
error[SIM223]: Use `[]` instead of `[] and ...`
   --> src/mdtest_snippet.py:107:7
    |
107 | a and [] and False and []  # SIM223
    |       ^^^^^^^^^^^^^^^^^^^
help: Replace with `[]`
    |
106 | # snapshot: expr-and-false
    - a and [] and False and []  # SIM223
107 + a and []  # SIM223
108 | # snapshot: expr-and-false
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
if (a and [] and False and []) == (a and []):  # SIM223
    pass
```

```snapshot
error[SIM223]: Use `[]` instead of `[] and ...`
   --> src/mdtest_snippet.py:109:11
    |
109 | if (a and [] and False and []) == (a and []):  # SIM223
    |           ^^^^^^^^^^^^^^^^^^^
help: Replace with `[]`
    |
108 | # snapshot: expr-and-false
    - if (a and [] and False and []) == (a and []):  # SIM223
109 + if (a and []) == (a and []):  # SIM223
110 |     pass
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: expr-and-false
if f(a and [] and False and []):  # SIM223
    pass
```

```snapshot
error[SIM223]: Use `[]` instead of `[] and ...`
   --> src/mdtest_snippet.py:112:12
    |
112 | if f(a and [] and False and []):  # SIM223
    |            ^^^^^^^^^^^^^^^^^^^
help: Replace with `[]`
    |
111 | # snapshot: expr-and-false
    - if f(a and [] and False and []):  # SIM223
112 + if f(a and []):  # SIM223
113 |     pass
    |
note: This is an unsafe fix and may change runtime behavior
```

Ruff recognizes an f-string whose parts are all known to be empty, but does not treat
unknown interpolations as empty.

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/9479
print(f"{a}{b}" and "bar")
print(f"{a}{''}" and "bar")
```

```py
# snapshot: expr-and-false
print(f"{''}{''}" and "bar")
```

```snapshot
error[SIM223]: Use `f"{''}{''}"` instead of `f"{''}{''}" and ...`
   --> src/mdtest_snippet.py:118:7
    |
118 | print(f"{''}{''}" and "bar")
    |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{''}{''}"`
    |
117 | # snapshot: expr-and-false
    - print(f"{''}{''}" and "bar")
118 + print(f"{''}{''}")
119 | print(f"{1}{''}" and "bar")
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
print(f"{1}{''}" and "bar")
```

Quoted annotations are not evaluated as ordinary boolean expressions.

```py
# https://github.com/astral-sh/ruff/issues/7127
def f(a: "'' and 'b'"): ...
```

An empty string gives `tuple` a known empty input. Ruff does not make the same inference
for the other arguments shown here.

```py
# https://github.com/astral-sh/ruff/issues/21473
# snapshot: expr-and-false
tuple("") and False  # SIM223
```

```snapshot
error[SIM223]: Use `tuple("")` instead of `tuple("") and ...`
   --> src/mdtest_snippet.py:124:1
    |
124 | tuple("") and False  # SIM223
    | ^^^^^^^^^^^^^^^^^^^
help: Replace with `tuple("")`
    |
123 | # snapshot: expr-and-false
    - tuple("") and False  # SIM223
124 + tuple("")  # SIM223
125 | tuple(t"") and False  # OK
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
tuple(t"") and False  # OK
tuple(0) and False  # OK
tuple(1) and False  # OK
tuple(False) and False  # OK
tuple(None) and False  # OK
tuple(...) and False  # OK
tuple(lambda x: x) and False  # OK
tuple(x for x in range(0)) and False  # OK
```

## Selecting only SIM223

Short-circuiting expressions for the selected rule are reported; expressions for `SIM222` are accepted when only `SIM223` is enabled.

```py
if a and f() and b and g() and False:  # OK
    pass

# snapshot: expr-and-false
if a and f() and False and g() and b:  # SIM223
    pass

# snapshot: expr-and-false
if False and f() and a and g() and b:  # SIM223
    pass

# snapshot: expr-and-false
if a and False and f() and b and g():  # SIM223
    pass


if a or f() or b or g() or True:  # OK
    pass

if a or f() or True or g() or b:  # OK
    pass

if True or f() or a or g() or b:  # OK
    pass

if a or True or f() or b or g():  # OK
    pass
```

```snapshot
error[SIM223]: Use `False` instead of `False and ...`
 --> src/mdtest_snippet.py:5:18
  |
5 | if a and f() and False and g() and b:  # SIM223
  |                  ^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
  |
4 | # snapshot: expr-and-false
  - if a and f() and False and g() and b:  # SIM223
5 + if a and f() and False:  # SIM223
6 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM223]: Use `False` instead of `False and ...`
 --> src/mdtest_snippet.py:9:4
  |
9 | if False and f() and a and g() and b:  # SIM223
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
8  | # snapshot: expr-and-false
   - if False and f() and a and g() and b:  # SIM223
9  + if False:  # SIM223
10 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM223]: Use `False` instead of `... and False and ...`
  --> src/mdtest_snippet.py:13:4
   |
13 | if a and False and f() and b and g():  # SIM223
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `False`
   |
12 | # snapshot: expr-and-false
   - if a and False and f() and b and g():  # SIM223
13 + if False:  # SIM223
14 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```
