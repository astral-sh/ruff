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

## Skipping an enclosing scope

The exception to the reassignment described above is when there is an intervening binding in an
enclosing scope. `global` can be used to skip this scope and refer to the module-level variable of
the same name instead.

In these cases, the enclosing function also declares `X` as global, so there's no local `X` to skip.

```py
def f():
    global X  # error: [global-variable-not-assigned]

    def g():
        global X  # error: [global-variable-not-assigned]

        print(X)


def f():
    global X

    X = 1

    def g():
        global X  # error: [global-variable-not-assigned]

        print(X)


def f():
    global X

    del X

    def g():
        global X  # error: [global-variable-not-assigned]

        print(X)
```

Names bound in a class scope aren't visible to the functions nested within it.

```py
class C:
    X = 1

    def f(self):
        global X  # error: [global-variable-not-assigned]

        print(X)
```

The enclosing function binds `X`, but nothing reads it.

```py
def f():
    X = 1

    def g():
        global X  # error: [global-variable-not-assigned]
```

The nearest enclosing binding is a `global`, which makes the outer local unreachable anyway.

```py
def f():
    X = 1

    def g():
        global X  # error: [global-variable-not-assigned]

        def h():
            global X  # error: [global-variable-not-assigned]

            print(X)
```

The following cases have no diagnostics.

Here, the enclosing function binds `X`, so `global` is needed to read the global `X`.

```py
def f():
    X = 1

    def g():
        global X

        print(X)


def f():
    X = 1

    def g():
        def h():
            global X

            print(X)


def f():
    X = 1

    def g():
        global X

        def h():
            print(X)
```

The enclosing function's type parameter `X` would otherwise be read instead of the global `X`.

```py
def f[X]():
    def g():
        global X

        print(X)
```

`g` rebinds `f`'s `X` with `nonlocal`, so `global` is needed to read the global `X`.

```py
def f():
    X = 1

    def g():
        nonlocal X

        def h():
            global X

            print(X)
```
