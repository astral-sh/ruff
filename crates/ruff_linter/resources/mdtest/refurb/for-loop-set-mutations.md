# `for-loop-set-mutations` (`FURB142`)

```toml
target-version = "py315"
lint.select = ["FURB142"]
lint.preview = true
```

## Set mutations in loops

Loops that only add or discard values in a known set can use a set update method. The replacement preserves iterable grouping and any required parentheses.

```py
s = set()
```

```py
# snapshot: for-loop-set-mutations
for x in [1, 2, 3]:
    s.add(x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
 --> src/mdtest_snippet.py:3:1
  |
3 | / for x in [1, 2, 3]:
4 | |     s.add(x)
  | |____________^
help: Replace with `.update()`
  |
2 | # snapshot: for-loop-set-mutations
  - for x in [1, 2, 3]:
  -     s.add(x)
3 + s.update([1, 2, 3])
4 | # snapshot: for-loop-set-mutations
  |
```

```py
# snapshot: for-loop-set-mutations
for x in {1, 2, 3}:
    s.add(x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
 --> src/mdtest_snippet.py:6:1
  |
6 | / for x in {1, 2, 3}:
7 | |     s.add(x)
  | |____________^
help: Replace with `.update()`
  |
5 | # snapshot: for-loop-set-mutations
  - for x in {1, 2, 3}:
  -     s.add(x)
6 + s.update({1, 2, 3})
7 | # snapshot: for-loop-set-mutations
  |
```

```py
# snapshot: for-loop-set-mutations
for x in (1, 2, 3):
    s.add(x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:9:1
   |
 9 | / for x in (1, 2, 3):
10 | |     s.add(x)
   | |____________^
help: Replace with `.update()`
   |
8  | # snapshot: for-loop-set-mutations
   - for x in (1, 2, 3):
   -     s.add(x)
9  + s.update((1, 2, 3))
10 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x in (1, 2, 3):
    s.discard(x)
```

```snapshot
error[FURB142]: Use of `set.discard()` in a for loop
  --> src/mdtest_snippet.py:12:1
   |
12 | / for x in (1, 2, 3):
13 | |     s.discard(x)
   | |________________^
help: Replace with `.difference_update()`
   |
11 | # snapshot: for-loop-set-mutations
   - for x in (1, 2, 3):
   -     s.discard(x)
12 + s.difference_update((1, 2, 3))
13 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x in (1, 2, 3):
    s.add(x + 1)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:15:1
   |
15 | / for x in (1, 2, 3):
16 | |     s.add(x + 1)
   | |________________^
help: Replace with `.update()`
   |
14 | # snapshot: for-loop-set-mutations
   - for x in (1, 2, 3):
   -     s.add(x + 1)
15 + s.update(x + 1 for x in (1, 2, 3))
16 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x, y in ((1, 2), (3, 4)):
    s.add((x, y))
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:18:1
   |
18 | / for x, y in ((1, 2), (3, 4)):
19 | |     s.add((x, y))
   | |_________________^
help: Replace with `.update()`
   |
17 | # snapshot: for-loop-set-mutations
   - for x, y in ((1, 2), (3, 4)):
   -     s.add((x, y))
18 + s.update((x, y) for x, y in ((1, 2), (3, 4)))
19 | num = 123
   |
```

```py
num = 123
```

```py
# snapshot: for-loop-set-mutations
for x in (1, 2, 3):
    s.add(num)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:22:1
   |
22 | / for x in (1, 2, 3):
23 | |     s.add(num)
   | |______________^
help: Replace with `.update()`
   |
21 | # snapshot: for-loop-set-mutations
   - for x in (1, 2, 3):
   -     s.add(num)
22 + s.update(num for x in (1, 2, 3))
23 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x in (1, 2, 3):
    s.add((num, x))
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:25:1
   |
25 | / for x in (1, 2, 3):
26 | |     s.add((num, x))
   | |___________________^
help: Replace with `.update()`
   |
24 | # snapshot: for-loop-set-mutations
   - for x in (1, 2, 3):
   -     s.add((num, x))
25 + s.update((num, x) for x in (1, 2, 3))
26 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x in (1, 2, 3):
    s.add(x + num)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:28:1
   |
28 | / for x in (1, 2, 3):
29 | |     s.add(x + num)
   | |__________________^
help: Replace with `.update()`
   |
27 | # snapshot: for-loop-set-mutations
   - for x in (1, 2, 3):
   -     s.add(x + num)
28 + s.update(x + num for x in (1, 2, 3))
29 | # snapshot: for-loop-set-mutations # https://github.com/astral-sh/ruff/issues/15936
   |
```

```py
# snapshot: for-loop-set-mutations # https://github.com/astral-sh/ruff/issues/15936
for x in 1, 2, 3:
    s.add(x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:31:1
   |
31 | / for x in 1, 2, 3:
32 | |     s.add(x)
   | |____________^
help: Replace with `.update()`
   |
30 | # snapshot: for-loop-set-mutations # https://github.com/astral-sh/ruff/issues/15936
   - for x in 1, 2, 3:
   -     s.add(x)
31 + s.update((1, 2, 3))
32 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x in 1, 2, 3:
    s.add(f"{x}")
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:34:1
   |
34 | / for x in 1, 2, 3:
35 | |     s.add(f"{x}")
   | |_________________^
help: Replace with `.update()`
   |
33 | # snapshot: for-loop-set-mutations
   - for x in 1, 2, 3:
   -     s.add(f"{x}")
34 + s.update(f"{x}" for x in (1, 2, 3))
35 | # snapshot: for-loop-set-mutations
   |
```

<!-- fmt:off -->

