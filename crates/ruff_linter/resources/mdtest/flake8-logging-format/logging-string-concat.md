# `logging-string-concat` (`G003`)

```toml
target-version = "py315"
lint.select = ["G001", "G002", "G003", "G004", "G010", "G101", "G201", "G202"]
lint.logger-objects = ["logging_setup.logger"]
```

## Concatenated messages

Concatenating strings to build a logging message is reported.

```py
import logging

# snapshot: logging-string-concat
logging.info("Hello" + " " + "World!")
```

```snapshot
error[G003]: Logging statement uses `+`
 --> src/mdtest_snippet.py:4:14
  |
4 | logging.info("Hello" + " " + "World!")
  |              ^^^^^^^^^^^^^^^^^^^^^^^^
```

The same check applies to `log` and directly imported logging functions.

```py
# error: 27 [logging-string-concat] "Logging statement uses `+`"
logging.log(logging.INFO, "Hello" + " " + "World!")

from logging import info, log

# error: 6 [logging-string-concat] "Logging statement uses `+`"
info("Hello" + " " + "World!")
# error: 19 [logging-string-concat] "Logging statement uses `+`"
log(logging.INFO, "Hello" + " " + "World!")

```
