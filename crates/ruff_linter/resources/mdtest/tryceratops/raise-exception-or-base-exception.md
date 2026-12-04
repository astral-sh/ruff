# `raise-exception-or-base-exception` (`TRY002`)

```toml
target-version = "py315"
lint.select = ["TRY002"]
```

## Builtin exception classes

Raising the builtin `Exception` directly is reported, both when instantiated and when raised as a class.

```py
from somewhere import exceptions

def func():
    a = 1
    if a == 1:
        # snapshot: raise-exception-or-base-exception
        raise Exception("Custom message")

    b = 1
    if b == 1:
        # snapshot: raise-exception-or-base-exception
        raise Exception
```

```snapshot
error[TRY002]: Create your own exception
 --> src/mdtest_snippet.py:7:15
  |
7 |         raise Exception("Custom message")
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[TRY002]: Create your own exception
  --> src/mdtest_snippet.py:12:15
   |
12 |         raise Exception
   |               ^^^^^^^^^
```

Reraising a caught exception is outside this check, as is an unrelated qualified `Exception` class.

```py
def ignore():
    try:
        a = 1
    except Exception as ex:
        raise ex

def anotherfunc():
    a = 1
    if a == 1:
        raise exceptions.Exception("Another except")  # That's fine
```

The same check applies to the builtin `BaseException`.

```py
def yetanotherfunc():
    a = 1
    if a == 1:
        # snapshot: raise-exception-or-base-exception
        raise BaseException("Custom message")

    b = 1
    if b == 1:
        # snapshot: raise-exception-or-base-exception
        raise BaseException

```

```snapshot
error[TRY002]: Create your own exception
  --> src/mdtest_snippet.py:27:15
   |
27 |         raise BaseException("Custom message")
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[TRY002]: Create your own exception
  --> src/mdtest_snippet.py:32:15
   |
32 |         raise BaseException
   |               ^^^^^^^^^^^^^
```
