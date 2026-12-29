# `try-consider-else` (`TRY300`)

```toml
target-version = "py315"
lint.select = ["TRY300"]
```

## Successful try paths

A final return of an already computed value in a try body can be moved into an `else` clause.

```py
import logging

logger = logging.getLogger(__name__)

class MyException(Exception):
    pass

def bad():
    try:
        a = 1
        b = process()
        # snapshot: try-consider-else
        return b
    except MyException:
        logger.exception("process failed")
```

```snapshot
error[TRY300]: Consider moving this statement to an `else` block
  --> src/mdtest_snippet.py:13:9
   |
13 |         return b
   |         ^^^^^^^^
```

An `else` return or a try without a return is accepted.

```py
def good():
    try:
        a = 1
        b = process()
    except MyException:
        logger.exception("process failed")
    else:
        return b

def noreturn():
    try:
        a = 1
        b = process()
    except MyException:
        logger.exception("process failed")
```

A return that performs work, or a try with only `finally`, is not reported.

```py
def good_return_with_side_effects():
    try:
        pass
        return process()
    except MyException:
        logger.exception("process failed")

def good_noexcept():
    try:
        pass
        return process()
    finally:
        logger.exception("process failed")

```
