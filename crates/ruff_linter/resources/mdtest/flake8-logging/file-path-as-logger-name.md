# `file-path-as-logger-name` (`LOG002`)

```toml
target-version = "py315"
lint.select = ["LOG002"]
```

## Logger names

A logger can be named after the module or given an explicit string.

```py
import logging
from logging import getLogger

logging.getLogger(__name__)
logging.getLogger(name=__name__)
logging.getLogger("custom")
logging.getLogger(name="custom")
```

Using `__file__` as the positional logger name has an unsafe fix to `__name__`.

```py
# snapshot: file-path-as-logger-name
getLogger(__file__)
```

```snapshot
error[LOG002]: Use `__name__` with `logging.getLogger()`
 --> src/mdtest_snippet.py:9:11
  |
9 | getLogger(__file__)
  |           ^^^^^^^^
help: Replace with `__name__`
   |
8  | # snapshot: file-path-as-logger-name
   - getLogger(__file__)
9  + getLogger(__name__)
10 | # snapshot: file-path-as-logger-name
   |
note: This is an unsafe fix and may change runtime behavior
```

The same replacement applies to the `name` keyword.

```py
# snapshot: file-path-as-logger-name
logging.getLogger(name=__file__)
```

```snapshot
error[LOG002]: Use `__name__` with `logging.getLogger()`
  --> src/mdtest_snippet.py:11:24
   |
11 | logging.getLogger(name=__file__)
   |                        ^^^^^^^^
help: Replace with `__name__`
   |
10 | # snapshot: file-path-as-logger-name
   - logging.getLogger(name=__file__)
11 + logging.getLogger(name=__name__)
12 | logging.getLogger(__cached__)
   |
note: This is an unsafe fix and may change runtime behavior
```

These `__cached__` expressions are not flagged.

```py
logging.getLogger(__cached__)
getLogger(name=__cached__)
```

Rebinding `logging` prevents its `getLogger` method from being treated as the standard-library function.

```py
class logging:
    def getLogger(self):
        pass

logging.getLogger(__file__)

```
