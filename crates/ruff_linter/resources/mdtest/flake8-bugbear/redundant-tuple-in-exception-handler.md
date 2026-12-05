# `redundant-tuple-in-exception-handler` (`B013`)

```toml
target-version = "py315"
lint.select = ["B013"]
```

## Singleton exception tuples

A one-item exception tuple can be replaced by the exception itself. Multiple exceptions and
starred exception collections are left unchanged. The fix also supplies spacing when `except`
immediately precedes the tuple.

<!-- fmt:off -->

```py
retriable_exceptions = (FileExistsError, FileNotFoundError)

try:
    pass
# snapshot: redundant-tuple-in-exception-handler
except (ValueError,):
    pass
except AttributeError:
    pass
except (ImportError, TypeError):
    pass
except (*retriable_exceptions,):
    pass
# snapshot: redundant-tuple-in-exception-handler
except(ValueError,):
    pass

```

```snapshot
error[B013]: A length-one tuple literal is redundant in exception handlers
 --> src/mdtest_snippet.py:6:8
  |
6 | except (ValueError,):
  |        ^^^^^^^^^^^^^
help: Replace with `except ValueError`
  |
5 | # snapshot: redundant-tuple-in-exception-handler
  - except (ValueError,):
6 + except ValueError:
7 |     pass
  |


error[B013]: A length-one tuple literal is redundant in exception handlers
  --> src/mdtest_snippet.py:15:7
   |
15 | except(ValueError,):
   |       ^^^^^^^^^^^^^
help: Replace with `except ValueError`
   |
14 | # snapshot: redundant-tuple-in-exception-handler
   - except(ValueError,):
15 + except ValueError:
16 |     pass
   |
```

<!-- fmt:on -->

```py
list_exceptions = [FileExistsError, FileNotFoundError]

try:
    pass
except (*list_exceptions,):
    pass
```

Removing a comment from a multiline tuple makes the fix unsafe.

```py
try:
    ...
# snapshot: redundant-tuple-in-exception-handler
except (
    ValueError,
    # text
):
    ...
```

```snapshot
error[B013]: A length-one tuple literal is redundant in exception handlers
  --> src/mdtest_snippet.py:27:8
   |
27 |   except (
   |  ________^
28 | |     ValueError,
29 | |     # text
30 | | ):
   | |_^
help: Replace with `except ValueError`
   |
26 | # snapshot: redundant-tuple-in-exception-handler
   - except (
   -     ValueError,
   -     # text
   - ):
27 + except ValueError:
28 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```
