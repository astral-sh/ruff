# `jump-statement-in-finally` (`B012`)

```toml
target-version = "py315"
lint.select = ["B012"]
```

## Returns in finally blocks

A return from a `finally` block can silence an exception raised in the corresponding `try`. The
check also follows nested branches and nested `try` statements.

```py
def a():
    try:
        pass
    finally:
        return  # snapshot: jump-statement-in-finally


def b():
    try:
        pass
    finally:
        if 1 + 0 == 2 - 1:
            return  # error: [jump-statement-in-finally] "`return` inside `finally` blocks cause exceptions to be silenced"


def c():
    try:
        pass
    finally:
        try:
            return  # error: [jump-statement-in-finally] "`return` inside `finally` blocks cause exceptions to be silenced"
        except Exception:
            pass


def d():
    try:
        try:
            pass
        finally:
            return  # error: [jump-statement-in-finally] "`return` inside `finally` blocks cause exceptions to be silenced"
    finally:
        pass
```

```snapshot
error[B012]: `return` inside `finally` blocks cause exceptions to be silenced
 --> src/mdtest_snippet.py:5:9
  |
5 |         return  # snapshot: jump-statement-in-finally
  |         ^^^^^^
```

## Nested function scopes

A return in an inner function’s own `finally` is reported. Merely defining a function inside
another `finally` does not make its ordinary return a jump out of that block.

```py
def e():
    if 1 == 2 - 1:
        try:

            def f():
                try:
                    pass
                finally:
                    return  # snapshot: jump-statement-in-finally

        finally:
            pass


def g():
    try:
        pass
    finally:

        def h():
            return  # no warning

        e()
```

```snapshot
error[B012]: `return` inside `finally` blocks cause exceptions to be silenced
 --> src/mdtest_snippet.py:9:21
  |
9 |                     return  # snapshot: jump-statement-in-finally
  |                     ^^^^^^
```

## Loop jumps

A `break` or `continue` that leaves a `finally` block can suppress an exception. The corresponding
jumps in separately defined inner functions are not reported.

```py
def i():
    while True:
        try:
            pass
        finally:
            break  # snapshot: jump-statement-in-finally

            def j():
                while True:
                    break  # no warning


def h():
    while True:
        try:
            pass
        finally:
            continue  # snapshot: jump-statement-in-finally

            def j():
                while True:
                    continue  # no warning
```

```snapshot
error[B012]: `break` inside `finally` blocks cause exceptions to be silenced
 --> src/mdtest_snippet.py:6:13
  |
6 |             break  # snapshot: jump-statement-in-finally
  |             ^^^^^


error[B012]: `continue` inside `finally` blocks cause exceptions to be silenced
  --> src/mdtest_snippet.py:18:13
   |
18 |             continue  # snapshot: jump-statement-in-finally
   |             ^^^^^^^^
```

A loop created inside `finally` can break or continue normally. A return still exits the enclosing
function.

```py
def k():
    try:
        pass
    finally:
        while True:
            break  # no warning
        while True:
            continue  # no warning
        while True:
            return  # error: [jump-statement-in-finally] "`return` inside `finally` blocks cause exceptions to be silenced"
```

## Module-level loops and match statements

The same check applies to `finally` in module-level loops and to a jump nested in a `match` arm. A
match arm without a jump is not reported.

```py
while True:
    try:
        pass
    finally:
        continue  # error: [jump-statement-in-finally] "`continue` inside `finally` blocks cause exceptions to be silenced"

while True:
    try:
        pass
    finally:
        break  # error: [jump-statement-in-finally] "`break` inside `finally` blocks cause exceptions to be silenced"


while True:
    try:
        pass
    finally:
        match *0, 1, *2:
            case (0,):
                y = 0
            case 0, *x:
                break  # snapshot: jump-statement-in-finally


while True:
    try:
        pass
    finally:
        match *0, 1, *2:
            case (0,):
                y = 0
            case 0, *x:
                pass  # no warning
```

```snapshot
error[B012]: `break` inside `finally` blocks cause exceptions to be silenced
  --> src/mdtest_snippet.py:22:17
   |
22 |                 break  # snapshot: jump-statement-in-finally
   |                 ^^^^^
```

## Other branches

Returns in an `else` branch, an exception handler or a loop’s `else` still leave `finally`. An
ordinary return outside `finally` does not.

```py
def regression_if_else(condition):
    try:
        pass
    finally:
        if condition:
            pass
        else:
            return 1  # snapshot: jump-statement-in-finally


def regression_except():
    try:
        pass
    finally:
        try:
            pass
        except ValueError:
            return 2  # error: [jump-statement-in-finally] "`return` inside `finally` blocks cause exceptions to be silenced"


def regression_no_warning():
    if True:
        return 3  # no warning


def regression_loop_else():
    try:
        pass
    finally:
        for item in []:
            pass
        else:
            return 6  # error: [jump-statement-in-finally] "`return` inside `finally` blocks cause exceptions to be silenced"
```

```snapshot
error[B012]: `return` inside `finally` blocks cause exceptions to be silenced
 --> src/mdtest_snippet.py:8:13
  |
8 |             return 1  # snapshot: jump-statement-in-finally
  |             ^^^^^^^^
```
