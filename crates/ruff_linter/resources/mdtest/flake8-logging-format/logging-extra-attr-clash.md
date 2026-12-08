# `logging-extra-attr-clash` (`G101`)

```toml
target-version = "py315"
lint.select = ["G001", "G002", "G003", "G004", "G010", "G101", "G201", "G202"]
lint.logger-objects = ["logging_setup.logger"]
```

## Dictionary literal

An `extra` dictionary must not overwrite the `LogRecord.name` field.

```py
import logging

logging.info(
    "Hello world!",
    extra={
        # snapshot: logging-extra-attr-clash
        "name": "foobar",
    },
)
```

```snapshot
error[G101]: Logging statement uses an `extra` field that clashes with a `LogRecord` field: `name`
 --> src/mdtest_snippet.py:7:9
  |
7 |         "name": "foobar",
  |         ^^^^^^
```

The same check applies to a directly imported logging function.

```py
from logging import info

info(
    "Hello world!",
    extra={
        # error: 9 [logging-extra-attr-clash] "Logging statement uses an `extra` field that clashes with a `LogRecord` field: `name`"
        "name": "foobar",
    },
)

```

## Dictionary constructor

A keyword passed to `dict` is also recognized as an `extra` field.

```py
import logging

logging.info(
    "Hello world!",
    extra=dict(
        # snapshot: logging-extra-attr-clash
        name="foobar",
    ),
)
```

```snapshot
error[G101]: Logging statement uses an `extra` field that clashes with a `LogRecord` field: `name`
 --> src/mdtest_snippet.py:7:9
  |
7 |         name="foobar",
  |         ^^^^^^^^^^^^^
```

The imported-function form is checked as well.

```py
from logging import info

info(
    "Hello world!",
    extra=dict(
        # error: 9 [logging-extra-attr-clash] "Logging statement uses an `extra` field that clashes with a `LogRecord` field: `name`"
        name="foobar",
    ),
)

```

## Custom extra fields

A non-conflicting custom field is accepted.

```py
import logging

logging.info(
    "Hello {world}!",
    extra=dict(
        world="World",
    ),
)

```
