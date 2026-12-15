# `reimplemented-operator` (`FURB118`)

```toml
target-version = "py315"
lint.select = ["FURB118"]
lint.preview = true
```

## Operator functions

Lambdas and simple functions that implement an operator can use the matching function from `operator`. Method definitions and functions with incompatible bodies or signatures are accepted.

```py
# snapshot: reimplemented-operator
op_bitnot = lambda x: ~x
```

```snapshot
error[FURB118]: Use `operator.invert` instead of defining a lambda
 --> src/mdtest_snippet.py:2:13
  |
2 | op_bitnot = lambda x: ~x
  |             ^^^^^^^^^^^^
help: Replace with `operator.invert`
  |
1 | # snapshot: reimplemented-operator
  - op_bitnot = lambda x: ~x
2 + import operator
3 + op_bitnot = operator.invert
4 | # snapshot: reimplemented-operator
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_not = lambda x: not x
```

```snapshot
error[FURB118]: Use `operator.not_` instead of defining a lambda
 --> src/mdtest_snippet.py:4:10
  |
4 | op_not = lambda x: not x
  |          ^^^^^^^^^^^^^^^
help: Replace with `operator.not_`
  |
1 | # snapshot: reimplemented-operator
2 + import operator
3 | op_bitnot = lambda x: ~x
4 | # snapshot: reimplemented-operator
  - op_not = lambda x: not x
5 + op_not = operator.not_
6 | # snapshot: reimplemented-operator
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_pos = lambda x: +x
```

```snapshot
error[FURB118]: Use `operator.pos` instead of defining a lambda
 --> src/mdtest_snippet.py:6:10
  |
6 | op_pos = lambda x: +x
  |          ^^^^^^^^^^^^
help: Replace with `operator.pos`
  |
1 | # snapshot: reimplemented-operator
2 + import operator
3 | op_bitnot = lambda x: ~x
4 | # snapshot: reimplemented-operator
5 | op_not = lambda x: not x
6 | # snapshot: reimplemented-operator
  - op_pos = lambda x: +x
7 + op_pos = operator.pos
8 | # snapshot: reimplemented-operator
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_neg = lambda x: -x
```

```snapshot
error[FURB118]: Use `operator.neg` instead of defining a lambda
 --> src/mdtest_snippet.py:8:10
  |
8 | op_neg = lambda x: -x
  |          ^^^^^^^^^^^^
help: Replace with `operator.neg`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
8  | # snapshot: reimplemented-operator
   - op_neg = lambda x: -x
9  + op_neg = operator.neg
10 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_add = lambda x, y: x + y
```

```snapshot
error[FURB118]: Use `operator.add` instead of defining a lambda
  --> src/mdtest_snippet.py:10:10
   |
10 | op_add = lambda x, y: x + y
   |          ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.add`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
10 | # snapshot: reimplemented-operator
   - op_add = lambda x, y: x + y
11 + op_add = operator.add
12 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_sub = lambda x, y: x - y
```

```snapshot
error[FURB118]: Use `operator.sub` instead of defining a lambda
  --> src/mdtest_snippet.py:12:10
   |
12 | op_sub = lambda x, y: x - y
   |          ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.sub`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
12 | # snapshot: reimplemented-operator
   - op_sub = lambda x, y: x - y
13 + op_sub = operator.sub
14 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_mult = lambda x, y: x * y
```

```snapshot
error[FURB118]: Use `operator.mul` instead of defining a lambda
  --> src/mdtest_snippet.py:14:11
   |
14 | op_mult = lambda x, y: x * y
   |           ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.mul`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
14 | # snapshot: reimplemented-operator
   - op_mult = lambda x, y: x * y
15 + op_mult = operator.mul
16 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_matmutl = lambda x, y: x @ y
```

```snapshot
error[FURB118]: Use `operator.matmul` instead of defining a lambda
  --> src/mdtest_snippet.py:16:14
   |
16 | op_matmutl = lambda x, y: x @ y
   |              ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.matmul`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
16 | # snapshot: reimplemented-operator
   - op_matmutl = lambda x, y: x @ y
17 + op_matmutl = operator.matmul
18 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_truediv = lambda x, y: x / y
```

```snapshot
error[FURB118]: Use `operator.truediv` instead of defining a lambda
  --> src/mdtest_snippet.py:18:14
   |
18 | op_truediv = lambda x, y: x / y
   |              ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.truediv`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
18 | # snapshot: reimplemented-operator
   - op_truediv = lambda x, y: x / y