```py
# snapshot: for-loop-set-mutations
for x in (
    1,  # Comment
    2, 3
):
    s.add(f"{x}")
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:37:1
   |
37 | / for x in (
38 | |     1,  # Comment
39 | |     2, 3
40 | | ):
41 | |     s.add(f"{x}")
   | |_________________^
help: Replace with `.update()`
   |
36 | # snapshot: for-loop-set-mutations
   - for x in (
37 + s.update(f"{x}" for x in (
38 |     1,  # Comment
39 |     2, 3
   - ):
   -     s.add(f"{x}")
40 + ))
41 | # False negative
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# False negative


class C:
    s: set[int]


c = C()
for x in (1, 2, 3):
    c.s.add(x)
# Ok

s.update(x for x in (1, 2, 3))
for x in (1, 2, 3):
    s.add(x)
else:
    pass


async def f(y):
    async for x in y:
        s.add(x)


def g():
    for x in (set(),):
        x.add(x)


# Test cases for lambda and ternary expressions - https://github.com/astral-sh/ruff/issues/18590

s = set()
```

```py
# snapshot: for-loop-set-mutations
for x in lambda: 0:
    s.discard(-x)
```

```snapshot
error[FURB142]: Use of `set.discard()` in a for loop
  --> src/mdtest_snippet.py:75:1
   |
75 | / for x in lambda: 0:
76 | |     s.discard(-x)
   | |_________________^
help: Replace with `.difference_update()`
   |
74 | # snapshot: for-loop-set-mutations
   - for x in lambda: 0:
   -     s.discard(-x)
75 + s.difference_update(-x for x in (lambda: 0))
76 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x in (1,) if True else (2,):
    s.add(-x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:78:1
   |
78 | / for x in (1,) if True else (2,):
79 | |     s.add(-x)
   | |_____________^
help: Replace with `.update()`
   |
77 | # snapshot: for-loop-set-mutations
   - for x in (1,) if True else (2,):
   -     s.add(-x)
78 + s.update(-x for x in ((1,) if True else (2,)))
79 | # snapshot: for-loop-set-mutations # don't add extra parens
   |
```

<!-- fmt:off -->

```py
# snapshot: for-loop-set-mutations # don't add extra parens
for x in (lambda: 0):
    s.discard(-x)
```

```snapshot
error[FURB142]: Use of `set.discard()` in a for loop
  --> src/mdtest_snippet.py:81:1
   |
81 | / for x in (lambda: 0):
82 | |     s.discard(-x)
   | |_________________^
help: Replace with `.difference_update()`
   |
80 | # snapshot: for-loop-set-mutations # don't add extra parens
   - for x in (lambda: 0):
   -     s.discard(-x)
81 + s.difference_update(-x for x in (lambda: 0))
82 | # snapshot: for-loop-set-mutations
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: for-loop-set-mutations
for x in ((1,) if True else (2,)):
    s.add(-x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:84:1
   |
84 | / for x in ((1,) if True else (2,)):
85 | |     s.add(-x)
   | |_____________^
help: Replace with `.update()`
   |
83 | # snapshot: for-loop-set-mutations
   - for x in ((1,) if True else (2,)):
   -     s.add(-x)
84 + s.update(-x for x in ((1,) if True else (2,)))
85 | # snapshot: for-loop-set-mutations # don't add parens directly in function call
   |
```

<!-- fmt:on -->

```py
# snapshot: for-loop-set-mutations # don't add parens directly in function call
for x in lambda: 0:
    s.discard(x)
```

```snapshot
error[FURB142]: Use of `set.discard()` in a for loop
  --> src/mdtest_snippet.py:87:1
   |
87 | / for x in lambda: 0:
88 | |     s.discard(x)
   | |________________^
help: Replace with `.difference_update()`
   |
86 | # snapshot: for-loop-set-mutations # don't add parens directly in function call
   - for x in lambda: 0:
   -     s.discard(x)
87 + s.difference_update(lambda: 0)
88 | # snapshot: for-loop-set-mutations
   |
```

```py
# snapshot: for-loop-set-mutations
for x in (1,) if True else (2,):
    s.add(x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:90:1
   |
90 | / for x in (1,) if True else (2,):
91 | |     s.add(x)
   | |____________^
help: Replace with `.update()`
   |
89 | # snapshot: for-loop-set-mutations
   - for x in (1,) if True else (2,):
   -     s.add(x)
90 + s.update((1,) if True else (2,))
91 | # snapshot: for-loop-set-mutations # https://github.com/astral-sh/ruff/issues/21098
   |
```

```py
# snapshot: for-loop-set-mutations # https://github.com/astral-sh/ruff/issues/21098
for x in ("abc", "def"):
    s.add(c for c in x)
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:93:1
   |
93 | / for x in ("abc", "def"):
94 | |     s.add(c for c in x)
   | |_______________________^
help: Replace with `.update()`
   |
92 | # snapshot: for-loop-set-mutations # https://github.com/astral-sh/ruff/issues/21098
   - for x in ("abc", "def"):
   -     s.add(c for c in x)
93 + s.update((c for c in x) for x in ("abc", "def"))
94 | # snapshot: for-loop-set-mutations # don't add extra parens for already parenthesized generators
   |
```

```py
# snapshot: for-loop-set-mutations # don't add extra parens for already parenthesized generators
for x in ("abc", "def"):
    s.add((c for c in x))
```

```snapshot
error[FURB142]: Use of `set.add()` in a for loop
  --> src/mdtest_snippet.py:96:1
   |
96 | / for x in ("abc", "def"):
97 | |     s.add((c for c in x))
   | |_________________________^
help: Replace with `.update()`
   |
95 | # snapshot: for-loop-set-mutations # don't add extra parens for already parenthesized generators
   - for x in ("abc", "def"):
   -     s.add((c for c in x))
96 + s.update((c for c in x) for x in ("abc", "def"))
   |
```
