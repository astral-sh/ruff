# `non-augmented-assignment` (`PLR6104`)

```toml
[lint]
preview = true
select = ["PLR6104"]
```

## Unary operators on literals

When the assignment target is the right-hand operand, the rule only rewrites the assignment if the
other operand is a number or a boolean literal, because the operator has to commute for the rewrite
to preserve behavior.

The parser does not fold constants, so `-1` is a unary `-` applied to `1` rather than a literal. Any
stack of `+`, `-`, `~` or `not` over a number or boolean literal still evaluates to a number or a
boolean, so the operand is peeled before the literal check.

```py
to_multiply = -1 + to_multiply  # snapshot: non-augmented-assignment
to_multiply = +1 * to_multiply  # error: [non-augmented-assignment]
to_multiply = --1 + to_multiply  # error: [non-augmented-assignment]
to_multiply = -1.5 + to_multiply  # error: [non-augmented-assignment]
to_multiply = -1j + to_multiply  # error: [non-augmented-assignment]
flags = ~0x1 & flags  # error: [non-augmented-assignment]
flags = -True | flags  # error: [non-augmented-assignment]
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
 --> src/mdtest_snippet.py:1:1
  |
1 | to_multiply = -1 + to_multiply  # snapshot: non-augmented-assignment
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
  |
  - to_multiply = -1 + to_multiply  # snapshot: non-augmented-assignment
1 + to_multiply += -1  # snapshot: non-augmented-assignment
2 | to_multiply = +1 * to_multiply  # error: [non-augmented-assignment]
  |
note: This is an unsafe fix and may change runtime behavior
```

Parentheses around the moved operand are preserved:

```py
to_multiply = (not True) + to_multiply  # snapshot: non-augmented-assignment
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
 --> src/mdtest_snippet.py:8:1
  |
8 | to_multiply = (not True) + to_multiply  # snapshot: non-augmented-assignment
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
  |
7 | flags = -True | flags  # error: [non-augmented-assignment]
  - to_multiply = (not True) + to_multiply  # snapshot: non-augmented-assignment
8 + to_multiply += (not True)  # snapshot: non-augmented-assignment
  |
note: This is an unsafe fix and may change runtime behavior
```

## Target already on the left

Commutativity is irrelevant when the target is the left-hand operand, so a unary operand needs no
literal check at all. The right-hand side of an augmented assignment accepts any expression, so the
moved operand never needs new parentheses either.

```py
to_multiply = to_multiply**-1  # snapshot: non-augmented-assignment
to_multiply = to_multiply - -1  # error: [non-augmented-assignment]
```

```snapshot
error[PLR6104]: Use `**=` to perform an augmented assignment directly
 --> src/mdtest_snippet.py:1:1
  |
1 | to_multiply = to_multiply**-1  # snapshot: non-augmented-assignment
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
  |
  - to_multiply = to_multiply**-1  # snapshot: non-augmented-assignment
1 + to_multiply **= -1  # snapshot: non-augmented-assignment
2 | to_multiply = to_multiply - -1  # error: [non-augmented-assignment]
  |
note: This is an unsafe fix and may change runtime behavior
```

## Unary operators on non-literals

The unary operand is not a literal, so its type is unknown and the operator may not commute.

```py
to_multiply = -a_number + to_multiply
to_multiply = -to_multiply + 1
```

`not` evaluates to a boolean whatever it is applied to, so rewriting the case below would in fact be
safe. The check deliberately stays narrow and only looks for number and boolean literals underneath
the unary operators.

```py
to_multiply = (not "") + to_multiply
```

## Non-commutative operators

`-` does not commute, regardless of the operand's type.

```py
to_multiply = -1 - to_multiply
```

## Assignments with matching operands

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR6104"]
```

The following cases run with preview disabled and initialize the assignment targets.

```py
some_string = "some string"
index, a_number, to_multiply, to_divide, to_cube, timeDiffSeconds, flags = (
    0,
    1,
    2,
    3,
    4,
    5,
    0x3,
)
a_list = [1, 2]
some_set = {"elem"}
mat1, mat2 = None, None
```

String, numeric, list, and set assignments use the corresponding augmented operator.

```py
# snapshot: non-augmented-assignment
some_string = some_string + "a very long end of string"
# snapshot: non-augmented-assignment
index = index - 1
# snapshot: non-augmented-assignment
a_list = a_list + ["to concat"]
# snapshot: non-augmented-assignment
some_set = some_set | {"to concat"}
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:15:1
   |
