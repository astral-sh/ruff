# `logging-too-many-arguments` (`PLE1205`)

```toml
target-version = "py315"
lint.select = ["PLE1205"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Logging format arguments

Ruff checks the number of positional arguments against the placeholders in a logging format string.
It recognizes qualified logging functions and functions imported directly from `logging`.

```py
import logging

# snapshot: logging-too-many-arguments
logging.warning("Hello %s", "World!", "again")
```

```snapshot
error[PLE1205]: Too many arguments for `logging` format string
 --> src/mdtest_snippet.py:4:1
  |
4 | logging.warning("Hello %s", "World!", "again")
  | ^^^^^^^^^^^^^^^
```

Extra keyword arguments do not suppress the report. Matching calls, unpacked arguments, and
keyword-only messages are accepted, as is a similarly named function from another module.

```py
# error: 1 [logging-too-many-arguments] "Too many arguments for `logging` format string"
logging.warning("Hello %s", "World!", "again", something="else")

logging.warning("Hello %s", "World!")

# do not handle calls with *args
logging.error("Example log %s, %s", "foo", "bar", "baz", *args)

# do not handle calls with **kwargs
logging.error("Example log %s, %s", "foo", "bar", "baz", **kwargs)

# do not handle keyword arguments
logging.error(
    "%(objects)d modifications: %(modifications)d errors: %(errors)d",
    {"objects": 1, "modifications": 1, "errors": 1},
)

logging.info(msg="Hello")

logging.info(msg="Hello", something="else")

import warning

warning.warning("Hello %s", "World!", "again")


from logging import info, error, warning

# snapshot: logging-too-many-arguments
warning("Hello %s", "World!", "again")
```

```snapshot
error[PLE1205]: Too many arguments for `logging` format string
  --> src/mdtest_snippet.py:34:1
   |
34 | warning("Hello %s", "World!", "again")
   | ^^^^^^^
```

```py
# error: 1 [logging-too-many-arguments] "Too many arguments for `logging` format string"
warning("Hello %s", "World!", "again", something="else")

warning("Hello %s", "World!")

# do not handle calls with *args
error("Example log %s, %s", "foo", "bar", "baz", *args)

# do not handle calls with **kwargs
error("Example log %s, %s", "foo", "bar", "baz", **kwargs)

# do not handle keyword arguments
error(
    "%(objects)d modifications: %(modifications)d errors: %(errors)d",
    {"objects": 1, "modifications": 1, "errors": 1},
)

info(msg="Hello")

info(msg="Hello", something="else")
```
