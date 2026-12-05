# `unnecessary-assign-before-yield` (`RUF070`)

```toml
target-version = "py315"
lint.select = ["RUF070"]
lint.preview = true
```

## Assignment and yield

Ruff reports a local assignment used only by the immediately following `yield`. The unsafe fix
yields the assigned expression directly.

```py
def foo():
    x = 1
    yield x  # snapshot: unnecessary-assign-before-yield
```

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield` statement
 --> src/mdtest_snippet.py:3:11
  |
3 |     yield x  # snapshot: unnecessary-assign-before-yield
  |           ^
help: Remove unnecessary assignment
  |
1 | def foo():
  -     x = 1
  -     yield x  # snapshot: unnecessary-assign-before-yield
2 +     yield 1
3 | def foo():
  |
note: This is an unsafe fix and may change runtime behavior
```

The same check applies to `yield from`.

```py
def foo():
    x = [1, 2, 3]
    yield from x  # snapshot: unnecessary-assign-before-yield
```

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield from` statement
 --> src/mdtest_snippet.py:6:16
  |
6 |     yield from x  # snapshot: unnecessary-assign-before-yield
  |                ^
help: Remove unnecessary assignment
  |
4 | def foo():
  -     x = [1, 2, 3]
  -     yield from x  # snapshot: unnecessary-assign-before-yield
5 +     yield from [1, 2, 3]
6 | def foo():
  |
note: This is an unsafe fix and may change runtime behavior
```

Assignments immediately before a yield are also checked inside loops and conditionals.

```py
def foo():
    for i in range(10):
        x = i * 2
        yield x  # snapshot: unnecessary-assign-before-yield


def foo():
    if True:
        x = 1
        yield x  # snapshot: unnecessary-assign-before-yield
```

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:10:15
   |
10 |         yield x  # snapshot: unnecessary-assign-before-yield
   |               ^
help: Remove unnecessary assignment
   |
8  |     for i in range(10):
   -         x = i * 2
   -         yield x  # snapshot: unnecessary-assign-before-yield
9  +         yield i * 2
10 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:16:15
   |
16 |         yield x  # snapshot: unnecessary-assign-before-yield
   |               ^
help: Remove unnecessary assignment
   |
14 |     if True:
   -         x = 1
   -         yield x  # snapshot: unnecessary-assign-before-yield
15 +         yield 1
16 | def foo():
   |
note: This is an unsafe fix and may change runtime behavior
```

The assignment and yield can share a `with` or `try` body.

```py
def foo():
    with open("foo.txt") as f:
        x = f.read()
        yield x  # snapshot: unnecessary-assign-before-yield


def foo():
    try:
        x = something()
        yield x  # snapshot: unnecessary-assign-before-yield
    except Exception:
        pass
```

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:20:15
   |
20 |         yield x  # snapshot: unnecessary-assign-before-yield
   |               ^
help: Remove unnecessary assignment
   |
18 |     with open("foo.txt") as f:
   -         x = f.read()
   -         yield x  # snapshot: unnecessary-assign-before-yield
19 +         yield f.read()
20 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:26:15
   |
26 |         yield x  # snapshot: unnecessary-assign-before-yield
   |               ^
help: Remove unnecessary assignment
   |
24 |     try:
   -         x = something()
   -         yield x  # snapshot: unnecessary-assign-before-yield
25 +         yield something()
26 |     except Exception:
   |
note: This is an unsafe fix and may change runtime behavior
```

Call expressions can be yielded directly, including through `yield from`.

```py
def foo():
    x = some_function()
    yield x  # snapshot: unnecessary-assign-before-yield


def foo():
    x = some_generator()
    yield from x  # snapshot: unnecessary-assign-before-yield
```

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:31:11
   |
31 |     yield x  # snapshot: unnecessary-assign-before-yield
   |           ^
help: Remove unnecessary assignment
   |
29 | def foo():
   -     x = some_function()
   -     yield x  # snapshot: unnecessary-assign-before-yield
30 +     yield some_function()
31 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF070]: Unnecessary assignment to `x` before `yield from` statement
  --> src/mdtest_snippet.py:36:16
   |
36 |     yield from x  # snapshot: unnecessary-assign-before-yield
   |                ^
help: Remove unnecessary assignment
   |
34 | def foo():
   -     x = some_generator()
   -     yield from x  # snapshot: unnecessary-assign-before-yield