15 | some_string = some_string + "a very long end of string"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
14 | # snapshot: non-augmented-assignment
   - some_string = some_string + "a very long end of string"
15 + some_string += "a very long end of string"
16 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `-=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:17:1
   |
17 | index = index - 1
   | ^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
16 | # snapshot: non-augmented-assignment
   - index = index - 1
17 + index -= 1
18 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:19:1
   |
19 | a_list = a_list + ["to concat"]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
18 | # snapshot: non-augmented-assignment
   - a_list = a_list + ["to concat"]
19 + a_list += ["to concat"]
20 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `|=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:21:1
   |
21 | some_set = some_set | {"to concat"}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
20 | # snapshot: non-augmented-assignment
   - some_set = some_set | {"to concat"}
21 + some_set |= {"to concat"}
22 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiplication and exponentiation distinguish left-hand and right-hand occurrences of the target.

```py
# snapshot: non-augmented-assignment
to_multiply = to_multiply * 5
# snapshot: non-augmented-assignment
to_multiply = 5 * to_multiply
# snapshot: non-augmented-assignment
to_multiply = to_multiply * to_multiply
# snapshot: non-augmented-assignment
to_divide = to_divide / 5
# snapshot: non-augmented-assignment
to_divide = to_divide // 5
# snapshot: non-augmented-assignment
to_cube = to_cube**3
to_cube = 3**to_cube
# snapshot: non-augmented-assignment
to_cube = to_cube**to_cube
```

```snapshot
error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:23:1
   |
23 | to_multiply = to_multiply * 5
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
22 | # snapshot: non-augmented-assignment
   - to_multiply = to_multiply * 5
23 + to_multiply *= 5
24 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:25:1
   |
25 | to_multiply = 5 * to_multiply
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
24 | # snapshot: non-augmented-assignment
   - to_multiply = 5 * to_multiply
25 + to_multiply *= 5
26 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:27:1
   |
27 | to_multiply = to_multiply * to_multiply
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
26 | # snapshot: non-augmented-assignment
   - to_multiply = to_multiply * to_multiply
27 + to_multiply *= to_multiply
28 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `/=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:29:1
   |
29 | to_divide = to_divide / 5
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
28 | # snapshot: non-augmented-assignment
   - to_divide = to_divide / 5
29 + to_divide /= 5
30 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `//=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:31:1
   |
31 | to_divide = to_divide // 5
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
30 | # snapshot: non-augmented-assignment
   - to_divide = to_divide // 5
31 + to_divide //= 5
32 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `**=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:33:1
   |
33 | to_cube = to_cube**3
   | ^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
32 | # snapshot: non-augmented-assignment
   - to_cube = to_cube**3
33 + to_cube **= 3
34 | to_cube = 3**to_cube
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `**=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:36:1
   |
36 | to_cube = to_cube**to_cube
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
35 | # snapshot: non-augmented-assignment
   - to_cube = to_cube**to_cube
36 + to_cube **= to_cube
37 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior
```

Remainder, bitwise, shift, matrix, and subscript operations retain their operand.

```py
# snapshot: non-augmented-assignment
timeDiffSeconds = timeDiffSeconds % 60
# snapshot: non-augmented-assignment
flags = flags & 0x1
# snapshot: non-augmented-assignment
flags = flags | 0x1
# snapshot: non-augmented-assignment
flags = flags ^ 0x1
# snapshot: non-augmented-assignment
flags = flags << 1
# snapshot: non-augmented-assignment
flags = flags >> 1
# snapshot: non-augmented-assignment
mat1 = mat1 @ mat2
# snapshot: non-augmented-assignment
a_list[1] = a_list[1] + 1
```

```snapshot
error[PLR6104]: Use `%=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:38:1
   |
38 | timeDiffSeconds = timeDiffSeconds % 60
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
37 | # snapshot: non-augmented-assignment
   - timeDiffSeconds = timeDiffSeconds % 60
38 + timeDiffSeconds %= 60
39 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `&=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:40:1
   |
40 | flags = flags & 0x1
   | ^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
39 | # snapshot: non-augmented-assignment
   - flags = flags & 0x1
40 + flags &= 0x1
41 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `|=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:42:1
   |
