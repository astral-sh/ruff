# `if-with-identical-branches` (`SIM114`)

```toml
target-version = "py315"
lint.select = ["SIM114"]
```

## Identical branches

Adjacent `if` and `elif` branches with identical bodies can be combined with `or`.

```py
# snapshot: if-with-identical-branches
if a:
    b
elif c:
    b
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
 --> src/mdtest_snippet.py:2:1
  |
2 | / if a:
3 | |     b
4 | | elif c:
5 | |     b
  | |_____^
help: Combine `if` branches
  |
1 | # snapshot: if-with-identical-branches
  - if a:
  -     b
  - elif c:
2 + if a or c:
3 |     b
  |
```

```py
# snapshot: if-with-identical-branches
if a:  # we preserve comments, too!
    b
elif c:  # but not on the second branch
    b
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:7:1
   |
 7 | / if a:  # we preserve comments, too!
 8 | |     b
 9 | | elif c:  # but not on the second branch
10 | |     b
   | |_____^
help: Combine `if` branches
  |
6 | # snapshot: if-with-identical-branches
  - if a:  # we preserve comments, too!
  -     b
  - elif c:  # but not on the second branch
7 + if a or c:  # we preserve comments, too!
8 |     b
  |
```

```py
# snapshot: if-with-identical-branches
if x == 1:
    for _ in range(20):
        print("hello")
elif x == 2:
    for _ in range(20):
        print("hello")
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:12:1
   |
12 | / if x == 1:
13 | |     for _ in range(20):
14 | |         print("hello")
15 | | elif x == 2:
16 | |     for _ in range(20):
17 | |         print("hello")
   | |______________________^
help: Combine `if` branches
   |
11 | # snapshot: if-with-identical-branches
   - if x == 1:
   -     for _ in range(20):
   -         print("hello")
   - elif x == 2:
12 + if x == 1 or x == 2:
13 |     for _ in range(20):
   |
```

```py
# snapshot: if-with-identical-branches
if x == 1:
    if True:
        for _ in range(20):
            print("hello")
elif x == 2:
    if True:
        for _ in range(20):
            print("hello")
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:19:1
   |
19 | / if x == 1:
20 | |     if True:
21 | |         for _ in range(20):
22 | |             print("hello")
23 | | elif x == 2:
24 | |     if True:
25 | |         for _ in range(20):
26 | |             print("hello")
   | |__________________________^
help: Combine `if` branches
   |
18 | # snapshot: if-with-identical-branches
   - if x == 1:
   -     if True:
   -         for _ in range(20):
   -             print("hello")
   - elif x == 2:
19 + if x == 1 or x == 2:
20 |     if True:
   |
```

```py
# snapshot: if-with-identical-branches
if (
    x == 1
    and y == 2
    and z == 3
    and a == 4
    and b == 5
    and c == 6
    and d == 7
    and e == 8
    and f == 9
    and g == 10
    and h == 11
    and i == 12
    and j == 13
    and k == 14
):
    pass
elif 1 == 2:
    pass
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:28:1
   |
28 | / if (
29 | |     x == 1
30 | |     and y == 2
31 | |     and z == 3
32 | |     and a == 4
33 | |     and b == 5
34 | |     and c == 6
35 | |     and d == 7
36 | |     and e == 8
37 | |     and f == 9
38 | |     and g == 10
39 | |     and h == 11
40 | |     and i == 12
41 | |     and j == 13
42 | |     and k == 14
43 | | ):
44 | |     pass
45 | | elif 1 == 2:
46 | |     pass
   | |________^
help: Combine `if` branches
   |
42 |     and k == 14
   - ):
   -     pass
   - elif 1 == 2:
43 + ) or 1 == 2:
44 |     pass
   |
```

Branches with different bodies or diverging comments are left unchanged.

```py
def complicated_calc(*arg, **kwargs):
    return 42


def func(p):
    if p == 2:
        return complicated_calc(microsecond=0)
    elif p == 3:
        return complicated_calc(microsecond=0, second=0)
    return None


a = False
b = True
c = True

if a:
    z = 1
elif b:
    z = 2
elif c:
    z = 1

if result.eofs == "F":
    errors = 1
else:
    errors = 1

if a:
    # Ignore branches with diverging comments because it means we're repeating
    # the bodies because we have different reasons for each branch
    x = 1
elif c:
    x = 1
```

Assignment expressions are parenthesized when their conditions are merged.

