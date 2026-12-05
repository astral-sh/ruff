# `repeated-append` (`FURB113`)

```toml
target-version = "py315"
lint.select = ["FURB113"]
lint.preview = true
```

## Repeated appends

Consecutive appends to a known list can be combined with `extend`. Interleaved mutations, comments, and unknown receiver types affect whether a fix is offered.

```py
from typing import List


def func():
    pass


nums = []
nums2 = []
nums3: list[int] = func()
nums4: List[int]


class C:
    def append(self, x):
        pass
```

The `pass` statements below separate independent groups of appends.

```py
# snapshot: repeated-append
nums.append(1)
nums.append(2)
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:18:1
   |
18 | / nums.append(1)
19 | | nums.append(2)
   | |______________^
help: Replace with `nums.extend((1, 2))`
   |
17 | # snapshot: repeated-append
   - nums.append(1)
   - nums.append(2)
18 + nums.extend((1, 2))
19 | pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
pass
# error: 1 [repeated-append] "Use `nums3.extend((1, 2))` instead of repeatedly calling `nums3.append()`"
nums3.append(1)
nums3.append(2)
```

```py
pass
# error: 1 [repeated-append] "Use `nums4.extend((1, 2))` instead of repeatedly calling `nums4.append()`"
nums4.append(1)
nums4.append(2)
```

```py
pass
```

Interleaving another list mutation prevents a combined fix.

```py
# snapshot: repeated-append
nums.append(1)
nums2.append(1)
nums.append(2)
nums.append(3)
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2, 3))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:30:1
   |
30 | / nums.append(1)
31 | | nums2.append(1)
32 | | nums.append(2)
33 | | nums.append(3)
   | |______________^
help: Replace with `nums.extend((1, 2, 3))`
```

```py
pass
```

```py
# snapshot: repeated-append
nums.append(1)
nums2.append(1)
nums.append(2)
# snapshot: repeated-append
nums3.append(1)
nums.append(3)
# snapshot: repeated-append
nums4.append(1)
nums4.append(2)
nums3.append(2)
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2, 3))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:36:1
   |
36 | / nums.append(1)
37 | | nums2.append(1)
38 | | nums.append(2)
39 | | # snapshot: repeated-append
40 | | nums3.append(1)
41 | | nums.append(3)
   | |______________^
help: Replace with `nums.extend((1, 2, 3))`


error[FURB113]: Use `nums3.extend((1, 2))` instead of repeatedly calling `nums3.append()`
  --> src/mdtest_snippet.py:40:1
   |
40 | / nums3.append(1)
41 | | nums.append(3)
42 | | # snapshot: repeated-append
43 | | nums4.append(1)
44 | | nums4.append(2)
45 | | nums3.append(2)
   | |_______________^
help: Replace with `nums3.extend((1, 2))`


error[FURB113]: Use `nums4.extend((1, 2))` instead of repeatedly calling `nums4.append()`
  --> src/mdtest_snippet.py:43:1
   |
43 | / nums4.append(1)
44 | | nums4.append(2)
   | |_______________^
help: Replace with `nums4.extend((1, 2))`
   |
42 | # snapshot: repeated-append
   - nums4.append(1)
   - nums4.append(2)
43 + nums4.extend((1, 2))
44 | nums3.append(2)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
pass
```

