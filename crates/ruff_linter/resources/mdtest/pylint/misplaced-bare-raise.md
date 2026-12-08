# `misplaced-bare-raise` (`PLE0704`)

```toml
target-version = "py315"
lint.select = ["PLE0704"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Raising the active exception

A bare `raise` can reraise the current exception from a handler, including within a nested
conditional.

```py
try:
    pass
except Exception:
    raise

try:
    pass
except Exception:
    if True:
        raise
```

A `finally` block nested inside the handler is still in that handler.

```py
try:
    raise Exception
except Exception:
    try:
        raise Exception
    finally:
        raise
```

Ruff also permits a bare `raise` in a context manager’s `__exit__` method.

```py
class ContextManager:
    def __enter__(self):
        return self

    def __exit__(self, *args):
        raise
```

A bare `raise` in a `try` body is outside the handler and is reported at module or function scope.

```py
try:
    # snapshot: misplaced-bare-raise
    raise
except Exception:
    pass


def f():
    try:
        # error: 9 [misplaced-bare-raise] "Bare `raise` statement is not inside an exception handler"
        raise
    except Exception:
        pass
```

```snapshot
error[PLE0704]: Bare `raise` statement is not inside an exception handler
  --> src/mdtest_snippet.py:26:5
   |
26 |     raise
   |     ^^^^^
```

Ruff reports bare raises in ordinary or nested functions when no enclosing handler appears in that
function.

```py
def g():
    # error: 5 [misplaced-bare-raise] "Bare `raise` statement is not inside an exception handler"
    raise


def h():
    try:
        if True:

            def i():
                # snapshot: misplaced-bare-raise
                raise
    except Exception:
        pass
    # error: 5 [misplaced-bare-raise] "Bare `raise` statement is not inside an exception handler"
    raise
```

```snapshot
error[PLE0704]: Bare `raise` statement is not inside an exception handler
  --> src/mdtest_snippet.py:48:17
   |
48 |                 raise
   |                 ^^^^^
```

The same issue is reported at module scope.

```py
# snapshot: misplaced-bare-raise
raise
```

```snapshot
error[PLE0704]: Bare `raise` statement is not inside an exception handler
  --> src/mdtest_snippet.py:54:1
   |
54 | raise
   | ^^^^^
```

Ruff also reports a bare raise in a function or class definition nested inside a handler; it tracks
the lexical scope of that definition separately.

```py
try:
    pass
except:

    def i():
        # snapshot: misplaced-bare-raise
        raise


try:
    pass
except:

    class C:
        # error: 9 [misplaced-bare-raise] "Bare `raise` statement is not inside an exception handler"
        raise
```

```snapshot
error[PLE0704]: Bare `raise` statement is not inside an exception handler
  --> src/mdtest_snippet.py:61:9
   |
61 |         raise
   |         ^^^^^
```

A `finally` attached to a `try`/`except` statement is outside the handler.

```py
try:
    pass
except:
    pass
finally:
    # error: 5 [misplaced-bare-raise] "Bare `raise` statement is not inside an exception handler"
    raise
```
