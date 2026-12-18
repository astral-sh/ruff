# `catch-exception-or-base-exception` (`BLE001`)

```toml
target-version = "py315"
lint.select = ["BLE001"]
```

## Reraising and nested handlers

Catching `Exception` or `BaseException` is allowed when the handler reraises the caught exception.
A narrower handler is allowed too.

```py
try:
    pass
except ValueError:
    pass
except Exception as e:
    raise e
finally:
    pass

```

```py
try:
    pass
except BaseException as e:
    raise e
except TypeError:
    pass
else:
    pass

```

A broad handler that does not reraise is reported, even when another handler reraises.

```py
try:
    pass
except Exception as e:
    raise e
except BaseException:  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `BaseException`
  --> src/mdtest_snippet.py:23:8
   |
23 | except BaseException:  # snapshot: catch-exception-or-base-exception
   |        ^^^^^^^^^^^^^
```

```py
try:
    pass
except Exception:  # snapshot: catch-exception-or-base-exception
    pass
finally:
    try:
        pass
    except BaseException as e:
        raise e

```

```snapshot
error[BLE001]: Do not catch blind exception: `Exception`
  --> src/mdtest_snippet.py:28:8
   |
28 | except Exception:  # snapshot: catch-exception-or-base-exception
   |        ^^^^^^^^^
```

Reraising inside a nested `try` does not count as reraising from the surrounding handler. A nested
handler is checked separately.

```py
try:
    pass
except Exception as e:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    try:
        raise e
    except BaseException:  # snapshot: catch-exception-or-base-exception
        pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `BaseException`
  --> src/mdtest_snippet.py:41:12
   |
41 |     except BaseException:  # snapshot: catch-exception-or-base-exception
   |            ^^^^^^^^^^^^^
```

```py
try:
    try:
        pass
    except BaseException as e:
        raise e
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    pass

```

Raising a different name does not propagate the caught exception.

```py
try:
    pass
except Exception as e:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    raise bad
except BaseException:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `BaseException`"
    pass

```

A handler may raise another exception with the caught exception as its cause, or reraise the
caught exception with a different cause, including `None`.

```py
try:
    ...
except Exception as e:
    raise ValueError from e

```

```py
try:
    ...
except Exception as e:
    raise e from ValueError("hello")

```

```py
try:
    pass
except BaseException as e:
    raise e from None

```

## Logging exception information

Logging without exception information does not justify a broad handler. This includes an omitted,
`False`, or `None` value for `exc_info`.

```py
import logging

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    logging.error("...")

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    logging.error("...", exc_info=False)

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    logging.error("...", exc_info=None)

```

`logging.exception` and logging calls with `exc_info=True` preserve the exception information.

```py
try:
    pass
except Exception:
    logging.exception("...")  # ok

```

```py
try:
    pass
except Exception:
    logging.error("...", exc_info=True)  # ok

```

The same distinction applies to directly imported logging functions.

```py
from logging import critical, error, exception

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    error("...")

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    error("...", exc_info=False)

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    error("...", exc_info=None)

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    critical("...")

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    critical("...", exc_info=False)

```

```py
try:
    pass
except Exception:  # error: 8 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    critical("...", exc_info=None)

```

```py
try:
    pass
except Exception:
    exception("...")  # ok

```

```py
try:
    pass
except Exception:
    error("...", exc_info=True)  # ok

```

```py
try:
    pass
except Exception:
    critical("...", exc_info=True)  # ok

```

Logging an exception inside conditional branches also counts.

```py
try:
    pass
except Exception:
    if True:
        exception("An error occurred")
    else:
        exception("An error occurred")

```

Logging exception information also exempts a handler that catches a tuple containing a broad exception.

```py
try:
    pass
except (Exception, ValueError):
    critical("...", exc_info=True)  # ok

```

Other logging levels and an exception object passed as `exc_info` are accepted.

```py
try:
    pass
except Exception as e:
    logging.error("...", exc_info=e)  # ok

```

```py
try:
    pass
except Exception as e:
    logging.debug("...", exc_info=e)  # ok

```

```py
try:
    pass
except Exception:
    logging.info("...", exc_info=True)  # ok

```

```py
try:
    pass
except Exception as e:
    logging.warn("...", exc_info=e)  # ok

```

```py
try:
    pass
except Exception:
    logging.warning("...", exc_info=True)  # ok

```

```py
try:
    pass
except Exception as e:
    logging.log(logging.INFO, "...", exc_info=e)  # ok

```

## Exception tuples

A tuple is reported when it contains a broad exception. The diagnostic highlights the broad
member, whether it appears alone, first, or later in the tuple.

```py
try:
    pass
except (Exception,):  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `Exception`
 --> src/mdtest_snippet.py:3:9
  |
3 | except (Exception,):  # snapshot: catch-exception-or-base-exception
  |         ^^^^^^^^^
```

```py
try:
    pass
except (Exception, ValueError):  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `Exception`
 --> src/mdtest_snippet.py:8:9
  |
8 | except (Exception, ValueError):  # snapshot: catch-exception-or-base-exception
  |         ^^^^^^^^^
```

```py
try:
    pass
except (ValueError, Exception):  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `Exception`
  --> src/mdtest_snippet.py:13:21
   |
13 | except (ValueError, Exception):  # snapshot: catch-exception-or-base-exception
   |                     ^^^^^^^^^
```

```py
try:
    pass
except (ValueError, Exception) as e:  # error: 21 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    print(e)

```

```py
try:
    pass
except (BaseException, TypeError):  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `BaseException`
  --> src/mdtest_snippet.py:23:9
   |
23 | except (BaseException, TypeError):  # snapshot: catch-exception-or-base-exception
   |         ^^^^^^^^^^^^^
```

```py
try:
    pass
except (TypeError, BaseException):  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `BaseException`
  --> src/mdtest_snippet.py:28:20
   |
28 | except (TypeError, BaseException):  # snapshot: catch-exception-or-base-exception
   |                    ^^^^^^^^^^^^^
```

Only the first broad member is reported when a tuple contains both broad exception types.

```py
try:
    pass
except (Exception, BaseException):  # error: 9 [catch-exception-or-base-exception] "Do not catch blind exception: `Exception`"
    pass

```

```py
try:
    pass
except (BaseException, Exception):  # error: 9 [catch-exception-or-base-exception] "Do not catch blind exception: `BaseException`"
    pass

```

Nested tuples are searched recursively.

```py
try:
    pass
except ((Exception, ValueError), TypeError):  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `Exception`
  --> src/mdtest_snippet.py:43:10
   |
43 | except ((Exception, ValueError), TypeError):  # snapshot: catch-exception-or-base-exception
   |          ^^^^^^^^^
```

```py
try:
    pass
except (ValueError, (BaseException, TypeError)):  # snapshot: catch-exception-or-base-exception
    pass

```

```snapshot
error[BLE001]: Do not catch blind exception: `BaseException`
  --> src/mdtest_snippet.py:48:22
   |
48 | except (ValueError, (BaseException, TypeError)):  # snapshot: catch-exception-or-base-exception
   |                      ^^^^^^^^^^^^^
```

Tuples containing only narrower exceptions are accepted. A broad member is also accepted when
the handler reraises the caught exception.

```py
try:
    pass
except (ValueError, TypeError):
    pass

```

```py
try:
    pass
except (OSError, FileNotFoundError):
    pass

```

```py
try:
    pass
except (OSError, FileNotFoundError) as e:
    print(e)

```

```py
try:
    pass
except (Exception, ValueError):
    raise

```

```py
try:
    pass
except (Exception, ValueError) as e:
    raise e

```
