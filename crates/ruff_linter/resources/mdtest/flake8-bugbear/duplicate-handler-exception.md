# `duplicate-handler-exception` (`B014`)

```toml
target-version = "py315"
lint.select = ["B014"]
```

## Duplicate exceptions in one handler

An exception listed more than once in a handler tuple is redundant. Different exception types,
including subclass relationships, are not reported by this rule.

```py
import binascii
import re

try:
    pass
except (Exception, TypeError):
    # TypeError is a subclass of Exception, so it doesn't add anything
    pass

try:
    pass
# snapshot: duplicate-handler-exception
except (OSError, OSError) as err:
    # Duplicate exception types are useless
    pass
```

```snapshot
error[B014]: Exception handler with duplicate exception: `OSError`
  --> src/mdtest_snippet.py:13:8
   |
13 | except (OSError, OSError) as err:
   |        ^^^^^^^^^^^^^^^^^^
help: De-duplicate exceptions
   |
12 | # snapshot: duplicate-handler-exception
   - except (OSError, OSError) as err:
13 + except OSError as err:
14 |     # Duplicate exception types are useless
   |
```

User-defined classes are compared by name. Listing a subclass alongside `Exception` or
`BaseException` does not repeat the same exception expression.

```py
class MyError(Exception):
    pass


try:
    pass
# snapshot: duplicate-handler-exception
except (MyError, MyError):
    # Detect duplicate non-builtin errors
    pass


try:
    pass
except (MyError, Exception) as e:
    pass


try:
    pass
except (MyError, BaseException) as e:
    pass
```

```snapshot
error[B014]: Exception handler with duplicate exception: `MyError`
  --> src/mdtest_snippet.py:23:8
   |
23 | except (MyError, MyError):
   |        ^^^^^^^^^^^^^^^^^^
help: De-duplicate exceptions
   |
22 | # snapshot: duplicate-handler-exception
   - except (MyError, MyError):
23 + except MyError:
24 |     # Detect duplicate non-builtin errors
   |
```

Qualified exception names are compared exactly. Distinct names are not treated as textual
duplicates, even when Python aliases them to the same exception class.

```py
try:
    pass
# snapshot: duplicate-handler-exception
except (re.error, re.error):
    # Duplicate exception types as attributes
    pass


try:
    pass
except (IOError, EnvironmentError, OSError):
    pass


try:
    pass
except (MyException, NotImplemented):
    # NotImplemented is not an exception, let's not crash on it.
    pass


try:
    pass
except (ValueError, binascii.Error):
    # binascii.Error is a subclass of ValueError.
    pass
```

```snapshot
error[B014]: Exception handler with duplicate exception: `re.error`
  --> src/mdtest_snippet.py:41:8
   |
41 | except (re.error, re.error):
   |        ^^^^^^^^^^^^^^^^^^^^
help: De-duplicate exceptions
   |
40 | # snapshot: duplicate-handler-exception
   - except (re.error, re.error):
41 + except re.error:
42 |     # Duplicate exception types as attributes
   |
```

The fix retains other exception types and supplies whitespace if the tuple immediately follows
`except`. These cases cover [the duplicate-removal](https://github.com/astral-sh/ruff/issues/6412)
and [spacing](https://github.com/astral-sh/ruff/issues/7455#issuecomment-1739801758) regressions.

```py
try:
    pass
# snapshot: duplicate-handler-exception
except (ValueError, ValueError, TypeError):
    pass
```

```snapshot
error[B014]: Exception handler with duplicate exception: `ValueError`
  --> src/mdtest_snippet.py:67:8
   |
67 | except (ValueError, ValueError, TypeError):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: De-duplicate exceptions
   |
66 | # snapshot: duplicate-handler-exception
   - except (ValueError, ValueError, TypeError):
67 + except (ValueError, TypeError):
68 |     pass
   |
```

<!-- fmt:off -->

```py
try:
    pas
# snapshot: duplicate-handler-exception
except(re.error, re.error):
    p

```

```snapshot
error[B014]: Exception handler with duplicate exception: `re.error`
  --> src/mdtest_snippet.py:72:7
   |
72 | except(re.error, re.error):
   |       ^^^^^^^^^^^^^^^^^^^^
help: De-duplicate exceptions
   |
71 | # snapshot: duplicate-handler-exception
   - except(re.error, re.error):
72 + except re.error:
73 |     p
   |
```

<!-- fmt:on -->

A multiline rewrite that removes an intervening comment is unsafe.

```py
try:
    pass
# snapshot: duplicate-handler-exception
except (
    ValueError,
    ValueError,
    # text
    TypeError,
):
    pass
```

```snapshot
error[B014]: Exception handler with duplicate exception: `ValueError`
  --> src/mdtest_snippet.py:78:8
   |
78 |   except (
   |  ________^
79 | |     ValueError,
80 | |     ValueError,
81 | |     # text
82 | |     TypeError,
83 | | ):
   | |_^
help: De-duplicate exceptions
   |
77 | # snapshot: duplicate-handler-exception
   - except (
   -     ValueError,
   -     ValueError,
   -     # text
   -     TypeError,
   - ):
78 + except (ValueError, TypeError):
79 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Non-name exception expressions

```py
errors = (TypeError,)

try:
    pass
# snapshot: duplicate-handler-exception
except (ValueError, ValueError, errors[0]):
    pass

try:
    pass
# snapshot: duplicate-handler-exception
except (errors[0], ValueError, ValueError):
    pass
```

```snapshot
error[B014]: Exception handler with duplicate exception: `ValueError`
 --> src/mdtest_snippet.py:6:8
  |
6 | except (ValueError, ValueError, errors[0]):
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: De-duplicate exceptions
  |
5 | # snapshot: duplicate-handler-exception
  - except (ValueError, ValueError, errors[0]):
6 + except (ValueError, errors[0]):
7 |     pass
  |


error[B014]: Exception handler with duplicate exception: `ValueError`
  --> src/mdtest_snippet.py:12:8
   |
12 | except (errors[0], ValueError, ValueError):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: De-duplicate exceptions
   |
11 | # snapshot: duplicate-handler-exception
   - except (errors[0], ValueError, ValueError):
12 + except (errors[0], ValueError):
13 |     pass
   |
```