19 + op_truediv = operator.truediv
20 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_mod = lambda x, y: x % y
```

```snapshot
error[FURB118]: Use `operator.mod` instead of defining a lambda
  --> src/mdtest_snippet.py:20:10
   |
20 | op_mod = lambda x, y: x % y
   |          ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.mod`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
20 | # snapshot: reimplemented-operator
   - op_mod = lambda x, y: x % y
21 + op_mod = operator.mod
22 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_pow = lambda x, y: x**y
```

```snapshot
error[FURB118]: Use `operator.pow` instead of defining a lambda
  --> src/mdtest_snippet.py:22:10
   |
22 | op_pow = lambda x, y: x**y
   |          ^^^^^^^^^^^^^^^^^
help: Replace with `operator.pow`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
22 | # snapshot: reimplemented-operator
   - op_pow = lambda x, y: x**y
23 + op_pow = operator.pow
24 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_lshift = lambda x, y: x << y
```

```snapshot
error[FURB118]: Use `operator.lshift` instead of defining a lambda
  --> src/mdtest_snippet.py:24:13
   |
24 | op_lshift = lambda x, y: x << y
   |             ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.lshift`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
24 | # snapshot: reimplemented-operator
   - op_lshift = lambda x, y: x << y
25 + op_lshift = operator.lshift
26 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_rshift = lambda x, y: x >> y
```

```snapshot
error[FURB118]: Use `operator.rshift` instead of defining a lambda
  --> src/mdtest_snippet.py:26:13
   |
26 | op_rshift = lambda x, y: x >> y
   |             ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.rshift`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
26 | # snapshot: reimplemented-operator
   - op_rshift = lambda x, y: x >> y
27 + op_rshift = operator.rshift
28 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_bitor = lambda x, y: x | y
```

```snapshot
error[FURB118]: Use `operator.or_` instead of defining a lambda
  --> src/mdtest_snippet.py:28:12
   |
28 | op_bitor = lambda x, y: x | y
   |            ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.or_`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
28 | # snapshot: reimplemented-operator
   - op_bitor = lambda x, y: x | y
29 + op_bitor = operator.or_
30 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_xor = lambda x, y: x ^ y
```

```snapshot
error[FURB118]: Use `operator.xor` instead of defining a lambda
  --> src/mdtest_snippet.py:30:10
   |
30 | op_xor = lambda x, y: x ^ y
   |          ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.xor`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
30 | # snapshot: reimplemented-operator
   - op_xor = lambda x, y: x ^ y
31 + op_xor = operator.xor
32 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_bitand = lambda x, y: x & y
```

```snapshot
error[FURB118]: Use `operator.and_` instead of defining a lambda
  --> src/mdtest_snippet.py:32:13
   |
32 | op_bitand = lambda x, y: x & y
   |             ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.and_`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
32 | # snapshot: reimplemented-operator
   - op_bitand = lambda x, y: x & y
33 + op_bitand = operator.and_
34 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_floordiv = lambda x, y: x // y
```

```snapshot
error[FURB118]: Use `operator.floordiv` instead of defining a lambda
  --> src/mdtest_snippet.py:34:15
   |
34 | op_floordiv = lambda x, y: x // y
   |               ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.floordiv`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
34 | # snapshot: reimplemented-operator
   - op_floordiv = lambda x, y: x // y
35 + op_floordiv = operator.floordiv
36 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_eq = lambda x, y: x == y
```

```snapshot
error[FURB118]: Use `operator.eq` instead of defining a lambda
  --> src/mdtest_snippet.py:36:9
   |
36 | op_eq = lambda x, y: x == y
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.eq`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
36 | # snapshot: reimplemented-operator
   - op_eq = lambda x, y: x == y
37 + op_eq = operator.eq
38 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_ne = lambda x, y: x != y
```

```snapshot
error[FURB118]: Use `operator.ne` instead of defining a lambda
  --> src/mdtest_snippet.py:38:9
   |
38 | op_ne = lambda x, y: x != y
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.ne`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
38 | # snapshot: reimplemented-operator
   - op_ne = lambda x, y: x != y
39 + op_ne = operator.ne
40 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_lt = lambda x, y: x < y
```

```snapshot
error[FURB118]: Use `operator.lt` instead of defining a lambda
  --> src/mdtest_snippet.py:40:9
   |
40 | op_lt = lambda x, y: x < y
   |         ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.lt`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
40 | # snapshot: reimplemented-operator
   - op_lt = lambda x, y: x < y
41 + op_lt = operator.lt
42 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_lte = lambda x, y: x <= y
```

```snapshot
error[FURB118]: Use `operator.le` instead of defining a lambda
  --> src/mdtest_snippet.py:42:10
   |
