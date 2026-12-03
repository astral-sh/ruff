# `unnecessary-paren-on-raise-exception` (`RSE102`)

```toml
target-version = "py315"
lint.select = ["RSE102"]
```

## Empty exception calls

An exception class can be raised directly. Removing an empty call to a known builtin exception is safe,
including inside an exception handler.

```py
try:
    y = 6 + "7"
except TypeError:
    raise ValueError()  # snapshot: unnecessary-paren-on-raise-exception
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:4:21
  |
4 |     raise ValueError()  # snapshot: unnecessary-paren-on-raise-exception
  |                     ^^
help: Remove unnecessary parentheses
  |
3 | except TypeError:
  -     raise ValueError()  # snapshot: unnecessary-paren-on-raise-exception
4 +     raise ValueError  # snapshot: unnecessary-paren-on-raise-exception
5 | try:
  |
```

The same rule applies outside a handler. A bare raise, a class raised without parentheses, and an
exception instantiated with arguments are left alone.

```py
try:
    x = 1 / 0
except ZeroDivisionError:
    raise

raise TypeError()  # error: 16 [unnecessary-paren-on-raise-exception] "Unnecessary parentheses on raised exception"
raise AssertionError  # ok
raise AttributeError("test message")  # ok
```

## Whitespace before the argument list

The fix removes only the empty argument list, preserving whitespace before it.

<!-- fmt:off -->

```py
raise TypeError ()  # snapshot: unnecessary-paren-on-raise-exception
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:1:17
  |
1 | raise TypeError ()  # snapshot: unnecessary-paren-on-raise-exception
  |                 ^^
help: Remove unnecessary parentheses
  |
  - raise TypeError ()  # snapshot: unnecessary-paren-on-raise-exception
1 + raise TypeError   # snapshot: unnecessary-paren-on-raise-exception
  |
```

<!-- fmt:on -->

## Multiline argument lists

The highlighted range and edit span the full argument list, including its line breaks. Parentheses
around the exception class itself are preserved.

<!-- fmt:off -->

```py
# snapshot: unnecessary-paren-on-raise-exception
raise TypeError(

)
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:2:16
  |
2 |   raise TypeError(
  |  ________________^
3 | |
4 | | )
  | |_^
help: Remove unnecessary parentheses
  |
1 | # snapshot: unnecessary-paren-on-raise-exception
  - raise TypeError(
  -
  - )
2 + raise TypeError
3 | # snapshot: unnecessary-paren-on-raise-exception
  |
```

```py
# snapshot: unnecessary-paren-on-raise-exception
raise (TypeError) (

)
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:6:19
  |
6 |   raise (TypeError) (
  |  ___________________^
7 | |
8 | | )
  | |_^
help: Remove unnecessary parentheses
  |
5 | # snapshot: unnecessary-paren-on-raise-exception
  - raise (TypeError) (
  -
  - )
6 + raise (TypeError) 
  |
```

<!-- fmt:on -->

## Comments inside the argument list

Removing parentheses that contain a comment would also remove the comment, so these fixes are unsafe.

<!-- fmt:off -->

```py
# snapshot: unnecessary-paren-on-raise-exception
raise TypeError(
    # Hello, world!
)
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:2:16
  |
2 |   raise TypeError(
  |  ________________^
3 | |     # Hello, world!
4 | | )
  | |_^
help: Remove unnecessary parentheses
  |
1 | # snapshot: unnecessary-paren-on-raise-exception
  - raise TypeError(
  -     # Hello, world!
  - )
2 + raise TypeError
3 | # snapshot: unnecessary-paren-on-raise-exception
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-paren-on-raise-exception
raise TypeError(
    # comment
)
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:6:16
  |
6 |   raise TypeError(
  |  ________________^
7 | |     # comment
8 | | )
  | |_^
help: Remove unnecessary parentheses
  |
5 | # snapshot: unnecessary-paren-on-raise-exception
  - raise TypeError(
  -     # comment
  - )
6 + raise TypeError
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Exception chaining and semicolons

When `from` immediately follows the closing parenthesis, the fix inserts a space so that the result
remains valid syntax. An existing space or explicit continuation is preserved.

<!-- fmt:off -->

```py
raise IndexError()from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:1:17
  |
