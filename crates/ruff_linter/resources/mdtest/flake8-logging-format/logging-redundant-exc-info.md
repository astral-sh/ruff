# `logging-redundant-exc-info` (`G202`)

```toml
target-version = "py315"
lint.select = ["G001", "G002", "G003", "G004", "G010", "G101", "G201", "G202"]
lint.logger-objects = ["logging_setup.logger"]
```

## Exception calls in handlers

Inside a handler, `logging.exception` already includes exception information, so an explicit
`exc_info=True` is redundant.

```py
import logging
import sys

try:
    pass
except:
    # snapshot: logging-redundant-exc-info
    logging.exception("Hello World", exc_info=True)
```

```snapshot
error[G202]: Logging statement has redundant `exc_info`
 --> src/mdtest_snippet.py:8:38
  |
8 |     logging.exception("Hello World", exc_info=True)
  |                                      ^^^^^^^^^^^^^
```

Passing `sys.exc_info()` explicitly is redundant as well.

```py
try:
    pass
except:
    # snapshot: logging-redundant-exc-info
    logging.exception("Hello World", exc_info=sys.exc_info())
```

```snapshot
error[G202]: Logging statement has redundant `exc_info`
  --> src/mdtest_snippet.py:13:38
   |
13 |     logging.exception("Hello World", exc_info=sys.exc_info())
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^
```

Falsy exception information and calls outside the handler are accepted.

```py
try:
    pass
except:
    logging.exception("Hello World", exc_info=False)

logging.exception("Hello World", exc_info=True)
```

The same distinction applies to a directly imported `exception` function.

```py
from logging import exception
try:
    pass
except:
    # error: 30 [logging-redundant-exc-info] "Logging statement has redundant `exc_info`"
    exception("Hello World", exc_info=True)

try:
    pass
except:
    # error: 30 [logging-redundant-exc-info] "Logging statement has redundant `exc_info`"
    exception("Hello World", exc_info=sys.exc_info())

try:
    pass
except:
    exception("Hello World", exc_info=False)

exception("Hello World", exc_info=True)

```
