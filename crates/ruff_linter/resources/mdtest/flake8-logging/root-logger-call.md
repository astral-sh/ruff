# `root-logger-call` (`LOG015`)

```toml
target-version = "py315"
lint.select = ["LOG015"]
```

## Root logger methods

Calling a logging function on the module uses the root logger. Each diagnostic names the called method, including the deprecated `warn` spelling.

```py
import logging

# snapshot: root-logger-call
logging.debug("Lorem")
# snapshot: root-logger-call
logging.info("ipsum")
# snapshot: root-logger-call
logging.warn("dolor")
# snapshot: root-logger-call
logging.warning("sit")
```

```snapshot
error[LOG015]: `debug()` call on root logger
 --> src/mdtest_snippet.py:4:1
  |
4 | logging.debug("Lorem")
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead


error[LOG015]: `info()` call on root logger
 --> src/mdtest_snippet.py:6:1
  |
6 | logging.info("ipsum")
  | ^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead


error[LOG015]: `warn()` call on root logger
 --> src/mdtest_snippet.py:8:1
  |
8 | logging.warn("dolor")
  | ^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead


error[LOG015]: `warning()` call on root logger
  --> src/mdtest_snippet.py:10:1
   |
10 | logging.warning("sit")
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead
```

The higher-severity, generic, and exception-logging methods are reported in the same way.

```py
# snapshot: root-logger-call
logging.error("amet")
# snapshot: root-logger-call
logging.critical("consectetur")
# snapshot: root-logger-call
logging.log("adipiscing")
# snapshot: root-logger-call
logging.exception("elit.")
```

```snapshot
error[LOG015]: `error()` call on root logger
  --> src/mdtest_snippet.py:12:1
   |
12 | logging.error("amet")
   | ^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead


error[LOG015]: `critical()` call on root logger
  --> src/mdtest_snippet.py:14:1
   |
14 | logging.critical("consectetur")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead


error[LOG015]: `log()` call on root logger
  --> src/mdtest_snippet.py:16:1
   |
16 | logging.log("adipiscing")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead


error[LOG015]: `exception()` call on root logger
  --> src/mdtest_snippet.py:18:1
   |
18 | logging.exception("elit.")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use own logger instead
```

Direct imports also resolve to root logger functions.

```py
from logging import (
    debug,
    info,
    warn,
    warning,
    error,
    critical,
    log,
    exception
)

# snapshot: root-logger-call
debug("Lorem")
```

```snapshot
error[LOG015]: `debug()` call on root logger
  --> src/mdtest_snippet.py:31:1
   |
31 | debug("Lorem")
   | ^^^^^^^^^^^^^^
help: Use own logger instead
```

The remaining imported functions receive the corresponding method-specific message.

```py
# error: [root-logger-call] "`info()` call on root logger"
info("ipsum")
# error: [root-logger-call] "`warn()` call on root logger"
warn("dolor")
# error: [root-logger-call] "`warning()` call on root logger"
warning("sit")
# error: [root-logger-call] "`error()` call on root logger"
error("amet")
# error: [root-logger-call] "`critical()` call on root logger"
critical("consectetur")
# error: [root-logger-call] "`log()` call on root logger"
log("adipiscing")
# error: [root-logger-call] "`exception()` call on root logger"
exception("elit.")
```

Methods on an explicitly obtained logger are accepted.

```py
logger = logging.getLogger("")

logger.debug("Lorem")
logger.info("ipsum")
logger.warn("dolor")
logger.warning("sit")
logger.error("amet")
logger.critical("consectetur")
logger.log("adipiscing")
logger.exception("elit.")
```

Rebinding the module name to a logger makes the subsequent calls acceptable too.

```py
logging = logging.getLogger("")

logging.debug("Lorem")
logging.info("ipsum")
logging.warn("dolor")
logging.warning("sit")
logging.error("amet")
logging.critical("consectetur")
logging.log("adipiscing")
logging.exception("elit.")

```
