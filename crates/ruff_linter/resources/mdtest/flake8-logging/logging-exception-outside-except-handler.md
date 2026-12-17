# `logging-exception-outside-except-handler` (`LOG004`)

```toml
target-version = "py315"
lint.select = ["LOG004"]
```

## Exception calls outside handlers

These examples are adapted from [flake8-logging’s tests](https://github.com/adamchainz/flake8-logging/blob/dbe88e7/tests/test_flake8_logging.py).

A call to `logging.exception` written outside an exception handler is reported and offered an unsafe replacement with `.error()`.

```py
from logging import exception as exc
import logging

logger = logging.getLogger(__name__)

# snapshot: logging-exception-outside-except-handler
logging.exception("")
```

```snapshot
error[LOG004]: `.exception()` call outside exception handlers
 --> src/mdtest_snippet.py:7:1
  |
7 | logging.exception("")
  | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.error()`
  |
6 | # snapshot: logging-exception-outside-except-handler
  - logging.exception("")
7 + logging.error("")
8 | # snapshot: logging-exception-outside-except-handler
  |
note: This is an unsafe fix and may change runtime behavior
```

The logger method has the same unsafe replacement with `.error()`.

```py
# snapshot: logging-exception-outside-except-handler
logger.exception("")
```

```snapshot
error[LOG004]: `.exception()` call outside exception handlers
 --> src/mdtest_snippet.py:9:1
  |
9 | logger.exception("")
  | ^^^^^^^^^^^^^^^^^^^^
help: Replace with `.error()`
   |
8  | # snapshot: logging-exception-outside-except-handler
   - logger.exception("")
9  + logger.error("")
10 | # snapshot: logging-exception-outside-except-handler
   |
note: This is an unsafe fix and may change runtime behavior
```

An imported alias is reported without a fix.

```py
# snapshot: logging-exception-outside-except-handler
exc("")
```

```snapshot
error[LOG004]: `.exception()` call outside exception handlers
  --> src/mdtest_snippet.py:11:1
   |
11 | exc("")
   | ^^^^^^^
help: Replace with `.error()`
```

The check also applies inside a function defined outside a handler.

```py
def _():
    # error: 5 [logging-exception-outside-except-handler] "`.exception()` call outside exception handlers"
    logging.exception("")
    # error: 5 [logging-exception-outside-except-handler] "`.exception()` call outside exception handlers"
    logger.exception("")
    # error: 5 [logging-exception-outside-except-handler] "`.exception()` call outside exception handlers"
    exc("")
```

Calls inside exception handlers are accepted.

```py
try:
    ...
except ...:
    logging.exception("")
    logger.exception("")
    exc("")
```

Calls inside a function defined in a handler are accepted. The function may be called within that handler.

```py
try:
    ...
except ...:
    def _():
        logging.exception("")
        logger.exception("")
        exc("")

try:
    ...
except ...:
    def on_failure():
        logging.exception("closure called within except")
    on_failure()
```

Handlers nested inside a function are accepted too.

```py
def _():
    try:
        ...
    except ...:
        logging.exception("")
        logger.exception("")
        exc("")

```

## Assignment-expression binding

A logger bound by an assignment expression is recognized and fixed unsafely.

```py
_ = (logger := __import__("somewhere").logger)

# snapshot: logging-exception-outside-except-handler
logger.exception("")

```

```snapshot
error[LOG004]: `.exception()` call outside exception handlers
 --> src/mdtest_snippet.py:4:1
  |
4 | logger.exception("")
  | ^^^^^^^^^^^^^^^^^^^^
help: Replace with `.error()`
  |
3 | # snapshot: logging-exception-outside-except-handler
  - logger.exception("")
4 + logger.error("")
  |
note: This is an unsafe fix and may change runtime behavior
```