35 +     yield from some_generator()
36 | def foo():
   |
note: This is an unsafe fix and may change runtime behavior
```

Lambda and assignment expressions retain their original expression syntax.

```py
def foo():
    x = lambda: 1
    yield x  # snapshot: unnecessary-assign-before-yield


def foo():
    x = (y := 1)
    yield x  # snapshot: unnecessary-assign-before-yield
```

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:39:11
   |
39 |     yield x  # snapshot: unnecessary-assign-before-yield
   |           ^
help: Remove unnecessary assignment
   |
37 | def foo():
   -     x = lambda: 1
   -     yield x  # snapshot: unnecessary-assign-before-yield
38 +     yield lambda: 1
39 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:44:11
   |
44 |     yield x  # snapshot: unnecessary-assign-before-yield
   |           ^
help: Remove unnecessary assignment
   |
42 | def foo():
   -     x = (y := 1)
   -     yield x  # snapshot: unnecessary-assign-before-yield
43 +     yield (y := 1)
44 | def foo():
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix formats the yield expression correctly even when the assignment has no space after `=`.

<!-- fmt:off -->

```py
def foo():
    x =1
    yield x  # snapshot: unnecessary-assign-before-yield
```

<!-- fmt:on -->

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:47:11
   |
47 |     yield x  # snapshot: unnecessary-assign-before-yield
   |           ^
help: Remove unnecessary assignment
   |
45 | def foo():
   -     x =1
   -     yield x  # snapshot: unnecessary-assign-before-yield
46 +     yield 1
47 | def foo():
   |
note: This is an unsafe fix and may change runtime behavior
```

An assigned yield expression requires parentheses when it becomes the value of another yield.

```py
def foo():
    x = yield 1
    yield x  # snapshot: unnecessary-assign-before-yield
```

```snapshot
error[RUF070]: Unnecessary assignment to `x` before `yield` statement
  --> src/mdtest_snippet.py:50:11
   |
50 |     yield x  # snapshot: unnecessary-assign-before-yield
   |           ^
help: Remove unnecessary assignment
   |
48 | def foo():
   -     x = yield 1
   -     yield x  # snapshot: unnecessary-assign-before-yield
49 +     yield (yield 1)
50 | def foo():
   |
note: This is an unsafe fix and may change runtime behavior
```

Moving a value out of a `with` body changes when the file closes, so this assignment is retained.

```py
def foo():
    with open("foo.txt") as f:
        x = f.read()
    yield x
```

A variable referenced before or after the yield, or yielded more than once, is retained.

```py
def foo():
    x = 1
    yield x
    print(x)


def foo():
    x = 1
    print(x)
    yield x


def foo():
    x = 1
    yield x
    yield x
```

Annotations and `nonlocal` or `global` declarations prevent the rewrite.

```py
def foo():
    x: int
    x = 1
    yield x


def foo():
    x = 0

    def bar():
        nonlocal x
        x = 1
        yield x


def foo():
    global x
    x = 1
    yield x
```

An intervening statement, augmented assignment, or unpacking assignment is not rewritten.

```py
def foo():
    x = 1
    print("hello")
    yield x


def foo():
    x = 1
    x += 1
    yield x


def foo():
    x, y = 1, 2
    yield x
```

Attribute targets, an empty yield, chained assignments, and different yielded names are not
reported.

```py
def foo():
    self.x = 1
    yield self.x


def foo():
    x = 1
    yield


def foo():
    x = y = 1
    yield x


def foo():
    x = 1
    yield y
```

References from a nested function or comprehension also keep the assignment in place.

```py
def foo():
    x = 1

    def inner():
        print(x)

    yield x


def foo():
    x = 1
    _ = [i for i in x]
    yield x
```

Yields of other expressions are accepted, as is a binding referenced by a subsequently defined
function.

```py
def foo():
    yield from [1, 2, 3]


def foo():
    yield 1


def foo():
    x = compute()
    yield x

    def bar():
        return x


def foo():
    x = 1
    yield x + 1


def foo():
    x = [1, 2, 3]
    yield from [1, 2, 3]
```

Annotated assignments and an assignment in a context manager that may suppress an exception are
retained.

```py
def foo():
    x: int = 1
    yield x


import contextlib


def foo():
    x = default()
    with contextlib.suppress(Exception):
        x = something()
    yield x
```
