# `logging-warn` (`G010`)

```toml
target-version = "py315"
lint.select = ["G001", "G002", "G003", "G004", "G010", "G101", "G201", "G202"]
lint.logger-objects = ["logging_setup.logger"]
```

## Warning calls

The deprecated `logging.warn` call has a safe fix to `warning`.

```py
import logging
from distutils import log

from logging_setup import logger

# snapshot: logging-warn
logging.warn("Hello World!")
```

```snapshot
error[G010]: Logging statement uses `warn` instead of `warning`
 --> src/mdtest_snippet.py:7:9
  |
7 | logging.warn("Hello World!")
  |         ^^^^
help: Convert to `warning`
  |
6 | # snapshot: logging-warn
  - logging.warn("Hello World!")
7 + logging.warning("Hello World!")
8 | log.warn("Hello world!")  # This shouldn't be considered as a logger candidate
  |
```

An unrelated `distutils.log` is not a recognized logger, while the explicitly configured logger is
fixed.

```py
log.warn("Hello world!")  # This shouldn't be considered as a logger candidate
# snapshot: logging-warn
logger.warn("Hello world!")
```

```snapshot
error[G010]: Logging statement uses `warn` instead of `warning`
  --> src/mdtest_snippet.py:10:8
   |
10 | logger.warn("Hello world!")
   |        ^^^^
help: Convert to `warning`
   |
9  | # snapshot: logging-warn
   - logger.warn("Hello world!")
10 + logger.warning("Hello world!")
11 | # fmt: off
   |
```

Whitespace around the attribute separator is preserved by the fix.

```py
# fmt: off
# snapshot: logging-warn
logging . warn("Hello World!")
# fmt: on
```

```snapshot
error[G010]: Logging statement uses `warn` instead of `warning`
  --> src/mdtest_snippet.py:13:11
   |
13 | logging . warn("Hello World!")
   |           ^^^^
help: Convert to `warning`
   |
12 | # snapshot: logging-warn
   - logging . warn("Hello World!")
13 + logging . warning("Hello World!")
14 | # fmt: on
   |
```

A directly imported `warn` has the same safe replacement. The supported `warning` and `exception`
calls are accepted.

```py
from logging import warn, warning, exception

# snapshot: logging-warn
warn("foo")
warning("foo")
exception("foo")
```

```snapshot
error[G010]: Logging statement uses `warn` instead of `warning`
  --> src/mdtest_snippet.py:18:1
   |
18 | warn("foo")
   | ^^^^
help: Convert to `warning`
   |
17 | # snapshot: logging-warn
   - warn("foo")
18 | warning("foo")
19 + warning("foo")
20 | exception("foo")
   |
```

## Other warning functions

The unrelated `warnings.warn` function is accepted.

```py
import warnings

warnings.warn("Hello World!")
```
