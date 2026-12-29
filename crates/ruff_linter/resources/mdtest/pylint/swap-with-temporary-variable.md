# `swap-with-temporary-variable` (`PLR1712`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR1712"]
```

## Temporary swap variables

A temporary variable used only to swap two values can be replaced safely with tuple assignment.

```py
# safe fix
def foo(x: int, y: int):
    # snapshot: swap-with-temporary-variable
    temp: int = x
    x = y
    y = temp
```

```snapshot
error[PLR1712]: Unnecessary temporary variable
 --> src/mdtest_snippet.py:4:5
  |
4 | /     temp: int = x
5 | |     x = y
6 | |     y = temp
  | |____________^
help: Use `x, y = y, x` instead
  |
3 |     # snapshot: swap-with-temporary-variable
  -     temp: int = x
  -     x = y
  -     y = temp
4 +     x, y = y, x
5 | # safe fix inside an if condition
  |
```

The same safe fix works inside a conditional.

```py
# safe fix inside an if condition
def foo(x: int, y: int):
    if x > 5:
        # snapshot: swap-with-temporary-variable
        temp: int = x
        x = y
        y = temp
```

```snapshot
error[PLR1712]: Unnecessary temporary variable
  --> src/mdtest_snippet.py:11:9
   |
11 | /         temp: int = x
12 | |         x = y
13 | |         y = temp
   | |________________^
help: Use `x, y = y, x` instead
   |
10 |         # snapshot: swap-with-temporary-variable
   -         temp: int = x
   -         x = y
   -         y = temp
11 +         x, y = y, x
12 | # unsafe fix because the swap statements contain a comment
   |
```

A comment inside the replaced statements makes the fix unsafe.

```py
# unsafe fix because the swap statements contain a comment
def bar(x: int, y: int):
    # snapshot: swap-with-temporary-variable
    temp: int = x  # comment
    x = y
    y = temp
```

```snapshot
error[PLR1712]: Unnecessary temporary variable
  --> src/mdtest_snippet.py:17:5
   |
17 | /     temp: int = x  # comment
18 | |     x = y
19 | |     y = temp
   | |____________^
help: Use `x, y = y, x` instead
   |
16 |     # snapshot: swap-with-temporary-variable
   -     temp: int = x  # comment
   -     x = y
   -     y = temp
17 +     x, y = y, x
18 | # not a swap statement
   |
note: This is an unsafe fix and may change runtime behavior
```

Assignments that do not swap values, or temporary variables used elsewhere or stored globally, are accepted.

```py
# not a swap statement
def baz(x: int, y: int):
    temp = x
    x = y
    y = x


# not a simple swap statement because temp variable is re-used later
def foobar(x: int, y: int):
    temp = x
    x = y
    y = temp

    # use temp variable again,
    # so its declaration can't be removed
    z = temp


# not a simple swap statement because the temp variable is global
swap_var = 0


def quux(x: int, y: int):
    global swap_var
    swap_var = x
    x = y
    y = swap_var


# temp is read somewhere else in the code, so this is not a simple swap statement and hence ignored
def foo(x, y):
    temp = []

    def bar():
        print(temp)

    temp = x
    x = y
    y = temp
    bar()
```

## Module scope with annotation rules

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR1712", "ANN001"]
```

The swap fix remains available at module scope when annotation rules are also enabled.

```py
"""
Test that PLR1712 fires in the module-global scope.
"""

x, y = 1, 2
# snapshot: swap-with-temporary-variable
temp = x  # PLR1712
x = y
y = temp
```

```snapshot
error[PLR1712]: Unnecessary temporary variable
 --> src/mdtest_snippet.py:7:1
  |
7 | / temp = x  # PLR1712
8 | | x = y
9 | | y = temp
  | |________^
help: Use `x, y = y, x` instead
  |
6 | # snapshot: swap-with-temporary-variable
  - temp = x  # PLR1712
  - x = y
  - y = temp
7 + x, y = y, x
  |
note: This is an unsafe fix and may change runtime behavior
```