42 | flags = flags | 0x1
   | ^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
41 | # snapshot: non-augmented-assignment
   - flags = flags | 0x1
42 + flags |= 0x1
43 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `^=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:44:1
   |
44 | flags = flags ^ 0x1
   | ^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
43 | # snapshot: non-augmented-assignment
   - flags = flags ^ 0x1
44 + flags ^= 0x1
45 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `<<=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:46:1
   |
46 | flags = flags << 1
   | ^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
45 | # snapshot: non-augmented-assignment
   - flags = flags << 1
46 + flags <<= 1
47 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `>>=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:48:1
   |
48 | flags = flags >> 1
   | ^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
47 | # snapshot: non-augmented-assignment
   - flags = flags >> 1
48 + flags >>= 1
49 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `@=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:50:1
   |
50 | mat1 = mat1 @ mat2
   | ^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
49 | # snapshot: non-augmented-assignment
   - mat1 = mat1 @ mat2
50 + mat1 @= mat2
51 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:52:1
   |
52 | a_list[1] = a_list[1] + 1
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
51 | # snapshot: non-augmented-assignment
   - a_list[1] = a_list[1] + 1
52 + a_list[1] += 1
53 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior
```

Slice targets and a parenthesized operand preserve the assignment target and expression.

```py
# snapshot: non-augmented-assignment
a_list[0:2] = a_list[0:2] * 3
# snapshot: non-augmented-assignment
a_list[:2] = a_list[:2] * 3
# snapshot: non-augmented-assignment
a_list[1:] = a_list[1:] * 3
# snapshot: non-augmented-assignment
a_list[:] = a_list[:] * 3

# snapshot: non-augmented-assignment
index = index * (index + 10)
```

```snapshot
error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:54:1
   |
54 | a_list[0:2] = a_list[0:2] * 3
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
53 | # snapshot: non-augmented-assignment
   - a_list[0:2] = a_list[0:2] * 3
54 + a_list[0:2] *= 3
55 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:56:1
   |
56 | a_list[:2] = a_list[:2] * 3
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
55 | # snapshot: non-augmented-assignment
   - a_list[:2] = a_list[:2] * 3
56 + a_list[:2] *= 3
57 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:58:1
   |
58 | a_list[1:] = a_list[1:] * 3
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
57 | # snapshot: non-augmented-assignment
   - a_list[1:] = a_list[1:] * 3
58 + a_list[1:] *= 3
59 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:60:1
   |
60 | a_list[:] = a_list[:] * 3
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
59 | # snapshot: non-augmented-assignment
   - a_list[:] = a_list[:] * 3
60 + a_list[:] *= 3
61 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `*=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:63:1
   |
63 | index = index * (index + 10)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
62 | # snapshot: non-augmented-assignment
   - index = index * (index + 10)
63 + index *= (index + 10)
64 | class T:
   |
note: This is an unsafe fix and may change runtime behavior
```

Instance attributes are valid augmented-assignment targets.

```py
class T:
    def t(self):
        # snapshot: non-augmented-assignment
        self.a = self.a + 1
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:67:9
   |
67 |         self.a = self.a + 1
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
66 |         # snapshot: non-augmented-assignment
   -         self.a = self.a + 1
67 +         self.a += 1
68 | obj = T()
   |
note: This is an unsafe fix and may change runtime behavior
```

The rule also recognizes an attribute accessed through another name.

```py
obj = T()
# snapshot: non-augmented-assignment
obj.a = obj.a + 1
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:70:1
   |
70 | obj.a = obj.a + 1
   | ^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
69 | # snapshot: non-augmented-assignment
   - obj.a = obj.a + 1
70 + obj.a += 1
71 | # snapshot: non-augmented-assignment
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix handles a compact unary expression without changing its operand.

<!-- fmt:off -->

```py
# snapshot: non-augmented-assignment
a = a+-1
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:72:1
   |
72 | a = a+-1
   | ^^^^^^^^
help: Replace with augmented assignment
   |
71 | # snapshot: non-augmented-assignment
   - a = a+-1
72 + a += -1
73 | # Regression tests for https://github.com/astral-sh/ruff/issues/11672
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Literal spellings and escapes in an operand survive the rewrite.

