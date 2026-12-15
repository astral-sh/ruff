# `logging-exc-info-outside-except-handler` (`LOG014`)

```toml
target-version = "py315"
lint.select = ["LOG014"]
```

## Exception information outside handlers

These examples are adapted from [flake8-logging’s tests](https://github.com/adamchainz/flake8-logging/blob/dbe88e7/tests/test_flake8_logging.py).

A truthy literal `exc_info` outside a handler has an unsafe fix removing the keyword argument.

```py
import logging

logger = logging.getLogger(__name__)

# snapshot: logging-exc-info-outside-except-handler
logging.info("", exc_info=True)
```

```snapshot
error[LOG014]: `exc_info=` outside exception handlers
 --> src/mdtest_snippet.py:6:18
  |
6 | logging.info("", exc_info=True)
  |                  ^^^^^^^^^^^^^
help: Remove `exc_info=`
  |
5 | # snapshot: logging-exc-info-outside-except-handler
  - logging.info("", exc_info=True)
6 + logging.info("")
7 | # snapshot: logging-exc-info-outside-except-handler
  |
note: This is an unsafe fix and may change runtime behavior
```

The same unsafe removal applies to a logger method.

```py
# snapshot: logging-exc-info-outside-except-handler
logger.info("", exc_info=True)
```

```snapshot
error[LOG014]: `exc_info=` outside exception handlers
 --> src/mdtest_snippet.py:8:17
  |
8 | logger.info("", exc_info=True)
  |                 ^^^^^^^^^^^^^
help: Remove `exc_info=`
  |
7 | # snapshot: logging-exc-info-outside-except-handler
  - logger.info("", exc_info=True)
8 + logger.info("")
9 | # snapshot: logging-exc-info-outside-except-handler
  |
note: This is an unsafe fix and may change runtime behavior
```

A truthy integer is reported too.

```py
# snapshot: logging-exc-info-outside-except-handler
logging.info("", exc_info=1)
# error: 17 [logging-exc-info-outside-except-handler] "`exc_info=` outside exception handlers"
logger.info("", exc_info=1)
```

```snapshot
error[LOG014]: `exc_info=` outside exception handlers
  --> src/mdtest_snippet.py:10:18
   |
10 | logging.info("", exc_info=1)
   |                  ^^^^^^^^^^
help: Remove `exc_info=`
   |
9  | # snapshot: logging-exc-info-outside-except-handler
   - logging.info("", exc_info=1)
10 + logging.info("")
11 | # error: 17 [logging-exc-info-outside-except-handler] "`exc_info=` outside exception handlers"
   |
note: This is an unsafe fix and may change runtime behavior
```

A function defined outside a handler is also checked.

```py
def _():
    # error: 22 [logging-exc-info-outside-except-handler] "`exc_info=` outside exception handlers"
    logging.info("", exc_info=True)
    # error: 21 [logging-exc-info-outside-except-handler] "`exc_info=` outside exception handlers"
    logger.info("", exc_info=True)
```

The check also permits a function defined inside a handler.

```py
try:
    ...
except ...:
    def _():
        logging.info("", exc_info=True)
        logger.info("", exc_info=True)
```

An explicit exception instance, exception tuple, unknown value, or falsy value is accepted.

```py
logging.info("", exc_info=ValueError())
logger.info("", exc_info=ValueError())

logging.info("", exc_info=(exc_type, exc_value, exc_traceback))
logger.info("", exc_info=(exc_type, exc_value, exc_traceback))

logging.info("", exc_info=a)
logger.info("", exc_info=a)

logging.info("", exc_info=False)
logger.info("", exc_info=False)
```

Calls inside exception handlers, including handlers within functions, are accepted.

```py
try:
    ...
except ...:
    logging.info("", exc_info=True)
    logger.info("", exc_info=True)

def _():
    try:
        ...
    except ...:
        logging.info("", exc_info=True)
        logger.info("", exc_info=True)
```

An unrecognized method is outside this check.

```py
some_variable_that_ends_with_logger.not_a_recognized_method("", exc_info=True)

```

## Assignment-expression binding

A logger bound by an assignment expression is also recognized and fixed unsafely.

```py
_ = (logger := __import__("somewhere").logger)

# snapshot: logging-exc-info-outside-except-handler
logger.info("", exc_info=True)

```

```snapshot
error[LOG014]: `exc_info=` outside exception handlers
 --> src/mdtest_snippet.py:4:17
  |
4 | logger.info("", exc_info=True)
  |                 ^^^^^^^^^^^^^
help: Remove `exc_info=`
  |
3 | # snapshot: logging-exc-info-outside-except-handler
  - logger.info("", exc_info=True)
4 + logger.info("")
  |
note: This is an unsafe fix and may change runtime behavior
```