```py
# snapshot: repeated-append
nums.append(1)
nums.append(2)
nums.append(3)
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2, 3))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:48:1
   |
48 | / nums.append(1)
49 | | nums.append(2)
50 | | nums.append(3)
   | |______________^
help: Replace with `nums.extend((1, 2, 3))`
   |
47 | # snapshot: repeated-append
   - nums.append(1)
   - nums.append(2)
   - nums.append(3)
48 + nums.extend((1, 2, 3))
49 | if True:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    # snapshot: repeated-append
    nums.append(1)
    nums.append(2)
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:53:5
   |
53 | /     nums.append(1)
54 | |     nums.append(2)
   | |__________________^
help: Replace with `nums.extend((1, 2))`
   |
52 |     # snapshot: repeated-append
   -     nums.append(1)
   -     nums.append(2)
53 +     nums.extend((1, 2))
54 | if True:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    # snapshot: repeated-append
    nums.append(1)
    nums.append(2)
    pass
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:57:5
   |
57 | /     nums.append(1)
58 | |     nums.append(2)
   | |__________________^
help: Replace with `nums.extend((1, 2))`
   |
56 |     # snapshot: repeated-append
   -     nums.append(1)
   -     nums.append(2)
57 +     nums.extend((1, 2))
58 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    # snapshot: repeated-append
    nums.append(1)
    nums2.append(1)
    nums.append(2)
    nums.append(3)
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2, 3))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:62:5
   |
62 | /     nums.append(1)
63 | |     nums2.append(1)
64 | |     nums.append(2)
65 | |     nums.append(3)
   | |__________________^
help: Replace with `nums.extend((1, 2, 3))`
```

```py
def yes_one(x: list[int]):
    # snapshot: repeated-append
    x.append(1)
    x.append(2)
```

```snapshot
error[FURB113]: Use `x.extend((1, 2))` instead of repeatedly calling `x.append()`
  --> src/mdtest_snippet.py:68:5
   |
68 | /     x.append(1)
69 | |     x.append(2)
   | |_______________^
help: Replace with `x.extend((1, 2))`
   |
67 |     # snapshot: repeated-append
   -     x.append(1)
   -     x.append(2)
68 +     x.extend((1, 2))
69 | def yes_two(x: List[int]):
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def yes_two(x: List[int]):
    # error: 5 [repeated-append] "Use `x.extend((1, 2))` instead of repeatedly calling `x.append()`"
    x.append(1)
    x.append(2)
```

```py
def yes_three(*, x: list[int]):
    # error: 5 [repeated-append] "Use `x.extend((1, 2))` instead of repeatedly calling `x.append()`"
    x.append(1)
    x.append(2)
```

```py
def yes_four(x: list[int], /):
    # error: 5 [repeated-append] "Use `x.extend((1, 2))` instead of repeatedly calling `x.append()`"
    x.append(1)
    x.append(2)
```

```py
def yes_five(x: list[int], y: list[int]):
    # snapshot: repeated-append
    x.append(1)
    x.append(2)
    y.append(1)
    x.append(3)
```

```snapshot
error[FURB113]: Use `x.extend((1, 2, 3))` instead of repeatedly calling `x.append()`
  --> src/mdtest_snippet.py:84:5
   |
84 | /     x.append(1)
85 | |     x.append(2)
86 | |     y.append(1)
87 | |     x.append(3)
   | |_______________^
help: Replace with `x.extend((1, 2, 3))`
```

```py
def yes_six(x: list):
    # error: 5 [repeated-append] "Use `x.extend((1, 2))` instead of repeatedly calling `x.append()`"
    x.append(1)
    x.append(2)
```

```py
if True:
    # snapshot: repeated-append
    nums.append(1)
    # comment
    nums.append(2)
    # comment
    nums.append(3)
```

```snapshot
error[FURB113]: Use `nums.extend((1, 2, 3))` instead of repeatedly calling `nums.append()`
  --> src/mdtest_snippet.py:94:5
   |
94 | /     nums.append(1)
95 | |     # comment
96 | |     nums.append(2)
97 | |     # comment
98 | |     nums.append(3)
   | |__________________^
help: Replace with `nums.extend((1, 2, 3))`
```

Separated appends and receivers that are not known lists are accepted.

```py
nums.append(1)
pass
nums.append(2)
if True:
    nums.append(1)
    pass
    nums.append(2)
nums.append(1)
pass
nums.append(1)
nums2.append(2)
nums.copy()
nums.copy()
c = C()
c.append(1)
c.append(2)


def not_one(x):
    x.append(1)
    x.append(2)


def not_two(x: C):
    x.append(1)
    x.append(2)


# redefining a list variable with a new type shouldn't confuse ruff.
nums2 = C()
nums2.append(1)
nums2.append(2)
```
