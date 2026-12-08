# `nonlocal-and-global` (`PLE0115`)

```toml
target-version = "py315"
lint.select = ["PLE0115"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Conflicting declarations

The same name cannot be declared both `global` and `nonlocal` in one function scope.

```py
counter = 0


def count():
    # snapshot: nonlocal-and-global
    global counter
    nonlocal counter
    counter += 1
```

```snapshot
error[PLE0115]: Name `counter` is both `nonlocal` and `global`
 --> src/mdtest_snippet.py:6:12
  |
6 |     global counter
  |            ^^^^^^^
```

Declarations in different branches of the same function still conflict.

```py
def count():
    counter = 0

    def count(counter_type):
        if counter_type == "nonlocal":
            nonlocal counter
            counter += 1
        else:
            # error: 20 [nonlocal-and-global] "Name `counter` is both `nonlocal` and `global`"
            global counter
            counter += 1
```

A declaration inside a loop also applies to its entire function scope.

```py
def count():
    counter = 0

    def count_twice():
        for i in range(2):
            nonlocal counter
            counter += 1
        # error: 16 [nonlocal-and-global] "Name `counter` is both `nonlocal` and `global`"
        global counter
```

The conflict is reported regardless of declaration order.

```py
def count():
    nonlocal counter
    # snapshot: nonlocal-and-global
    global counter
    counter += 1
```

```snapshot
error[PLE0115]: Name `counter` is both `nonlocal` and `global`
  --> src/mdtest_snippet.py:32:12
   |
32 |     global counter
   |            ^^^^^^^
```

A function with only a `global` declaration is accepted.

```py
counter = 0


def count():
    global counter
    counter += 1
```

A nested function can use `nonlocal` to change an outer local.

```py
def count():
    counter = 0

    def count_local():
        nonlocal counter
        counter += 1
```

Separate nested functions can declare the same spelling `nonlocal` and `global` without conflicting.

```py
def count():
    counter = 0

    def count_local():
        nonlocal counter
        counter += 1

    def count_global():
        global counter
        counter += 1
```
