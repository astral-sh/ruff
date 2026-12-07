# `logging-exception-with-falsy-exc-info` (`LOG007`)

```toml
target-version = "py315"
lint.select = ["LOG007"]
```

## Falsy exception information

An exception-logging call normally includes exception information. Explicitly disabling it with `False` is reported.

```py
import logging

logger = logging.getLogger(__name__)

logging.exception("foo")
# snapshot: logging-exception-with-falsy-exc-info
logging.exception("foo", exc_info=False)
```

```snapshot
error[LOG007]: Use of `logging.exception` with falsy `exc_info`
 --> src/mdtest_snippet.py:7:1
  |
7 | logging.exception("foo", exc_info=False)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

An empty list is falsy as well.

```py
# snapshot: logging-exception-with-falsy-exc-info
logging.exception("foo", exc_info=[])
```

```snapshot
error[LOG007]: Use of `logging.exception` with falsy `exc_info`
 --> src/mdtest_snippet.py:9:1
  |
9 | logging.exception("foo", exc_info=[])
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same check applies to a logger. Other logging methods with falsy `exc_info` are accepted.

```py
logger.exception("foo")
# error: 1 [logging-exception-with-falsy-exc-info] "Use of `logging.exception` with falsy `exc_info`"
logger.exception("foo", exc_info=False)
# error: 1 [logging-exception-with-falsy-exc-info] "Use of `logging.exception` with falsy `exc_info`"
logger.exception("foo", exc_info=[])
logger.error("foo", exc_info=False)
logger.info("foo", exc_info=False)
```

A directly imported `exception` function is recognized, while truthy `exc_info` is accepted.

```py
from logging import exception

# snapshot: logging-exception-with-falsy-exc-info
exception("foo", exc_info=False)
exception("foo", exc_info=True)
```

```snapshot
error[LOG007]: Use of `logging.exception` with falsy `exc_info`
  --> src/mdtest_snippet.py:20:1
   |
20 | exception("foo", exc_info=False)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Rebinding that name prevents later calls from being treated as logging calls.

```py
exception = lambda *args, **kwargs: None

exception("foo", exc_info=False)
exception("foo", exc_info=True)

```
