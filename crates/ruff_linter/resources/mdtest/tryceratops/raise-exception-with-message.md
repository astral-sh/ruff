# `raise-exception-with-message` (`TRY003`)

```toml
target-version = "py315"
lint.select = ["TRY003"]
```

## Exception messages

A message containing whitespace at the raise site is reported. Whitespace-free and code-like literals are accepted.

```py
class CustomException(Exception):
    pass

def func():
    a = 1
    if a == 1:
        # snapshot: raise-exception-with-message
        raise CustomException("Long message")
    elif a == 2:
        raise CustomException("Short")  # This is acceptable
    elif a == 3:
        raise CustomException("its_code_not_message")  # This is acceptable
```

```snapshot
error[TRY003]: Avoid specifying long messages outside the exception class
 --> src/mdtest_snippet.py:8:15
  |
8 |         raise CustomException("Long message")
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Reraising the caught exception does not supply a new message.

```py
def ignore():
    try:
        a = 1
    except Exception as ex:
        raise ex
```

An exception class can build its message in `__init__` instead of requiring the raise site to format it.

```py
class BadArgCantBeEven(Exception):
    pass

class GoodArgCantBeEven(Exception):
    def __init__(self, arg):
        super().__init__(f"The argument '{arg}' should be even")

def bad(a):
    if a % 2 == 0:
        # snapshot: raise-exception-with-message
        raise BadArgCantBeEven(f"The argument '{a}' should be even")
```

```snapshot
error[TRY003]: Avoid specifying long messages outside the exception class
  --> src/mdtest_snippet.py:28:15
   |
28 |         raise BadArgCantBeEven(f"The argument '{a}' should be even")
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Other formatted and literal messages containing whitespace are reported too.

```py
def another_bad(a):
    if a % 2 == 0:
        # error: 15 [raise-exception-with-message] "Avoid specifying long messages outside the exception class"
        raise BadArgCantBeEven(f"The argument {a} should not be odd.")

def and_another_bad(a):
    if a % 2 == 0:
        # error: 15 [raise-exception-with-message] "Avoid specifying long messages outside the exception class"
        raise BadArgCantBeEven("The argument `a` should not be odd.")
```

Passing an argument for the exception class to format is accepted. `NotImplementedError` is exempt.

```py
def good(a: int):
    if a % 2 == 0:
        raise GoodArgCantBeEven(a)

def another_good(a):
    if a % 2 == 0:
        raise GoodArgCantBeEven(a)

def another_good():
    raise NotImplementedError("This is acceptable too")

```