42 | op_lte = lambda x, y: x <= y
   |          ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.le`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
42 | # snapshot: reimplemented-operator
   - op_lte = lambda x, y: x <= y
43 + op_lte = operator.le
44 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_gt = lambda x, y: x > y
```

```snapshot
error[FURB118]: Use `operator.gt` instead of defining a lambda
  --> src/mdtest_snippet.py:44:9
   |
44 | op_gt = lambda x, y: x > y
   |         ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.gt`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
44 | # snapshot: reimplemented-operator
   - op_gt = lambda x, y: x > y
45 + op_gt = operator.gt
46 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_gte = lambda x, y: x >= y
```

```snapshot
error[FURB118]: Use `operator.ge` instead of defining a lambda
  --> src/mdtest_snippet.py:46:10
   |
46 | op_gte = lambda x, y: x >= y
   |          ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.ge`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
46 | # snapshot: reimplemented-operator
   - op_gte = lambda x, y: x >= y
47 + op_gte = operator.ge
48 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_is = lambda x, y: x is y
```

```snapshot
error[FURB118]: Use `operator.is_` instead of defining a lambda
  --> src/mdtest_snippet.py:48:9
   |
48 | op_is = lambda x, y: x is y
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.is_`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
48 | # snapshot: reimplemented-operator
   - op_is = lambda x, y: x is y
49 + op_is = operator.is_
50 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_isnot = lambda x, y: x is not y
```

```snapshot
error[FURB118]: Use `operator.is_not` instead of defining a lambda
  --> src/mdtest_snippet.py:50:12
   |
50 | op_isnot = lambda x, y: x is not y
   |            ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.is_not`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
50 | # snapshot: reimplemented-operator
   - op_isnot = lambda x, y: x is not y
51 + op_isnot = operator.is_not
52 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_in = lambda x, y: y in x
```

```snapshot
error[FURB118]: Use `operator.contains` instead of defining a lambda
  --> src/mdtest_snippet.py:52:9
   |
52 | op_in = lambda x, y: y in x
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.contains`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
52 | # snapshot: reimplemented-operator
   - op_in = lambda x, y: y in x
53 + op_in = operator.contains
54 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_itemgetter = lambda x: x[0]
```

```snapshot
error[FURB118]: Use `operator.itemgetter(0)` instead of defining a lambda
  --> src/mdtest_snippet.py:54:17
   |
54 | op_itemgetter = lambda x: x[0]
   |                 ^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter(0)`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
54 | # snapshot: reimplemented-operator
   - op_itemgetter = lambda x: x[0]
55 + op_itemgetter = operator.itemgetter(0)
56 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_itemgetter = lambda x: (x[0], x[1], x[2])
```

```snapshot
error[FURB118]: Use `operator.itemgetter(0, 1, 2)` instead of defining a lambda
  --> src/mdtest_snippet.py:56:17
   |
56 | op_itemgetter = lambda x: (x[0], x[1], x[2])
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter(0, 1, 2)`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
56 | # snapshot: reimplemented-operator
   - op_itemgetter = lambda x: (x[0], x[1], x[2])
57 + op_itemgetter = operator.itemgetter(0, 1, 2)
58 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_itemgetter = lambda x: (x[1:], x[2])
```

```snapshot
error[FURB118]: Use `operator.itemgetter(slice(1, None), 2)` instead of defining a lambda
  --> src/mdtest_snippet.py:58:17
   |
58 | op_itemgetter = lambda x: (x[1:], x[2])
   |                 ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter(slice(1, None), 2)`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
58 | # snapshot: reimplemented-operator
   - op_itemgetter = lambda x: (x[1:], x[2])
59 + op_itemgetter = operator.itemgetter(slice(1, None), 2)
60 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_itemgetter = lambda x: x[:]
```

```snapshot
error[FURB118]: Use `operator.itemgetter(slice(None))` instead of defining a lambda
  --> src/mdtest_snippet.py:60:17
   |
60 | op_itemgetter = lambda x: x[:]
   |                 ^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter(slice(None))`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
60 | # snapshot: reimplemented-operator
   - op_itemgetter = lambda x: x[:]
61 + op_itemgetter = operator.itemgetter(slice(None))
62 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_itemgetter = lambda x: x[0, 1]
```

```snapshot
error[FURB118]: Use `operator.itemgetter((0, 1))` instead of defining a lambda
  --> src/mdtest_snippet.py:62:17
   |
