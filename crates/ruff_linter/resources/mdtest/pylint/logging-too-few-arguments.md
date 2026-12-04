# `logging-too-few-arguments` (`PLE1206`)

```toml
target-version = "py315"
lint.select = ["PLE1206"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Logging format arguments

Ruff checks the number of positional arguments against the placeholders in a logging format string.
It recognizes qualified logging functions and functions imported directly from `logging`.

```py
import logging

# snapshot: logging-too-few-arguments
logging.warning("Hello %s %s", "World!")
```

```snapshot
error[PLE1206]: Not enough arguments for `logging` format string
 --> src/mdtest_snippet.py:4:1
  |
4 | logging.warning("Hello %s %s", "World!")
  | ^^^^^^^^^^^^^^^
```

Calls with matching arguments or unsupported argument forms are accepted. A similarly named
function from another module is also accepted.

```py
# do not handle calls with kwargs (like pylint)
logging.warning("Hello %s", "World!", "again", something="else")

logging.warning("Hello %s", "World!")

# do not handle calls without any args
logging.info("100% dynamic")

# do not handle calls with *args
logging.error("Example log %s, %s", "foo", "bar", "baz", *args)

# do not handle calls with **kwargs
logging.error("Example log %s, %s", "foo", "bar", "baz", **kwargs)

# do not handle keyword arguments
logging.error("%(objects)d modifications: %(modifications)d errors: %(errors)d")

logging.info(msg="Hello %s")

logging.info(msg="Hello %s %s")

import warning

warning.warning("Hello %s %s", "World!")


from logging import error, info, warning

# snapshot: logging-too-few-arguments
warning("Hello %s %s", "World!")
```

```snapshot
error[PLE1206]: Not enough arguments for `logging` format string
  --> src/mdtest_snippet.py:34:1
   |
34 | warning("Hello %s %s", "World!")
   | ^^^^^^^
```

```py
# do not handle calls with kwargs (like pylint)
warning("Hello %s", "World!", "again", something="else")

warning("Hello %s", "World!")

# do not handle calls without any args
info("100% dynamic")

# do not handle calls with *args
error("Example log %s, %s", "foo", "bar", "baz", *args)

# do not handle calls with **kwargs
error("Example log %s, %s", "foo", "bar", "baz", **kwargs)

# do not handle keyword arguments
error("%(objects)d modifications: %(modifications)d errors: %(errors)d")

info(msg="Hello %s")

info(msg="Hello %s %s")
```
