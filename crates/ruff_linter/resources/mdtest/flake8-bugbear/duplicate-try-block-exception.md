# `duplicate-try-block-exception` (`B025`)

```toml
target-version = "py315"
lint.select = ["B025"]
```

## Repeated handlers

A later handler for an exception already caught by the same `try` is unreachable for that
exception. A single handler and a `finally` clause do not repeat it.

```py
import pickle

try:
    a = 1
except ValueError:
    a = 2
finally:
    a = 3

try:
    a = 1
except ValueError:
    a = 2
except ValueError:  # snapshot: duplicate-try-block-exception
    a = 2
```

```snapshot
error[B025]: try-except block with duplicate exception `ValueError`
  --> src/mdtest_snippet.py:14:8
   |
14 | except ValueError:  # snapshot: duplicate-try-block-exception
   |        ^^^^^^^^^^
```

Qualified exception names are recognized across intervening handlers, and tuple members are
checked individually.

```py
try:
    a = 1
except pickle.PickleError:
    a = 2
except ValueError:
    a = 2
except pickle.PickleError:  # snapshot: duplicate-try-block-exception
    a = 2

try:
    a = 1
except (ValueError, TypeError):
    a = 2
except ValueError:  # snapshot: duplicate-try-block-exception
    a = 2
except (OSError, TypeError):  # snapshot: duplicate-try-block-exception
    a = 2
```

```snapshot
error[B025]: try-except block with duplicate exception `pickle.PickleError`
  --> src/mdtest_snippet.py:22:8
   |
22 | except pickle.PickleError:  # snapshot: duplicate-try-block-exception
   |        ^^^^^^^^^^^^^^^^^^


error[B025]: try-except block with duplicate exception `ValueError`
  --> src/mdtest_snippet.py:29:8
   |
29 | except ValueError:  # snapshot: duplicate-try-block-exception
   |        ^^^^^^^^^^


error[B025]: try-except block with duplicate exception `TypeError`
  --> src/mdtest_snippet.py:31:18
   |
31 | except (OSError, TypeError):  # snapshot: duplicate-try-block-exception
   |                  ^^^^^^^^^
```

Exception-group handlers use the same check and report a distinct `try-except*` message.

```py
try:
    a = 1
except* ValueError:
    a = 2
except* ValueError:  # snapshot: duplicate-try-block-exception
    a = 2

try:
    a = 1
except* pickle.PickleError:
    a = 2
except* ValueError:
    a = 2
except* pickle.PickleError:  # snapshot: duplicate-try-block-exception
    a = 2

try:
    a = 1
except* (ValueError, TypeError):
    a = 2
except* ValueError:  # snapshot: duplicate-try-block-exception
    a = 2
except* (OSError, TypeError):  # snapshot: duplicate-try-block-exception
    a = 2
```

```snapshot
error[B025]: try-except* block with duplicate exception `ValueError`
  --> src/mdtest_snippet.py:37:9
   |
37 | except* ValueError:  # snapshot: duplicate-try-block-exception
   |         ^^^^^^^^^^


error[B025]: try-except* block with duplicate exception `pickle.PickleError`
  --> src/mdtest_snippet.py:46:9
   |
46 | except* pickle.PickleError:  # snapshot: duplicate-try-block-exception
   |         ^^^^^^^^^^^^^^^^^^


error[B025]: try-except* block with duplicate exception `ValueError`
  --> src/mdtest_snippet.py:53:9
   |
53 | except* ValueError:  # snapshot: duplicate-try-block-exception
   |         ^^^^^^^^^^


error[B025]: try-except* block with duplicate exception `TypeError`
  --> src/mdtest_snippet.py:55:19
   |
55 | except* (OSError, TypeError):  # snapshot: duplicate-try-block-exception
   |                   ^^^^^^^^^
```
