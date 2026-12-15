# `too-many-statements-in-try-clause` (`PLW0717`)

```toml
[lint]
preview = true
select = ["PLW0717"]
```

## Diagnostic range

Avoid marking the entire `try` statement:

```py
# snapshot: too-many-statements-in-try-clause
try:
    call1()
    call2()
    call3()
    call4()
    call5()
    call6()
except:
    ...
```

```snapshot
error[PLW0717]: Try clause contains too many statements (6 > 5)
 --> src/mdtest_snippet.py:2:1
  |
2 | try:
  | ^^^
```

## Context managers

Avoid emitting a diagnostic when the `try` statement is being used like a context manager, i.e. it
catches no exceptions and just ensures that some kind of cleanup is run in a `finally` clause:

```py
try:
    call1()
    call2()
    call3()
    call4()
    call5()
    call6()
finally:
    cleanup()
```

## Try-body limit

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLW0717"]
```

Only statements in the `try` body count toward the limit; larger exception handlers and `finally` blocks are accepted.

```py
try:  # OK
    print()
except Exception:
    raise


try:  # OK
    print()
    print()
    print()
    print()
    print()
except Exception:
    raise

try:  # OK
    print()
except Exception:
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    raise

try:  # OK
    print()
finally:
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()

try:  # OK
    print()
except Exception:
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    raise
finally:
    print()
    print()
    print()
    print()
    print()
    print()
    print()
    print()
```

A `try` body with six statements exceeds the default limit.

```py
# snapshot: too-many-statements-in-try-clause
try:  # Too many try statements (6/5)
    print()
    print()
    print()
    print()
    print()
    print()
except Exception:
    raise
```

```snapshot
error[PLW0717]: Try clause contains too many statements (6 > 5)
  --> src/mdtest_snippet.py:63:1
   |
63 | try:  # Too many try statements (6/5)
   | ^^^
```
