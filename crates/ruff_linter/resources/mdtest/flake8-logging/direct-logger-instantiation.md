# `direct-logger-instantiation` (`LOG001`)

```toml
target-version = "py315"
lint.select = ["LOG001"]
```

## Logger construction

Calling `logging.Logger` directly is reported and has an unsafe fix that uses `logging.getLogger`.

```py
import logging

# snapshot: direct-logger-instantiation
logging.Logger(__name__)
```

```snapshot
error[LOG001]: Use `logging.getLogger()` to instantiate loggers
 --> src/mdtest_snippet.py:4:1
  |
4 | logging.Logger(__name__)
  | ^^^^^^^^^^^^^^
help: Replace with `logging.getLogger()`
  |
3 | # snapshot: direct-logger-instantiation
  - logging.Logger(__name__)
4 + logging.getLogger(__name__)
5 | # snapshot: direct-logger-instantiation
  |
note: This is an unsafe fix and may change runtime behavior
```

The check also applies without a name argument. Calling `getLogger` directly is accepted.

```py
# snapshot: direct-logger-instantiation
logging.Logger()
logging.getLogger(__name__)

```

```snapshot
error[LOG001]: Use `logging.getLogger()` to instantiate loggers
 --> src/mdtest_snippet.py:6:1
  |
6 | logging.Logger()
  | ^^^^^^^^^^^^^^
help: Replace with `logging.getLogger()`
  |
5 | # snapshot: direct-logger-instantiation
  - logging.Logger()
6 + logging.getLogger()
7 | logging.getLogger(__name__)
  |
note: This is an unsafe fix and may change runtime behavior
```
