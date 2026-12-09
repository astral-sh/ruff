# `implicit-return-value` (`RET502`)

```toml
target-version = "py315"
lint.select = ["RET502"]
```

## Return paths

When a function can return a value, a bare `return` has a safe fix that makes `None` explicit.

```py
def x(y):
    if not y:
        return  # snapshot: implicit-return-value
    return 1
```

```snapshot
error[RET502]: Do not implicitly `return None` in function able to return non-`None` value
 --> src/mdtest_snippet.py:3:9
  |
3 |         return  # snapshot: implicit-return-value
  |         ^^^^^^
help: Add explicit `None` return value
  |
2 |     if not y:
  -         return  # snapshot: implicit-return-value
3 +         return None  # snapshot: implicit-return-value
4 |     return 1
  |
```

Functions that only return implicitly or explicitly without a value are accepted.

```py
def x(y):
    if not y:
        return
    return

def x(y):
    if y:
        return
    print()
```

Returning values in every branch is accepted, including loop, exception-handler, and `finally` branches.

```py
def x(y):
    if not y:
        return 1
    return 2

def x(y):
    for i in range(10):
        if i > 100:
            return i
    else:
        return 1

def x(y):
    try:
        return 1
    except:
        return 2

def x(y):
    try:
        return 1
    finally:
        return 2
```

Returns in nested functions are considered separately from returns in the enclosing function.

```py
def x(y):
    if not y:
        return 1

    def inner():
        return

    return 2

def x(y):
    if not y:
        return

    def inner():
        return 1

```