62 | op_itemgetter = lambda x: x[0, 1]
   |                 ^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter((0, 1))`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
62 | # snapshot: reimplemented-operator
   - op_itemgetter = lambda x: x[0, 1]
63 + op_itemgetter = operator.itemgetter((0, 1))
64 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_itemgetter = lambda x: x[(0, 1)]
```

```snapshot
error[FURB118]: Use `operator.itemgetter((0, 1))` instead of defining a lambda
  --> src/mdtest_snippet.py:64:17
   |
64 | op_itemgetter = lambda x: x[(0, 1)]
   |                 ^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter((0, 1))`
   |
1  | # snapshot: reimplemented-operator
2  + import operator
3  | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
64 | # snapshot: reimplemented-operator
   - op_itemgetter = lambda x: x[(0, 1)]
65 + op_itemgetter = operator.itemgetter((0, 1))
66 | # snapshot: reimplemented-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
def op_not2(x):
    return not x
```

```snapshot
error[FURB118]: Use `operator.not_` instead of defining a function
  --> src/mdtest_snippet.py:66:5
   |
66 | def op_not2(x):
   |     ^^^^^^^
help: Replace with `operator.not_`
```

```py
# snapshot: reimplemented-operator
def op_add2(x, y):
    return x + y
```

```snapshot
error[FURB118]: Use `operator.add` instead of defining a function
  --> src/mdtest_snippet.py:69:5
   |
69 | def op_add2(x, y):
   |     ^^^^^^^
help: Replace with `operator.add`
```

Methods, incompatible signatures, and bodies that do more than one operator are accepted.

```py
class Adder:
    def add(x, y):
        return x + y


# OK.
op_add3 = lambda x, y=1: x + y
op_neg2 = lambda x, y: y - x
op_notin = lambda x, y: y not in x
op_and = lambda x, y: y and x
op_or = lambda x, y: y or x
op_in = lambda x, y: x in y
op_itemgetter = lambda x: (1, x[1], x[2])
op_itemgetter = lambda x: (x.y, x[1], x[2])
op_itemgetter = lambda x, y: (x[0], y[0])
op_itemgetter = lambda x, y: (x[0], y[0])
op_itemgetter = lambda x: ()
op_itemgetter = lambda x: (*x[0], x[1])
op_itemgetter = lambda x: (x[0],)
op_itemgetter = lambda x: x[x]


def op_neg3(x, y):
    return y - x


def op_add4(x, y=1):
    return x + y


def op_add5(x, y):
    print("op_add5")
    return x + y


# OK
class Class:
    @staticmethod
    def add(x, y):
        return x + y
```

Slices and multidimensional subscriptions use `operator.itemgetter`.

```py
# snapshot: reimplemented-operator # See https://github.com/astral-sh/ruff/issues/13508
op_itemgetter = lambda x: x[:, 1]
```

```snapshot
error[FURB118]: Use `operator.itemgetter((slice(None), 1))` instead of defining a lambda
   --> src/mdtest_snippet.py:112:17
    |
112 | op_itemgetter = lambda x: x[:, 1]
    |                 ^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter((slice(None), 1))`
    |
1   | # snapshot: reimplemented-operator
2   + import operator
3   | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
112 | # snapshot: reimplemented-operator # See https://github.com/astral-sh/ruff/issues/13508
    - op_itemgetter = lambda x: x[:, 1]
113 + op_itemgetter = operator.itemgetter((slice(None), 1))
114 | # snapshot: reimplemented-operator
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: reimplemented-operator
op_itemgetter = lambda x: x[1, :]
```

```snapshot
error[FURB118]: Use `operator.itemgetter((1, slice(None)))` instead of defining a lambda
   --> src/mdtest_snippet.py:114:17
    |
114 | op_itemgetter = lambda x: x[1, :]
    |                 ^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter((1, slice(None)))`
    |
1   | # snapshot: reimplemented-operator
2   + import operator
3   | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
114 | # snapshot: reimplemented-operator
    - op_itemgetter = lambda x: x[1, :]
115 + op_itemgetter = operator.itemgetter((1, slice(None)))
116 | # snapshot: reimplemented-operator # With a slice, trivia is dropped
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: reimplemented-operator # With a slice, trivia is dropped
op_itemgetter = lambda x: x[1,          :]
```

```snapshot
error[FURB118]: Use `operator.itemgetter((1, slice(None)))` instead of defining a lambda
   --> src/mdtest_snippet.py:116:17
    |
