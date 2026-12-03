# `logging-config-insecure-listen` (`S612`)

```toml
target-version = "py315"
lint.select = ["S612"]
```

## Configuration listeners

A logging configuration listener without a verification callback is reported.

```py
import logging.config

# snapshot: logging-config-insecure-listen
t = logging.config.listen(9999)
```

```snapshot
error[S612]: Use of insecure `logging.config.listen` detected
 --> src/mdtest_snippet.py:4:5
  |
4 | t = logging.config.listen(9999)
  |     ^^^^^^^^^^^^^^^^^^^^^
```

A listener with a verification callback is accepted.

```py
def verify_func():
    pass


l = logging.config.listen(9999, verify=verify_func)
```
