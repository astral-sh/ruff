# `raise-within-try` (`TRY301`)

```toml
target-version = "py315"
lint.select = ["TRY301"]
```

## Raises inside try bodies

A raise inside a try body is reported when the handler catches that exception, including raises in nested conditionals and nested try bodies.

```py
class MyException(Exception):
    pass

def bad():
    try:
        a = process()
        if not a:
            # snapshot: raise-within-try
            raise MyException(a)

        # snapshot: raise-within-try
        raise MyException(a)

        try:
            b = process()
            if not b:
                # snapshot: raise-within-try
                raise MyException(b)
        except Exception:
            logger.exception("something failed")
    except Exception:
        logger.exception("something failed")
```

```snapshot
error[TRY301]: Abstract `raise` to an inner function
 --> src/mdtest_snippet.py:9:13
  |
9 |             raise MyException(a)
  |             ^^^^^^^^^^^^^^^^^^^^


error[TRY301]: Abstract `raise` to an inner function
  --> src/mdtest_snippet.py:12:9
   |
12 |         raise MyException(a)
   |         ^^^^^^^^^^^^^^^^^^^^


error[TRY301]: Abstract `raise` to an inner function
  --> src/mdtest_snippet.py:18:17
   |
18 |                 raise MyException(b)
   |                 ^^^^^^^^^^^^^^^^^^^^
```

The same rule applies to exception-group handlers using `except*`.

```py
def bad():
    try:
        a = process()
        if not a:
            # snapshot: raise-within-try
            raise MyException(a)

        # error: 9 [raise-within-try] "Abstract `raise` to an inner function"
        raise MyException(a)

        try:
            b = process()
            if not b:
                # error: 17 [raise-within-try] "Abstract `raise` to an inner function"
                raise MyException(b)
        except* Exception:
            logger.exception("something failed")
    except* Exception:
        logger.exception("something failed")
```

```snapshot
error[TRY301]: Abstract `raise` to an inner function
  --> src/mdtest_snippet.py:28:13
   |
28 |             raise MyException(a)
   |             ^^^^^^^^^^^^^^^^^^^^
```

An operation that may raise indirectly, a `finally` block, and a handler for a different exception type are accepted.

```py
def good():
    try:
        a = process()  # This throws the exception now
    except MyException:
        logger.exception("a failed")
    except Exception:
        logger.exception("something failed")

def fine():
    try:
        a = process()  # This throws the exception now
    finally:
        print("finally")

def fine():
    try:
        raise ValueError("a doesn't exist")
    except TypeError: # A different exception is caught
        print("A different exception is caught")

```
