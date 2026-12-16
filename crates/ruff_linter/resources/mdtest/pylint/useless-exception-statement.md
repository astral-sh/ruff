# `useless-exception-statement` (`PLW0133`)

## Python 3.14

```toml
target-version = "py314"
lint.select = ["PLW0133"]
```

`PythonFinalizationError` is available in Python 3.14, but `ImportCycleError` is not available until
Python 3.15.

```py
import builtins

# error: [useless-exception-statement]
builtins.PythonFinalizationError("Added in Python 3.13")
builtins.ImportCycleError("Added in Python 3.15")
```

## Python 3.15

```toml
target-version = "py315"
lint.select = ["PLW0133"]
```

Both exceptions are available in Python 3.15, so both unused exception statements are reported.

```py
import builtins

# error: [useless-exception-statement]
builtins.PythonFinalizationError("Added in Python 3.13")
# error: [useless-exception-statement]
builtins.ImportCycleError("Added in Python 3.15")
```

## Exception statements in stable and preview modes

```toml
target-version = "py315"
lint.select = ["PLW0133"]
```

Ruff reports a builtin exception or warning constructed as a statement. Preview mode also recognizes exceptions and warnings defined in the same file, including subclasses of those classes.

```py
from abc import ABC, abstractmethod
from contextlib import suppress


class MyError(Exception): ...


class MySubError(MyError): ...


class MyValueError(ValueError): ...


class MyUserWarning(UserWarning): ...
```

The fix inserts `raise` and is unsafe because it changes control flow.

```py
def func():
    # snapshot: useless-exception-statement
    AssertionError("This is an assertion error")  # PLW0133
    # error(preview): [useless-exception-statement]
    MyError("This is a custom error")  # PLW0133
    # error(preview): [useless-exception-statement]
    MySubError("This is a custom error")  # PLW0133
    # error(preview): [useless-exception-statement]
    MyValueError("This is a custom value error")  # PLW0133
```

```snapshot
error[PLW0133]: Missing `raise` statement on exception
  --> src/mdtest_snippet.py:17:5
   |
17 |     AssertionError("This is an assertion error")  # PLW0133
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
   |
16 |     # snapshot: useless-exception-statement
   -     AssertionError("This is an assertion error")  # PLW0133
17 +     raise AssertionError("This is an assertion error")  # PLW0133
18 |     # error(preview): [useless-exception-statement]
   |
note: This is an unsafe fix and may change runtime behavior
```

Exception statements are also reported inside `try`, conditional, class, nested-function, loop, abstract-method, and context-manager bodies.

```py
def func():
    try:
        # error: [useless-exception-statement]
        Exception("This is an exception")  # PLW0133
        # snapshot(preview): useless-exception-statement
        MyError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MySubError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyValueError("This is an exception")  # PLW0133
    except Exception as err:
        pass
```

```snapshot
error[PLW0133]: Missing `raise` statement on exception
  --> src/mdtest_snippet.py:29:9
   |
29 |         MyError("This is an exception")  # PLW0133
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
   |
28 |         # snapshot(preview): useless-exception-statement
   -         MyError("This is an exception")  # PLW0133
29 +         raise MyError("This is an exception")  # PLW0133
30 |         # error(preview): [useless-exception-statement]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def func():
    if True:
        # error: [useless-exception-statement]
        RuntimeError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MySubError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyValueError("This is an exception")  # PLW0133
```

```py
def func():
    class Class:
        def __init__(self):
            # error: [useless-exception-statement]
            TypeError("This is an exception")  # PLW0133
            # error(preview): [useless-exception-statement]
            MyError("This is an exception")  # PLW0133
            # error(preview): [useless-exception-statement]
            MySubError("This is an exception")  # PLW0133
            # error(preview): [useless-exception-statement]
            MyValueError("This is an exception")  # PLW0133
```

```py
def func():
    def inner():
        # error: [useless-exception-statement]
        IndexError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MySubError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyValueError("This is an exception")  # PLW0133

    inner()
```

```py
def func():
    while True:
        # error: [useless-exception-statement]
        KeyError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MySubError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyValueError("This is an exception")  # PLW0133
```

```py
def func():
    class Class(ABC):
        @abstractmethod
        def method(self):
            # error: [useless-exception-statement]
            NotImplementedError("This is an exception")  # PLW0133
            # error(preview): [useless-exception-statement]
            MyError("This is an exception")  # PLW0133
            # error(preview): [useless-exception-statement]
            MySubError("This is an exception")  # PLW0133
            # error(preview): [useless-exception-statement]
            MyValueError("This is an exception")  # PLW0133
```

```py
def func():
    with suppress(Exception):
        # error: [useless-exception-statement]
        AttributeError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MySubError("This is an exception")  # PLW0133
        # error(preview): [useless-exception-statement]
        MyValueError("This is an exception")  # PLW0133
```

The fix preserves parentheses around the exception expression and inserts `raise` at the expression statement, including within a semicolon-separated line.

<!-- fmt:off -->

```py
def func():
    # snapshot: useless-exception-statement
    (RuntimeError("This is an exception"))  # PLW0133
    # error(preview): [useless-exception-statement]
    (MySubError("This is an exception"))  # PLW0133
    # error(preview): [useless-exception-statement]
    (MyValueError("This is an exception"))  # PLW0133
```