```py
def func():
    """Ensure that the named expression is parenthesized when merged."""
    a = True
    b = False
    # snapshot: if-with-identical-branches
    if a > b:  # end-of-line
        return 3
    elif a := 1:
        return 3
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:86:5
   |
86 | /     if a > b:  # end-of-line
87 | |         return 3
88 | |     elif a := 1:
89 | |         return 3
   | |________________^
help: Combine `if` branches
   |
85 |     # snapshot: if-with-identical-branches
   -     if a > b:  # end-of-line
   -         return 3
   -     elif a := 1:
86 +     if a > b or (a := 1):  # end-of-line
87 |         return 3
   |
```

Comments on the retained branch and one-line suites are preserved in the fix.

```py
# error: 1 [if-with-identical-branches] "Combine `if` branches using logical `or` operator"
if a:  # we preserve comments, too!
    b
elif c:  # but not on the second branch
    b
```

<!-- fmt:off -->

```py
# snapshot: if-with-identical-branches
if a: b  # here's a comment
elif c: b
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:96:1
   |
96 | / if a: b  # here's a comment
97 | | elif c: b
   | |_________^
help: Combine `if` branches
   |
95 | # snapshot: if-with-identical-branches
   - if a: b  # here's a comment
   - elif c: b
96 + if a or c: b  # here's a comment
97 | # snapshot: if-with-identical-branches
   |
```

<!-- fmt:on -->