```py
# Regression tests for https://github.com/astral-sh/ruff/issues/11672
test = 0x5
# snapshot: non-augmented-assignment
test = test + 0xBA

test2 = b""
# snapshot: non-augmented-assignment
test2 = test2 + b"\000"
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:76:1
   |
76 | test = test + 0xBA
   | ^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
75 | # snapshot: non-augmented-assignment
   - test = test + 0xBA
76 + test += 0xBA
77 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:80:1
   |
80 | test2 = test2 + b"\000"
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with augmented assignment
   |
79 | # snapshot: non-augmented-assignment
   - test2 = test2 + b"\000"
80 + test2 += b"\000"
81 | test3 = ""
   |
note: This is an unsafe fix and may change runtime behavior
```

Adjacent strings and an assignment expression retain their source layout.

<!-- fmt:off -->

```py
test3 = ""
# snapshot: non-augmented-assignment
test3 = test3 + (   a := R""
                         f"oo"   )
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:83:1
   |
83 | / test3 = test3 + (   a := R""
84 | |                          f"oo"   )
   | |__________________________________^
help: Replace with augmented assignment
   |
82 | # snapshot: non-augmented-assignment
   - test3 = test3 + (   a := R""
83 + test3 += (   a := R""
84 |                          f"oo"   )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A generator expression remains parenthesized.

<!-- fmt:off -->

```py
test4 = []
# snapshot: non-augmented-assignment
test4 = test4 + ( e
                  for e in
                  range(10)
                  )
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:87:1
   |
87 | / test4 = test4 + ( e
88 | |                   for e in
89 | |                   range(10)
90 | |                   )
   | |___________________^
help: Replace with augmented assignment
   |
86 | # snapshot: non-augmented-assignment
   - test4 = test4 + ( e
87 + test4 += ( e
88 |                   for e in
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A multiline operand retains its source layout.

<!-- fmt:off -->

```py
# snapshot: non-augmented-assignment
test5 = test5 + (
    4
    *
    10
)
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
  --> src/mdtest_snippet.py:92:1
   |
92 | / test5 = test5 + (
93 | |     4
94 | |     *
95 | |     10
96 | | )
   | |_^
help: Replace with augmented assignment
   |
91 | # snapshot: non-augmented-assignment
   - test5 = test5 + (
92 + test5 += (
93 |     4
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Explicit line continuations are removed or preserved as required by the resulting assignment.

<!-- fmt:off -->

```py
# snapshot: non-augmented-assignment
test6 = test6 + \
        (
            4
            *
            10
        )

# snapshot: non-augmented-assignment
test7 = \
        100 \
    + test7

# snapshot: non-augmented-assignment
test8 = \
    886 \
    + \
 \
    test8
```

```snapshot
error[PLR6104]: Use `+=` to perform an augmented assignment directly
   --> src/mdtest_snippet.py:98:1
    |
 98 | / test6 = test6 + \
 99 | |         (
100 | |             4
101 | |             *
102 | |             10
103 | |         )
    | |_________^
help: Replace with augmented assignment
   |
97 | # snapshot: non-augmented-assignment
   - test6 = test6 + \
   -         (
98 + test6 += (
99 |             4
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `+=` to perform an augmented assignment directly
   --> src/mdtest_snippet.py:106:1
    |
106 | / test7 = \
107 | |         100 \
108 | |     + test7
    | |___________^
help: Replace with augmented assignment
    |
105 | # snapshot: non-augmented-assignment
    - test7 = \
    -         100 \
    -     + test7
106 + test7 += 100
107 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLR6104]: Use `+=` to perform an augmented assignment directly
   --> src/mdtest_snippet.py:111:1
    |
111 | / test8 = \
112 | |     886 \
113 | |     + \
114 | |  \
115 | |     test8
    | |_________^
help: Replace with augmented assignment
    |
110 | # snapshot: non-augmented-assignment
    - test8 = \
    -     886 \
    -     + \
    -  \
    -     test8
111 + test8 += 886
112 | a_list[0] = a_list[:] * 3
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Different targets, chained assignments, and non-equivalent operand order are accepted.

```py
a_list[0] = a_list[:] * 3
index = a_number = a_number + 1
a_number = index = a_number + 1
index = index * index + 10
some_string = "a very long start to the string" + some_string
```
