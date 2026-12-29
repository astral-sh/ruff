# `logging-error-with-exc-info` (`G201`)

```toml
target-version = "py315"
lint.select = ["G001", "G002", "G003", "G004", "G010", "G101", "G201", "G202"]
lint.logger-objects = ["logging_setup.logger"]
```

## Error calls in handlers

Inside a handler, `logging.error` with `exc_info=True` can use `logging.exception` instead.

```py
import logging
import sys

try:
    pass
except:
    # snapshot: logging-error-with-exc-info
    logging.error("Hello World", exc_info=True)
```

```snapshot
error[G201]: Logging `.exception(...)` should be used instead of `.error(..., exc_info=True)`
 --> src/mdtest_snippet.py:8:13
  |
8 |     logging.error("Hello World", exc_info=True)
  |             ^^^^^
```

Explicit `sys.exc_info()` is recognized too.

```py
try:
    pass
except:
    # error: 13 [logging-error-with-exc-info] "Logging `.exception(...)` should be used instead of `.error(..., exc_info=True)`"
    logging.error("Hello World", exc_info=sys.exc_info())
```

Falsy exception information and calls outside a handler are accepted.

```py
try:
    pass
except:
    logging.error("Hello World", exc_info=False)

logging.error("Hello World", exc_info=sys.exc_info())
```

A directly imported `error` function is checked too.

```py
from logging import error
try:
    pass
except:
    # snapshot: logging-error-with-exc-info
    error("Hello World", exc_info=True)
```

```snapshot
error[G201]: Logging `.exception(...)` should be used instead of `.error(..., exc_info=True)`
  --> src/mdtest_snippet.py:25:5
   |
25 |     error("Hello World", exc_info=True)
   |     ^^^^^
```

The imported form also recognizes `sys.exc_info()`.

```py
try:
    pass
except:
    # error: 5 [logging-error-with-exc-info] "Logging `.exception(...)` should be used instead of `.error(..., exc_info=True)`"
    error("Hello World", exc_info=sys.exc_info())
```

Falsy exception information and calls outside the handler remain accepted.

```py
try:
    pass
except:
    error("Hello World", exc_info=False)

error("Hello World", exc_info=sys.exc_info())


```

## Other error methods

An argument parser’s `error` method is unrelated to logging, even when its argument is an f-string.

```py
import argparse
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("target_dir", type=Path)
args = parser.parse_args()
parser.error(f"Target directory {args.target_dir} does not exist")

```
