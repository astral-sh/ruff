# `bare-except` (`E722`)

```toml
target-version = "py315"
lint.select = ["E722"]
```

## Bare exception handlers

A bare `except` catches every exception, including `KeyboardInterrupt` and `SystemExit`. Ruff reports both a standalone bare handler and a fallback after a typed handler.

```py
try:
    pass
# snapshot: bare-except
except:
    pass
```

```snapshot
error[E722]: Do not use bare `except`
 --> src/mdtest_snippet.py:4:1
  |
4 | except:
  | ^^^^^^
```

```py
try:
    pass
except Exception:
    pass
# error: 1 [bare-except] "Do not use bare `except`"
except:
    pass

try:
    pass
# error: 1 [bare-except] "Do not use bare `except`"
except:
    pass
```

## Accepted source

An `except` inside a string is not a handler. Typed handlers and unrelated comparisons are accepted.

```py
fake_code = """"
try:
    do_something()
except:
    pass
"""
try:
    pass
except Exception:
    pass
from . import compute_type

if compute_type(foo) == 5:
    pass
```