A conditional expression used as a condition is parenthesized when combined ([#12732](https://github.com/astral-sh/ruff/issues/12732)).

```py
# snapshot: if-with-identical-branches
if False if True else False:
    print(1)
elif True:
    print(1)
else:
    print(2)
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
   --> src/mdtest_snippet.py:99:1
    |
 99 | / if False if True else False:
100 | |     print(1)
101 | | elif True:
102 | |     print(1)
    | |____________^
help: Combine `if` branches
    |
98  | # snapshot: if-with-identical-branches
    - if False if True else False:
    -     print(1)
    - elif True:
99  + if (False if True else False) or True:
100 |     print(1)
    |
```

## End-of-line comments

The combined branch preserves the comment from its first header.

```py
def func():
    a = True
    b = False
    # snapshot: if-with-identical-branches
    if a > b:  # end-of-line
        return 3
    elif a == b:
        return 3
    # snapshot: if-with-identical-branches
    elif a < b:  # end-of-line
        return 4
    elif b is None:
        return 4
```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
 --> src/mdtest_snippet.py:5:5
  |
5 | /     if a > b:  # end-of-line
6 | |         return 3
7 | |     elif a == b:
8 | |         return 3
  | |________________^
help: Combine `if` branches
  |
4 |     # snapshot: if-with-identical-branches
  -     if a > b:  # end-of-line
  -         return 3
  -     elif a == b:
5 +     if a > b or a == b:  # end-of-line
6 |         return 3
  |


error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:10:5
   |
10 | /     elif a < b:  # end-of-line
11 | |         return 4
12 | |     elif b is None:
13 | |         return 4
   | |________________^
help: Combine `if` branches
   |
9  |     # snapshot: if-with-identical-branches
   -     elif a < b:  # end-of-line
10 +     elif a < b or b is None:  # end-of-line
11 |         return 4
   -     elif b is None:
   -         return 4
   |
```

## Tab-indented branch

The fix combines an inline suite with a tab-indented `elif` body while preserving the original test spelling.

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
# snapshot: if-with-identical-branches
if(x > 200): pass
elif(100 < x and x < 200 and 300 < y and y < 800):
	pass

```

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
 --> src/mdtest_snippet.py:2:1
  |
2 | / if(x > 200): pass
3 | | elif(100 < x and x < 200 and 300 < y and y < 800):
4 | |     pass
  | |________^
help: Combine `if` branches
  |
1 | # snapshot: if-with-identical-branches
  - if(x > 200): pass
  - elif(100 < x and x < 200 and 300 < y and y < 800):
  - 	pass
2 + if(x > 200) or (100 < x and x < 200 and 300 < y and y < 800): pass
  |
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->

## Nested identical branches

Combining an outer pair does not hide identical branches nested inside either body.

<!-- fmt:off -->

```py
# snapshot: if-with-identical-branches
if x == 1:
    # snapshot: if-with-identical-branches
    if True:
        for _ in range(20):
            print("hello")
    elif False:
        for _ in range(20):
            print("hello")
elif x == 2:
    # snapshot: if-with-identical-branches
    if True:
        for _ in range(20):
            print("hello")
    elif False:
        for _ in range(20):
            print("hello")

```

<!-- fmt:on -->

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:2:1
   |
 2 | / if x == 1:
 3 | |     # snapshot: if-with-identical-branches
 4 | |     if True:
 5 | |         for _ in range(20):
 6 | |             print("hello")
 7 | |     elif False:
 8 | |         for _ in range(20):
 9 | |             print("hello")
10 | | elif x == 2:
11 | |     # snapshot: if-with-identical-branches
12 | |     if True:
13 | |         for _ in range(20):
14 | |             print("hello")
15 | |     elif False:
16 | |         for _ in range(20):
17 | |             print("hello")
   | |__________________________^
help: Combine `if` branches
  |
1 | # snapshot: if-with-identical-branches
  - if x == 1:
  -     # snapshot: if-with-identical-branches
  -     if True:
  -         for _ in range(20):
  -             print("hello")
  -     elif False:
  -         for _ in range(20):
  -             print("hello")
  - elif x == 2:
2 + if x == 1 or x == 2:
3 |     # snapshot: if-with-identical-branches
  |


error[SIM114]: Combine `if` branches using logical `or` operator
 --> src/mdtest_snippet.py:4:5
  |
4 | /     if True:
5 | |         for _ in range(20):
6 | |             print("hello")
7 | |     elif False:
8 | |         for _ in range(20):
9 | |             print("hello")
  | |__________________________^
help: Combine `if` branches
  |
3 |     # snapshot: if-with-identical-branches
  -     if True:
  -         for _ in range(20):
  -             print("hello")
  -     elif False:
4 +     if True or False:
5 |         for _ in range(20):
  |


error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:12:5
   |
12 | /     if True:
13 | |         for _ in range(20):
14 | |             print("hello")
15 | |     elif False:
16 | |         for _ in range(20):
17 | |             print("hello")
   | |__________________________^
help: Combine `if` branches
   |
11 |     # snapshot: if-with-identical-branches
   -     if True:
   -         for _ in range(20):
   -             print("hello")
   -     elif False:
12 +     if True or False:
13 |         for _ in range(20):
   |
```

## Overlapping `elif` pairs

Each adjacent pair with the same body has its own safe fix, even when several pairs overlap.

<!-- fmt:off -->

```py
if result.eofs == "O":
    pass
elif result.eofs == "S":
    skipped = 1
# snapshot: if-with-identical-branches
elif result.eofs == "F":
    errors = 1
# snapshot: if-with-identical-branches
elif result.eofs == "E":
    errors = 1
# snapshot: if-with-identical-branches
elif result.eofs == "X":
    errors = 1
elif result.eofs == "C":
    errors = 1

```

<!-- fmt:on -->

```snapshot
error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:6:1
   |
 6 | / elif result.eofs == "F":
 7 | |     errors = 1
 8 | | # snapshot: if-with-identical-branches
 9 | | elif result.eofs == "E":
10 | |     errors = 1
   | |______________^
help: Combine `if` branches
  |
5 | # snapshot: if-with-identical-branches
  - elif result.eofs == "F":
  -     errors = 1
  - # snapshot: if-with-identical-branches
  - elif result.eofs == "E":
6 + elif result.eofs == "F" or result.eofs == "E":
7 |     errors = 1
  |


error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:9:1
   |
 9 | / elif result.eofs == "E":
10 | |     errors = 1
11 | | # snapshot: if-with-identical-branches
12 | | elif result.eofs == "X":
13 | |     errors = 1
   | |______________^
help: Combine `if` branches
   |
8  | # snapshot: if-with-identical-branches
   - elif result.eofs == "E":
   -     errors = 1
   - # snapshot: if-with-identical-branches
   - elif result.eofs == "X":
9  + elif result.eofs == "E" or result.eofs == "X":
10 |     errors = 1
   |


error[SIM114]: Combine `if` branches using logical `or` operator
  --> src/mdtest_snippet.py:12:1
   |
12 | / elif result.eofs == "X":
13 | |     errors = 1
14 | | elif result.eofs == "C":
15 | |     errors = 1
   | |______________^
help: Combine `if` branches
   |
11 | # snapshot: if-with-identical-branches
   - elif result.eofs == "X":
   -     errors = 1
   - elif result.eofs == "C":
12 + elif result.eofs == "X" or result.eofs == "C":
13 |     errors = 1
   |
```
