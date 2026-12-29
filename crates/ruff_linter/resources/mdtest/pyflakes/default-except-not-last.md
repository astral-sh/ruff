# `default-except-not-last` (`F707`)

```toml
target-version = "py315"
lint.select = ["F707"]
```

## Bare exception handlers

A bare `except` must be the last exception handler.

```py
try:
    pass
except:  # snapshot: default-except-not-last
    pass
except ValueError:
    pass
```

```snapshot
error[F707]: An `except` block as not the last exception handler
 --> src/mdtest_snippet.py:3:1
  |
3 | except:  # snapshot: default-except-not-last
  | ^^^^^^
```

A `finally` clause does not change the ordering of exception handlers.

```py
try:
    pass
except:  # error: [default-except-not-last] "An `except` block as not the last exception handler"
    pass
except ValueError:
    pass
finally:
    pass
```

An `else` clause does not change it either.

```py
try:
    pass
except:  # error: [default-except-not-last] "An `except` block as not the last exception handler"
    pass
except ValueError:
    pass
else:
    pass
```

A lone bare handler is accepted.

```py
try:
    pass
except:
    pass
```

A bare handler after a typed handler is also accepted.

```py
try:
    pass
except ValueError:
    pass
except:
    pass
```

A typed handler does not require a bare handler.

```py
try:
    pass
except ValueError:
    pass
```

A `try`/`finally` without exception handlers is outside this check.

```py
try:
    pass
finally:
    pass
```