116 | op_itemgetter = lambda x: x[1,          :]
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter((1, slice(None)))`
    |
1   | # snapshot: reimplemented-operator
2   + import operator
3   | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
116 | # snapshot: reimplemented-operator # With a slice, trivia is dropped
    - op_itemgetter = lambda x: x[1,          :]
117 + op_itemgetter = operator.itemgetter((1, slice(None)))
118 | # snapshot: reimplemented-operator # Without a slice, trivia is retained
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: reimplemented-operator # Without a slice, trivia is retained
op_itemgetter = lambda x: x[1,          2]
```

```snapshot
error[FURB118]: Use `operator.itemgetter((1,          2))` instead of defining a lambda
   --> src/mdtest_snippet.py:118:17
    |
118 | op_itemgetter = lambda x: x[1,          2]
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter((1,          2))`
    |
1   | # snapshot: reimplemented-operator
2   + import operator
3   | op_bitnot = lambda x: ~x
--------------------------------------------------------------------------------
118 | # snapshot: reimplemented-operator # Without a slice, trivia is retained
    - op_itemgetter = lambda x: x[1,          2]
119 + op_itemgetter = operator.itemgetter((1,          2))
120 | class Foo:
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Methods are accepted, including lambda attributes and lambdas wrapped in decorators.

```py
class Foo:
    def x(self, other):
        return self == other


class Bar:
    y = lambda self, other: self == other


from typing import Callable


class Baz:
    z: Callable = lambda self, other: self == other


from typing import final, override, no_type_check


class Foo:
    a = final(lambda self, other: self == other)
    b = override(lambda self, other: self == other)
    c = no_type_check(lambda self, other: self == other)
    d = final(override(no_type_check(lambda self, other: self == other)))
```

A lambda passed as a decorator argument is not the decorated method and is reported.

```py
class TheLambdasHereAreNotMethods:
    @pytest.mark.parametrize(
        "slicer, expected",
        [
            # snapshot: reimplemented-operator
            (lambda x: x[-2:], "foo"),
            # snapshot: reimplemented-operator
            (lambda x: x[-5:-3], "bar"),
        ],
    )
    def test_inlet_asset_alias_extra_slice(self, slicer, expected):
        assert slice("whatever") == expected
```

```snapshot
error[FURB118]: Use `operator.itemgetter(slice(-2, None))` instead of defining a lambda
   --> src/mdtest_snippet.py:148:14
    |
148 |             (lambda x: x[-2:], "foo"),
    |              ^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter(slice(-2, None))`
    |
135 | from typing import final, override, no_type_check
136 + import operator
137 |
--------------------------------------------------------------------------------
148 |             # snapshot: reimplemented-operator
    -             (lambda x: x[-2:], "foo"),
149 +             (operator.itemgetter(slice(-2, None)), "foo"),
150 |             # snapshot: reimplemented-operator
    |
note: This is an unsafe fix and may change runtime behavior


error[FURB118]: Use `operator.itemgetter(slice(-5, -3))` instead of defining a lambda
   --> src/mdtest_snippet.py:150:14
    |
150 |             (lambda x: x[-5:-3], "bar"),
    |              ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.itemgetter(slice(-5, -3))`
    |
135 | from typing import final, override, no_type_check
136 + import operator
137 |
--------------------------------------------------------------------------------
150 |             # snapshot: reimplemented-operator
    -             (lambda x: x[-5:-3], "bar"),
151 +             (operator.itemgetter(slice(-5, -3)), "bar"),
152 |         ],
    |
note: This is an unsafe fix and may change runtime behavior
```

Other class attributes and decorated functions are accepted when replacing them could change behavior.

```py
class NotAMethodButHardToDetect:
    # In an ideal world, perhaps we'd emit a diagnostic here,
    # since this `lambda` is clearly not a method definition,
    # and *could* be safely replaced with an `operator` function.
    # Practically speaking, however, it's hard to see how we'd accurately determine
    # that the `lambda` is *not* a method definition
    # without risking false positives elsewhere or introducing complex heuristics
    # that users would find surprising and confusing
    FOO = sorted([x for x in BAR], key=lambda x: x.baz)


# https://github.com/astral-sh/ruff/issues/19305
import pytest


@pytest.fixture
def my_fixture_with_param(request):
    return request.param


@pytest.fixture()
def my_fixture_with_param2(request):
    return request.param


# Decorated function (should be ignored)
def custom_decorator(func):
    return func


@custom_decorator
def add(x, y):
    return x + y


# Regression https://github.com/astral-sh/ruff/issues/23076
def func(rows):
    rows.sort(key=lambda x: (x[x.find("=")], x[1]))
```

Async functions are accepted, since calling them returns a coroutine rather than the operator result.

```py
async def op_add_async(x, y):
    return x + y


async def op_itemgetter_async(x):
    return x[0]
```