1 | raise IndexError()from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
  |                 ^^
help: Remove unnecessary parentheses
  |
  - raise IndexError()from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
1 + raise IndexError from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
2 | # snapshot: unnecessary-paren-on-raise-exception
  |
```

```py
# snapshot: unnecessary-paren-on-raise-exception
raise IndexError()\
from ZeroDivisionError
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:3:17
  |
3 | raise IndexError()\
  |                 ^^
help: Remove unnecessary parentheses
  |
2 | # snapshot: unnecessary-paren-on-raise-exception
  - raise IndexError()\
3 + raise IndexError\
4 | from ZeroDivisionError
  |
```

```py
raise IndexError() from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:5:17
  |
5 | raise IndexError() from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
  |                 ^^
help: Remove unnecessary parentheses
  |
4 | from ZeroDivisionError
  - raise IndexError() from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
5 + raise IndexError from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
6 | raise IndexError();  # snapshot: unnecessary-paren-on-raise-exception
  |
```

A trailing semicolon remains after the empty argument list is removed.

```py
raise IndexError();  # snapshot: unnecessary-paren-on-raise-exception
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:6:17
  |
6 | raise IndexError();  # snapshot: unnecessary-paren-on-raise-exception
  |                 ^^
help: Remove unnecessary parentheses
  |
5 | raise IndexError() from ZeroDivisionError  # snapshot: unnecessary-paren-on-raise-exception
  - raise IndexError();  # snapshot: unnecessary-paren-on-raise-exception
6 + raise IndexError;  # snapshot: unnecessary-paren-on-raise-exception
  |
```

<!-- fmt:on -->

## Unresolved exception names

An uppercase name looks like an exception class, but its binding is unknown. The fix is unsafe because
it could instead refer to a function returning an exception instance.

```py
raise Foo()  # snapshot: unnecessary-paren-on-raise-exception
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:1:10
  |
1 | raise Foo()  # snapshot: unnecessary-paren-on-raise-exception
  |          ^^
help: Remove unnecessary parentheses
  |
  - raise Foo()  # snapshot: unnecessary-paren-on-raise-exception
1 + raise Foo  # snapshot: unnecessary-paren-on-raise-exception
  |
note: This is an unsafe fix and may change runtime behavior
```

## Functions that return exceptions

Known functions and lowercase method names still need to be called. `ctypes.WinError` is also a
function, despite its capitalized name, and is excluded explicitly.

```py
def return_error():
    return ValueError("Something")

raise return_error()  # ok

class Class:
    @staticmethod
    def error():
        return ValueError("Something")

raise Class.error()  # ok

import ctypes

raise ctypes.WinError(1)  # ok
raise ctypes.WinError()  # ok

def func():
    pass

raise func()  # ok
```

## Dotted exception names

A lowercase method name is treated as a call. A capitalized attribute may name an exception class, but
the unresolved attribute makes removing its call unsafe.

```py
future = executor.submit(float, "a")
if future.exception():
    raise future.exception()  # ok

future = executor.submit(float, "a")
if future.exception():
    raise future.Exception()  # snapshot: unnecessary-paren-on-raise-exception
```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:7:27
  |
7 |     raise future.Exception()  # snapshot: unnecessary-paren-on-raise-exception
  |                           ^^
help: Remove unnecessary parentheses
  |
6 | if future.exception():
  -     raise future.Exception()  # snapshot: unnecessary-paren-on-raise-exception
7 +     raise future.Exception  # snapshot: unnecessary-paren-on-raise-exception
  |
note: This is an unsafe fix and may change runtime behavior
```
