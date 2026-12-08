# `logging-error-instead-of-exception` (`TRY400`)

```toml
target-version = "py315"
lint.select = ["TRY400"]
```

## Qualified calls

Inside a handler, `logging.error` has a safe fix to `logging.exception`, including from a nested conditional.

```py
def bad():
    import logging

    try:
        a = 1
    except Exception:
        # snapshot: logging-error-instead-of-exception
        logging.error("Context message here")

        if True:
            # error: 13 [logging-error-instead-of-exception] "Use `logging.exception` instead of `logging.error`"
            logging.error("Context message here")
```

```snapshot
error[TRY400]: Use `logging.exception` instead of `logging.error`
 --> src/mdtest_snippet.py:8:9
  |
8 |         logging.error("Context message here")
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `exception`
  |
7 |         # snapshot: logging-error-instead-of-exception
  -         logging.error("Context message here")
8 +         logging.exception("Context message here")
9 |
  |
```

A logger obtained from `getLogger` has an unsafe fix because its method behavior may differ.

```py
def bad():
    import logging

    logger = logging.getLogger(__name__)

    try:
        a = 1
    except Exception:
        # snapshot: logging-error-instead-of-exception
        logger.error("Context message here")

        if True:
            # error: 13 [logging-error-instead-of-exception] "Use `logging.exception` instead of `logging.error`"
            logger.error("Context message here")
```

```snapshot
error[TRY400]: Use `logging.exception` instead of `logging.error`
  --> src/mdtest_snippet.py:22:9
   |
22 |         logger.error("Context message here")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `exception`
   |
21 |         # snapshot: logging-error-instead-of-exception
   -         logger.error("Context message here")
22 +         logger.exception("Context message here")
23 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Unknown logger-like objects and chained attributes are also fixed unsafely.

```py
def bad():
    try:
        a = 1
    except Exception:
        # snapshot: logging-error-instead-of-exception
        log.error("Context message here")

        if True:
            # error: 13 [logging-error-instead-of-exception] "Use `logging.exception` instead of `logging.error`"
            log.error("Context message here")

def bad():
    try:
        a = 1
    except Exception:
        # snapshot: logging-error-instead-of-exception
        self.logger.error("Context message here")

        if True:
            # error: 13 [logging-error-instead-of-exception] "Use `logging.exception` instead of `logging.error`"
            self.logger.error("Context message here")

```

```snapshot
error[TRY400]: Use `logging.exception` instead of `logging.error`
  --> src/mdtest_snippet.py:32:9
   |
32 |         log.error("Context message here")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `exception`
   |
31 |         # snapshot: logging-error-instead-of-exception
   -         log.error("Context message here")
32 +         log.exception("Context message here")
33 |
   |
note: This is an unsafe fix and may change runtime behavior


error[TRY400]: Use `logging.exception` instead of `logging.error`
  --> src/mdtest_snippet.py:43:9
   |
43 |         self.logger.error("Context message here")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `exception`
   |
42 |         # snapshot: logging-error-instead-of-exception
   -         self.logger.error("Context message here")
43 +         self.logger.exception("Context message here")
44 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Existing exception details

Calls already using `.exception` are accepted.

```py
def good():
    import logging

    logger = logging.getLogger(__name__)

    try:
        a = 1
    except Exception:
        logger.exception("Context message here")

def good():
    try:
        a = 1
    except Exception:
        foo.exception("Context message here")
```

An `error` call that explicitly supplies `exc_info` already includes exception details.

```py
def fine():
    import logging

    logger = logging.getLogger(__name__)

    try:
        a = 1
    except Exception:
        logger.error("Context message here", exc_info=True)

def fine():
    import logging
    import sys

    logger = logging.getLogger(__name__)

    try:
        a = 1
    except Exception:
        logger.error("Context message here", exc_info=sys.exc_info())

```

## Imported functions

An imported `logging.error` can be replaced safely with the imported `exception` function.

```py
def bad():
    from logging import error, exception

    try:
        a = 1
    except Exception:
        # snapshot: logging-error-instead-of-exception
        error("Context message here")

        if True:
            # error: 13 [logging-error-instead-of-exception] "Use `logging.exception` instead of `logging.error`"
            error("Context message here")
```

```snapshot
error[TRY400]: Use `logging.exception` instead of `logging.error`
 --> src/mdtest_snippet.py:8:9
  |
8 |         error("Context message here")
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `exception`
  |
7 |         # snapshot: logging-error-instead-of-exception
  -         error("Context message here")
8 +         exception("Context message here")
9 |
  |
```

Imported `exception` and `error` with explicit `exc_info` are accepted.

```py
def good():
    from logging import error, exception

    try:
        a = 1
    except Exception:
        exception("Context message here")

def fine():
    from logging import error, exception

    try:
        a = 1
    except Exception:
        error("Context message here", exc_info=True)

def fine():
    from logging import error, exception
    import sys

    try:
        a = 1
    except Exception:
        error("Context message here", exc_info=sys.exc_info())

```

## Nested handlers

The imported-function fix remains safe in a nested exception handler.

```py
def nested():
    from logging import error, exception

    try:
        a = 1
    except Exception:
        try:
            b = 2
        except Exception:
            # snapshot: logging-error-instead-of-exception
            error("Context message here")

```

```snapshot
error[TRY400]: Use `logging.exception` instead of `logging.error`
  --> src/mdtest_snippet.py:11:13
   |
11 |             error("Context message here")
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `exception`
   |
10 |             # snapshot: logging-error-instead-of-exception
   -             error("Context message here")
11 +             exception("Context message here")
   |
```