```snapshot
error[PLW0133]: Missing `raise` statement on exception
   --> src/mdtest_snippet.py:103:5
    |
103 |     (RuntimeError("This is an exception"))  # PLW0133
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
    |
102 |     # snapshot: useless-exception-statement
    -     (RuntimeError("This is an exception"))  # PLW0133
103 +     raise (RuntimeError("This is an exception"))  # PLW0133
104 |     # error(preview): [useless-exception-statement]
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
def func():
    # snapshot: useless-exception-statement
    x = 1; (RuntimeError("This is an exception")); y = 2  # PLW0133
    # error(preview): [useless-exception-statement]
    x = 1; (MySubError("This is an exception")); y = 2  # PLW0133
    # error(preview): [useless-exception-statement]
    x = 1; (MyValueError("This is an exception")); y = 2  # PLW0133
```

```snapshot
error[PLW0133]: Missing `raise` statement on exception
   --> src/mdtest_snippet.py:110:12
    |
110 |     x = 1; (RuntimeError("This is an exception")); y = 2  # PLW0133
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
    |
109 |     # snapshot: useless-exception-statement
    -     x = 1; (RuntimeError("This is an exception")); y = 2  # PLW0133
110 +     x = 1; raise (RuntimeError("This is an exception")); y = 2  # PLW0133
111 |     # error(preview): [useless-exception-statement]
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Preview applies the same parenthesis-preserving edit to custom exceptions.

<!-- fmt:off -->

```py
def func():
    # snapshot(preview): useless-exception-statement
    (MyError("This is an exception"))  # PLW0133
    # snapshot(preview): useless-exception-statement
    x = 1; (MyError("This is an exception")); y = 2  # PLW0133
```

```snapshot
error[PLW0133]: Missing `raise` statement on exception
   --> src/mdtest_snippet.py:117:5
    |
117 |     (MyError("This is an exception"))  # PLW0133
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
    |
116 |     # snapshot(preview): useless-exception-statement
    -     (MyError("This is an exception"))  # PLW0133
117 +     raise (MyError("This is an exception"))  # PLW0133
118 |     # snapshot(preview): useless-exception-statement
    |
note: This is an unsafe fix and may change runtime behavior


error[PLW0133]: Missing `raise` statement on exception
   --> src/mdtest_snippet.py:119:12
    |
119 |     x = 1; (MyError("This is an exception")); y = 2  # PLW0133
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
    |
118 |     # snapshot(preview): useless-exception-statement
    -     x = 1; (MyError("This is an exception")); y = 2  # PLW0133
119 +     x = 1; raise (MyError("This is an exception")); y = 2  # PLW0133
120 | def func():
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Warnings follow the same rules as exceptions.

```py
def func():
    # error: [useless-exception-statement]
    UserWarning("This is a user warning")  # PLW0133
    # snapshot(preview): useless-exception-statement
    MyUserWarning("This is a custom user warning")  # PLW0133
```

```snapshot
error[PLW0133]: Missing `raise` statement on exception
   --> src/mdtest_snippet.py:124:5
    |
124 |     MyUserWarning("This is a custom user warning")  # PLW0133
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
    |
123 |     # snapshot(preview): useless-exception-statement
    -     MyUserWarning("This is a custom user warning")  # PLW0133
124 +     raise MyUserWarning("This is a custom user warning")  # PLW0133
125 | import builtins
    |
note: This is an unsafe fix and may change runtime behavior
```

Module-level calls and qualified builtin exceptions are checked as well.

```py
import builtins

# snapshot: useless-exception-statement
builtins.TypeError("still an exception even though it's an Attribute")  # PLW0133

# error: [useless-exception-statement]
PythonFinalizationError("Added in Python 3.13")  # PLW0133

# error(preview): [useless-exception-statement]
MyError("This is an exception")  # PLW0133

# error(preview): [useless-exception-statement]
MySubError("This is an exception")  # PLW0133

# error(preview): [useless-exception-statement]
MyValueError("This is an exception")  # PLW0133

# error: [useless-exception-statement]
UserWarning("This is a user warning")  # PLW0133

# error(preview): [useless-exception-statement]
MyUserWarning("This is a custom user warning")  # PLW0133
```

```snapshot
error[PLW0133]: Missing `raise` statement on exception
   --> src/mdtest_snippet.py:128:1
    |
128 | builtins.TypeError("still an exception even though it's an Attribute")  # PLW0133
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `raise` keyword
    |
127 | # snapshot: useless-exception-statement
    - builtins.TypeError("still an exception even though it's an Attribute")  # PLW0133
128 + raise builtins.TypeError("still an exception even though it's an Attribute")  # PLW0133
129 |
    |
note: This is an unsafe fix and may change runtime behavior
```

Exceptions used by another expression or raised explicitly are accepted.

```py
# Test case 1: Used exception statement in try-except block
def func():
    raise Exception("This is an exception")  # OK


# Test case 2: Used exception statement in if statement
def func():
    if True:
        raise ValueError("This is an exception")  # OK


# Test case 3: Used exception statement in class
def func():
    class Class:
        def __init__(self):
            raise TypeError("This is an exception")  # OK


# Test case 4: Exception statement used in list comprehension
def func():
    [ValueError("This is an exception") for i in range(10)]  # OK


# Test case 5: Exception statement used when initializing a dictionary
def func():
    {i: TypeError("This is an exception") for i in range(10)}  # OK


# Test case 6: Exception statement used in function
def func():
    def inner():
        raise IndexError("This is an exception")  # OK

    inner()


# Test case 7: Exception statement used in variable assignment
def func():
    err = KeyError("This is an exception")  # OK


# Test case 8: Exception statement inside context manager
def func():
    with suppress(AttributeError):
        raise AttributeError("This is an exception")  # OK
```
