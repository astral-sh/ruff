# `os-error-alias` (`UP024`)

```toml
target-version = "py315"
lint.select = ["UP024"]
lint.preview = false
```

## Aliased errors in exception tuples

Ruff consolidates aliases of `OSError` in exception-handler tuples and preserves unrelated exception types.

```py
import mmap, socket, select

try:
    pass
# snapshot: os-error-alias
except (OSError, mmap.error, IOError):
    pass
# snapshot: os-error-alias
except (OSError, socket.error, KeyError):
    pass
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
 --> src/mdtest_snippet.py:6:8
  |
6 | except (OSError, mmap.error, IOError):
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with builtin `OSError`
  |
5 | # snapshot: os-error-alias
  - except (OSError, mmap.error, IOError):
6 + except OSError:
7 |     pass
  |


error[UP024]: Replace aliased errors with `OSError`
 --> src/mdtest_snippet.py:9:8
  |
9 | except (OSError, socket.error, KeyError):
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with builtin `OSError`
   |
8  | # snapshot: os-error-alias
   - except (OSError, socket.error, KeyError):
9  + except (OSError, KeyError):
10 |     pass
   |
```

```py
try:
    pass
# snapshot: os-error-alias
except (
    OSError,
    select.error,
    IOError,
):
    pass
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:14:8
   |
14 |   except (
   |  ________^
15 | |     OSError,
16 | |     select.error,
17 | |     IOError,
18 | | ):
   | |_^
help: Replace with builtin `OSError`
   |
13 | # snapshot: os-error-alias
   - except (
   -     OSError,
   -     select.error,
   -     IOError,
   - ):
14 + except OSError:
15 |     pass
   |
```

## Raised error aliases

Qualified standard-library error aliases can be replaced with `OSError`. Unrelated exceptions and relative imports are not reported.

```py
# These should not change
raise ValueError
raise ValueError(1)

from .mmap import error

raise error

# Testing the modules
import socket, mmap, select, resource

# snapshot: os-error-alias
raise socket.error
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:13:7
   |
13 | raise socket.error
   |       ^^^^^^^^^^^^
help: Replace `socket.error` with builtin `OSError`
   |
12 | # snapshot: os-error-alias
   - raise socket.error
13 + raise OSError
14 | # snapshot: os-error-alias
   |
```

```py
# snapshot: os-error-alias
raise mmap.error
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:15:7
   |
15 | raise mmap.error
   |       ^^^^^^^^^^
help: Replace `mmap.error` with builtin `OSError`
   |
14 | # snapshot: os-error-alias
   - raise mmap.error
15 + raise OSError
16 | # snapshot: os-error-alias
   |
```

```py
# snapshot: os-error-alias
raise select.error
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:17:7
   |
17 | raise select.error
   |       ^^^^^^^^^^^^
help: Replace `select.error` with builtin `OSError`
   |
16 | # snapshot: os-error-alias
   - raise select.error
17 + raise OSError
18 | # snapshot: os-error-alias
   |
```

```py
# snapshot: os-error-alias
raise resource.error
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:19:7
   |
19 | raise resource.error
   |       ^^^^^^^^^^^^^^
help: Replace `resource.error` with builtin `OSError`
   |
18 | # snapshot: os-error-alias
   - raise resource.error
19 + raise OSError
20 | # snapshot: os-error-alias
   |
```

Calls retain their arguments when the exception class is replaced.

```py
# snapshot: os-error-alias
raise socket.error()
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise mmap.error(1)
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise select.error(1, 2)
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise resource.error(1, "strerror", "filename")
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:21:7
   |
21 | raise socket.error()
   |       ^^^^^^^^^^^^
help: Replace `socket.error` with builtin `OSError`
   |
20 | # snapshot: os-error-alias
   - raise socket.error()
21 + raise OSError()
22 | # error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
   |
```

