# `consecutive-global-or-nonlocal-statements` (`FURB154`)

```toml
target-version = "py315"
lint.select = ["FURB154"]
lint.preview = true
```

## Consecutive declarations

Consecutive `global` or `nonlocal` statements can be combined. Intervening statements keep separate declaration groups; comments can make the fix unsafe.

```py
def f1():
    # snapshot: consecutive-global-or-nonlocal-statements
    global x
    global y
```

```snapshot
error[FURB154]: Use of repeated consecutive `global`
 --> src/mdtest_snippet.py:3:5
  |
3 | /     global x
4 | |     global y
  | |____________^
help: Merge `global` statements
  |
2 |     # snapshot: consecutive-global-or-nonlocal-statements
  -     global x
  -     global y
3 +     global x, y
4 | def f3():
  |
```

```py
def f3():
    # snapshot: consecutive-global-or-nonlocal-statements
    global x
    global y
    global z
```

```snapshot
error[FURB154]: Use of repeated consecutive `global`
 --> src/mdtest_snippet.py:7:5
  |
7 | /     global x
8 | |     global y
9 | |     global z
  | |____________^
help: Merge `global` statements
  |
6 |     # snapshot: consecutive-global-or-nonlocal-statements
  -     global x
  -     global y
  -     global z
7 +     global x, y, z
8 | def f4():
  |
```

```py
def f4():
    # snapshot: consecutive-global-or-nonlocal-statements
    global x
    global y
    pass
    # snapshot: consecutive-global-or-nonlocal-statements
    global x
    global y
```

```snapshot
error[FURB154]: Use of repeated consecutive `global`
  --> src/mdtest_snippet.py:12:5
   |
12 | /     global x
13 | |     global y
   | |____________^
help: Merge `global` statements
   |
11 |     # snapshot: consecutive-global-or-nonlocal-statements
   -     global x
   -     global y
12 +     global x, y
13 |     pass
   |


error[FURB154]: Use of repeated consecutive `global`
  --> src/mdtest_snippet.py:16:5
   |
16 | /     global x
17 | |     global y
   | |____________^
help: Merge `global` statements
   |
15 |     # snapshot: consecutive-global-or-nonlocal-statements
   -     global x
   -     global y
16 +     global x, y
17 | def f2():
   |
```

```py
def f2():
    x = y = z = 1

    def inner():
        # snapshot: consecutive-global-or-nonlocal-statements
        nonlocal x
        nonlocal y

    def inner2():
        # snapshot: consecutive-global-or-nonlocal-statements
        nonlocal x
        nonlocal y
        nonlocal z

    def inner3():
        # snapshot: consecutive-global-or-nonlocal-statements
        nonlocal x
        nonlocal y
        pass
        # snapshot: consecutive-global-or-nonlocal-statements
        nonlocal x
        nonlocal y
```

```snapshot
error[FURB154]: Use of repeated consecutive `nonlocal`
  --> src/mdtest_snippet.py:23:9
   |
23 | /         nonlocal x
24 | |         nonlocal y
   | |__________________^
help: Merge `nonlocal` statements
   |
22 |         # snapshot: consecutive-global-or-nonlocal-statements
   -         nonlocal x
   -         nonlocal y
23 +         nonlocal x, y
24 |
   |


error[FURB154]: Use of repeated consecutive `nonlocal`
  --> src/mdtest_snippet.py:28:9
   |
28 | /         nonlocal x
29 | |         nonlocal y
30 | |         nonlocal z
   | |__________________^
help: Merge `nonlocal` statements
   |
27 |         # snapshot: consecutive-global-or-nonlocal-statements
   -         nonlocal x
   -         nonlocal y
   -         nonlocal z
28 +         nonlocal x, y, z
29 |
   |


error[FURB154]: Use of repeated consecutive `nonlocal`
  --> src/mdtest_snippet.py:34:9
   |
34 | /         nonlocal x
35 | |         nonlocal y
   | |__________________^
help: Merge `nonlocal` statements
   |
33 |         # snapshot: consecutive-global-or-nonlocal-statements
   -         nonlocal x
   -         nonlocal y
34 +         nonlocal x, y
35 |         pass
   |


error[FURB154]: Use of repeated consecutive `nonlocal`
  --> src/mdtest_snippet.py:38:9
   |
38 | /         nonlocal x
39 | |         nonlocal y
   | |__________________^
help: Merge `nonlocal` statements
   |
37 |         # snapshot: consecutive-global-or-nonlocal-statements
   -         nonlocal x
   -         nonlocal y
38 +         nonlocal x, y
39 | def f5():
   |
```

