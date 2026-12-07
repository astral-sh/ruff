# `global-variable-not-assigned` (`PLW0602`)

```toml
target-version = "py315"
lint.select = ["PLW0602"]
```

## Global declarations without assignments

A `global` declaration is unnecessary when a function never assigns to the name. Reading the name does not count as an assignment.

```py
def f():
    global X  # snapshot: global-variable-not-assigned


def f():
    global X  # error: 12 [global-variable-not-assigned] "Using global for `X` but no assignment is done"

    print(X)
```

```snapshot
error[PLW0602]: Using global for `X` but no assignment is done
 --> src/mdtest_snippet.py:2:12
  |
2 |     global X  # snapshot: global-variable-not-assigned
  |            ^
```

Deleting a global name, assigning to it, unpacking into it, or using an augmented assignment makes the declaration meaningful.

```py
def f():
    global X

    if X > 0:
        del X


def f():
    global X

    X = 1


def f():
    global X

    (X, y) = (1, 2)


def f():
    global X

    del X


def f():
    global X

    X += 1
```