```py
# snapshot: os-error-alias
raise socket.error(
    1,
    2,
    3,
)
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:29:7
   |
29 | raise socket.error(
   |       ^^^^^^^^^^^^
help: Replace `socket.error` with builtin `OSError`
   |
28 | # snapshot: os-error-alias
   - raise socket.error(
29 + raise OSError(
30 |     1,
   |
```

A directly imported alias resolves to the same builtin exception class.

```py
from mmap import error

# snapshot: os-error-alias
raise error
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:37:7
   |
37 | raise error
   |       ^^^^^
help: Replace `error` with builtin `OSError`
   |
36 | # snapshot: os-error-alias
   - raise error
37 + raise OSError
38 | from socket import error
   |
```

```py
from socket import error

# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise error(1)

from select import error

# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise error(1, 2)

from resource import error

# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise error(1, "strerror", "filename")
```

Legacy builtin exception names also resolve to `OSError`.

```py
# Testing the names
# snapshot: os-error-alias
raise EnvironmentError
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:54:7
   |
54 | raise EnvironmentError
   |       ^^^^^^^^^^^^^^^^
help: Replace `EnvironmentError` with builtin `OSError`
   |
53 | # snapshot: os-error-alias
   - raise EnvironmentError
54 + raise OSError
55 | # snapshot: os-error-alias
   |
```

```py
# snapshot: os-error-alias
raise IOError
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:56:7
   |
56 | raise IOError
   |       ^^^^^^^
help: Replace `IOError` with builtin `OSError`
   |
55 | # snapshot: os-error-alias
   - raise IOError
56 + raise OSError
57 | # snapshot: os-error-alias
   |
```

```py
# snapshot: os-error-alias
raise WindowsError
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:58:7
   |
58 | raise WindowsError
   |       ^^^^^^^^^^^^
help: Replace `WindowsError` with builtin `OSError`
   |
57 | # snapshot: os-error-alias
   - raise WindowsError
58 + raise OSError
59 | # snapshot: os-error-alias
   |
```

```py
# snapshot: os-error-alias
raise EnvironmentError()
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise IOError(1)
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise WindowsError(1, 2)
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:60:7
   |
60 | raise EnvironmentError()
   |       ^^^^^^^^^^^^^^^^
help: Replace `EnvironmentError` with builtin `OSError`
   |
59 | # snapshot: os-error-alias
   - raise EnvironmentError()
60 + raise OSError()
61 | # error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
   |
```

```py
# snapshot: os-error-alias
raise EnvironmentError(
    1,
    2,
    3,
)
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:66:7
   |
66 | raise EnvironmentError(
   |       ^^^^^^^^^^^^^^^^
help: Replace `EnvironmentError` with builtin `OSError`
   |
65 | # snapshot: os-error-alias
   - raise EnvironmentError(
66 + raise OSError(
67 |     1,
   |
```

```py
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise WindowsError
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise EnvironmentError(1)
# error: 7 [os-error-alias] "Replace aliased errors with `OSError`"
raise IOError(1, 2)
```

## An unrelated exception

A user-defined exception class is not an `OSError` alias.

```py
class SocketError(Exception):
    pass


try:
    raise SocketError()
except SocketError:
    pass
```

## An alias alongside another exception

Replacing a recognized alias preserves another exception in the same handler tuple.

```py
import socket

from kombu import Connection, exceptions

try:
    conn = Connection(settings.CELERY_BROKER_URL)
    conn.ensure_connection(max_retries=2)
    conn._close()
# snapshot: os-error-alias
except (socket.error, exceptions.OperationalError):
    return HttpResponseServerError("cache: cannot connect to broker.")
```

```snapshot
error[UP024]: Replace aliased errors with `OSError`
  --> src/mdtest_snippet.py:10:8
   |
10 | except (socket.error, exceptions.OperationalError):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with builtin `OSError`
   |
9  | # snapshot: os-error-alias
   - except (socket.error, exceptions.OperationalError):
10 + except (OSError, exceptions.OperationalError):
11 |     return HttpResponseServerError("cache: cannot connect to broker.")
   |
```