```py
def f5():
    w = x = y = z = 1

    def inner():
        # snapshot: consecutive-global-or-nonlocal-statements
        global w
        global x
        # snapshot: consecutive-global-or-nonlocal-statements
        nonlocal y
        nonlocal z

    def inner2():
        global x
        # snapshot: consecutive-global-or-nonlocal-statements
        nonlocal y
        nonlocal z
```

```snapshot
error[FURB154]: Use of repeated consecutive `global`
  --> src/mdtest_snippet.py:45:9
   |
45 | /         global w
46 | |         global x
   | |________________^
help: Merge `global` statements
   |
44 |         # snapshot: consecutive-global-or-nonlocal-statements
   -         global w
   -         global x
45 +         global w, x
46 |         # snapshot: consecutive-global-or-nonlocal-statements
   |


error[FURB154]: Use of repeated consecutive `nonlocal`
  --> src/mdtest_snippet.py:48:9
   |
48 | /         nonlocal y
49 | |         nonlocal z
   | |__________________^
help: Merge `nonlocal` statements
   |
47 |         # snapshot: consecutive-global-or-nonlocal-statements
   -         nonlocal y
   -         nonlocal z
48 +         nonlocal y, z
49 |
   |


error[FURB154]: Use of repeated consecutive `nonlocal`
  --> src/mdtest_snippet.py:54:9
   |
54 | /         nonlocal y
55 | |         nonlocal z
   | |__________________^
help: Merge `nonlocal` statements
   |
53 |         # snapshot: consecutive-global-or-nonlocal-statements
   -         nonlocal y
   -         nonlocal z
54 +         nonlocal y, z
55 | def f6():
   |
```

```py
def f6():
    # snapshot: consecutive-global-or-nonlocal-statements
    global x, y, z
    global a, b, c
    global d, e, f
```

```snapshot
error[FURB154]: Use of repeated consecutive `global`
  --> src/mdtest_snippet.py:58:5
   |
58 | /     global x, y, z
59 | |     global a, b, c
60 | |     global d, e, f
   | |__________________^
help: Merge `global` statements
   |
57 |     # snapshot: consecutive-global-or-nonlocal-statements
   -     global x, y, z
   -     global a, b, c
   -     global d, e, f
58 +     global x, y, z, a, b, c, d, e, f
59 | # Ok
   |
```

```py
# Ok


def fx():
    x = y = 1

    def inner():
        global x
        nonlocal y

    def inner2():
        nonlocal x
        pass
        nonlocal y


def fy():
    global x
    pass
    global y


def fz():
    pass
    global x
```

```py
def func():
    # snapshot: consecutive-global-or-nonlocal-statements
    global x
    # text
    global y

    print(x, y)
```

```snapshot
error[FURB154]: Use of repeated consecutive `global`
  --> src/mdtest_snippet.py:88:5
   |
88 | /     global x
89 | |     # text
90 | |     global y
   | |____________^
help: Merge `global` statements
   |
87 |     # snapshot: consecutive-global-or-nonlocal-statements
   -     global x
   -     # text
   -     global y
88 +     global x, y
89 |
   |
note: This is an unsafe fix and may change runtime behavior
```
