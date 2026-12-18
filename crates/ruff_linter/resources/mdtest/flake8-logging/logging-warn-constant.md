# `logging-warn-constant` (`LOG009`)

```toml
target-version = "py315"
lint.select = ["LOG009"]
```

## Warning constants

`logging.WARN` has a safe fix to the documented `logging.WARNING` constant.

```py
def func():
    import logging

    # snapshot: logging-warn-constant
    logging.WARN
    logging.WARNING
```

```snapshot
error[LOG009]: Use of undocumented `logging.WARN` constant
 --> src/mdtest_snippet.py:5:5
  |
5 |     logging.WARN
  |     ^^^^^^^^^^^^
help: Replace `logging.WARN` with `logging.WARNING`
  |
4 |     # snapshot: logging-warn-constant
  -     logging.WARN
5 |     logging.WARNING
6 +     logging.WARNING
7 | def func():
  |
```

A directly imported `WARN` has a safe fix to the imported `WARNING`.

```py
def func():
    from logging import WARN, WARNING

    # snapshot: logging-warn-constant
    WARN
    WARNING

```

```snapshot
error[LOG009]: Use of undocumented `logging.WARN` constant
  --> src/mdtest_snippet.py:11:5
   |
11 |     WARN
   |     ^^^^
help: Replace `logging.WARN` with `logging.WARNING`
   |
10 |     # snapshot: logging-warn-constant
   -     WARN
11 |     WARNING
12 +     WARNING
   |
```
