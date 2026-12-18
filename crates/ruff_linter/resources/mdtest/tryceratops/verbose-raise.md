# `verbose-raise` (`TRY201`)

```toml
target-version = "py315"
lint.select = ["TRY201"]
```

## Reraising caught exceptions

Reraising the caught exception by its assigned name has an unsafe fix that uses a bare `raise`.

```py
import logging

logger = logging.getLogger(__name__)

class MyException(Exception):
    pass

def bad():
    try:
        process()
    except MyException as e:
        logger.exception("process failed")
        # snapshot: verbose-raise
        raise e
```

```snapshot
error[TRY201]: Use `raise` without specifying exception name
  --> src/mdtest_snippet.py:14:15
   |
14 |         raise e
   |               ^
help: Remove exception name
   |
13 |         # snapshot: verbose-raise
   -         raise e
14 +         raise
15 | def good():
   |
note: This is an unsafe fix and may change runtime behavior
```

A bare raise, a raise with an explicit cause, and a raise targeting a different handler are accepted.

```py
def good():
    try:
        process()
    except MyException:
        logger.exception("process failed")
        raise

def still_good():
    try:
        process()
    except MyException as e:
        print(e)
        raise

def still_good_too():
    try:
        process()
    except MyException as e:
        print(e)
        raise e from None

def still_actually_good():
    try:
        process()
    except MyException as e:
        try:
            pass
        except TypeError:
            raise e
```

The check also follows nested conditionals.

```py
def bad_that_needs_recursion():
    try:
        process()
    except MyException as e:
        logger.exception("process failed")
        if True:
            # snapshot: verbose-raise
            raise e
```

```snapshot
error[TRY201]: Use `raise` without specifying exception name
  --> src/mdtest_snippet.py:51:19
   |
51 |             raise e
   |                   ^
help: Remove exception name
   |
50 |             # snapshot: verbose-raise
   -             raise e
51 +             raise
52 | def bad_that_needs_recursion_2():
   |
note: This is an unsafe fix and may change runtime behavior
```

It follows a nested function definition as well.

```py
def bad_that_needs_recursion_2():
    try:
        process()
    except MyException as e:
        logger.exception("process failed")
        if True:

            def foo():
                # snapshot: verbose-raise
                raise e

```

```snapshot
error[TRY201]: Use `raise` without specifying exception name
  --> src/mdtest_snippet.py:61:23
   |
61 |                 raise e
   |                       ^
help: Remove exception name
   |
60 |                 # snapshot: verbose-raise
   -                 raise e
61 +                 raise
   |
note: This is an unsafe fix and may change runtime behavior
```
