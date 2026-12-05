# `suppressible-exception` (`SIM105`)

```toml
target-version = "py315"
lint.select = ["SIM105"]
```

## Add an import after an existing import

A `try`/`except` that only suppresses an exception can be replaced with `contextlib.suppress`. The
unsafe fix adds the import after the existing import.

```py
"""Case: There's a random import, so it should add `contextlib` after it."""

import math

# snapshot: suppressible-exception
try:
    math.sqrt(-1)
except ValueError:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError)` instead of `try`-`except`-`pass`
 --> src/mdtest_snippet.py:6:1
  |
6 | / try:
7 | |     math.sqrt(-1)
8 | | except ValueError:
9 | |     pass
  | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError): ...`
  |
3 | import math
4 + import contextlib
5 |
6 | # snapshot: suppressible-exception
  - try:
7 + with contextlib.suppress(ValueError):
8 |     math.sqrt(-1)
  - except ValueError:
  -     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

## Reuse an existing import

When `contextlib` is already imported before the handler, the unsafe fix reuses it.

```py
"""Case: `contextlib` already imported."""

import contextlib


def foo():
    pass


# snapshot: suppressible-exception
try:
    foo()
except ValueError:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:11:1
   |
11 | / try:
12 | |     foo()
13 | | except ValueError:
14 | |     pass
   | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError): ...`
   |
10 | # snapshot: suppressible-exception
   - try:
11 + with contextlib.suppress(ValueError):
12 |     foo()
   - except ValueError:
   -     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Import after the use

Ruff reports the handler but offers no fix when `contextlib` is imported later in the file.

```py
"""Case: `contextlib` is imported after the call site."""


def foo():
    pass


def bar():
    # snapshot: suppressible-exception
    try:
        foo()
    except ValueError:
        pass


import contextlib
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:10:5
   |
10 | /     try:
11 | |         foo()
12 | |     except ValueError:
13 | |         pass
   | |____________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError): ...`
```

## Add an import before the first definition

A missing `contextlib` import is inserted at the start of the module. The unsafe fix handles ordinary exceptions, tuples, aliases, bare handlers, and qualified exception names.

```py
def foo():
    pass
```

```py
# snapshot: suppressible-exception
try:
    foo()
except ValueError:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError)` instead of `try`-`except`-`pass`
 --> src/mdtest_snippet.py:4:1
  |
4 | / try:
5 | |     foo()
6 | | except ValueError:
7 | |     pass
  | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError): ...`
  |
1 + import contextlib
2 | def foo():
3 |     pass
4 | # snapshot: suppressible-exception
  - try:
5 + with contextlib.suppress(ValueError):
6 |     foo()
  - except ValueError:
  -     pass
7 | # snapshot: suppressible-exception
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: suppressible-exception
try:
    foo()
except (ValueError, OSError):
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError, OSError)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:9:1
   |
 9 | / try:
10 | |     foo()
11 | | except (ValueError, OSError):
12 | |     pass
   | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError, OSError): ...`
   |
1  + import contextlib
2  | def foo():
--------------------------------------------------------------------------------
9  | # snapshot: suppressible-exception
   - try:
10 + with contextlib.suppress(ValueError, OSError):
11 |     foo()
   - except (ValueError, OSError):
   -     pass
12 | # snapshot: suppressible-exception
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: suppressible-exception
try:
    foo()
except (ValueError, OSError) as e:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError, OSError)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:14:1
   |
14 | / try:
15 | |     foo()
16 | | except (ValueError, OSError) as e:
17 | |     pass
   | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError, OSError): ...`
   |
1  + import contextlib
2  | def foo():
--------------------------------------------------------------------------------
14 | # snapshot: suppressible-exception
   - try:
15 + with contextlib.suppress(ValueError, OSError):
16 |     foo()
   - except (ValueError, OSError) as e:
   -     pass
17 | # snapshot: suppressible-exception
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: suppressible-exception
try:
    foo()
except:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(BaseException)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:19:1
   |
19 | / try:
20 | |     foo()
21 | | except:
22 | |     pass
   | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(BaseException): ...`
   |
1  + import contextlib
2  | def foo():
--------------------------------------------------------------------------------
19 | # snapshot: suppressible-exception
   - try:
20 + with contextlib.suppress(BaseException):
21 |     foo()
   - except:
   -     pass
22 | # snapshot: suppressible-exception
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: suppressible-exception
try:
    foo()
except (a.Error, b.Error):
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(a.Error, b.Error)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:24:1
   |
24 | / try:
25 | |     foo()
26 | | except (a.Error, b.Error):
27 | |     pass
   | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(a.Error, b.Error): ...`
   |
1  + import contextlib
2  | def foo():
--------------------------------------------------------------------------------
24 | # snapshot: suppressible-exception
   - try:
25 + with contextlib.suppress(a.Error, b.Error):
26 |     foo()
   - except (a.Error, b.Error):
   -     pass
27 | # OK
   |
note: This is an unsafe fix and may change runtime behavior
```

A handler with additional behavior, an `else` or `finally` clause, multiple statements, or a loop is accepted. A `return` also prevents the rewrite.

```py
# OK
try:
    foo()
except ValueError:
    print("foo")
except OSError:
    pass

# OK
try:
    foo()
except ValueError:
    pass
else:
    print("bar")

# OK
try:
    foo()
except ValueError:
    pass
finally:
    print("bar")

# OK
try:
    foo()
    foo()
except ValueError:
    pass

# OK
try:
    for i in range(3):
        foo()
except ValueError:
    pass


def bar():
    # OK
    try:
        return foo()
    except ValueError:
        pass
```

An ellipsis handler is rewritten when the protected statement is an expression.

```py
def with_ellipsis():
    # snapshot: suppressible-exception
    try:
        foo()
    except ValueError:
        ...
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:75:5
   |
75 | /     try:
76 | |         foo()
77 | |     except ValueError:
78 | |         ...
   | |___________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError): ...`
   |
1  + import contextlib
2  | def foo():
--------------------------------------------------------------------------------
75 |     # snapshot: suppressible-exception
   -     try:
76 +     with contextlib.suppress(ValueError):
77 |         foo()
   -     except ValueError:
   -         ...
78 | def with_ellipsis_and_return():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def with_ellipsis_and_return():
    # OK
    try:
        return foo()
    except ValueError:
        ...
```

A trailing comment on the handler prevents a fix.

```py
def with_comment():
    # snapshot: suppressible-exception
    try:
        foo()
    except (ValueError, OSError):
        pass  # Trailing comment.
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError, OSError)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:87:5
   |
87 | /     try:
88 | |         foo()
89 | |     except (ValueError, OSError):
90 | |         pass  # Trailing comment.
   | |____________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError, OSError): ...`
```

Invalid exception expressions are accepted.

```py
try:
    print()
except ("not", "an", "exception"):
    pass

try:
    print()
except "not an exception":
    pass
```

Semicolons and explicit continuations are preserved when replacing a handler. This is a regression test for [#7123](https://github.com/astral-sh/ruff/issues/7123).

<!-- fmt:off -->

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7123
def write_models(directory, Models):
    # snapshot: suppressible-exception
    try:
        os.makedirs(model_dir);
    except OSError:
        pass;

    # snapshot: suppressible-exception
    try: os.makedirs(model_dir);
    except OSError:
        pass;

    # snapshot: suppressible-exception
    try: os.makedirs(model_dir);
    except OSError:
        pass; \
            \
            #
```

```snapshot
error[SIM105]: Use `contextlib.suppress(OSError)` instead of `try`-`except`-`pass`
   --> src/mdtest_snippet.py:103:5
    |
103 | /     try:
104 | |         os.makedirs(model_dir);
105 | |     except OSError:
106 | |         pass;
    | |____________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(OSError): ...`
    |
1   + import contextlib
2   | def foo():
--------------------------------------------------------------------------------
103 |     # snapshot: suppressible-exception
    -     try:
104 +     with contextlib.suppress(OSError):
105 |         os.makedirs(model_dir);
    -     except OSError:
    -         pass;
106 |
    |
note: This is an unsafe fix and may change runtime behavior


error[SIM105]: Use `contextlib.suppress(OSError)` instead of `try`-`except`-`pass`
   --> src/mdtest_snippet.py:109:5
    |
109 | /     try: os.makedirs(model_dir);
110 | |     except OSError:
111 | |         pass;
    | |____________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(OSError): ...`
    |
1   + import contextlib
2   | def foo():
--------------------------------------------------------------------------------
109 |     # snapshot: suppressible-exception
    -     try: os.makedirs(model_dir);
    -     except OSError:
    -         pass;
110 +     with contextlib.suppress(OSError): os.makedirs(model_dir);
111 |
    |
note: This is an unsafe fix and may change runtime behavior


error[SIM105]: Use `contextlib.suppress(OSError)` instead of `try`-`except`-`pass`
   --> src/mdtest_snippet.py:114:5
    |
114 | /     try: os.makedirs(model_dir);
115 | |     except OSError:
116 | |         pass; \
    | |____________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(OSError): ...`
    |
1   + import contextlib
2   | def foo():
--------------------------------------------------------------------------------
114 |     # snapshot: suppressible-exception
    -     try: os.makedirs(model_dir);
    -     except OSError:
    -         pass; \
115 +     with contextlib.suppress(OSError): os.makedirs(model_dir);
116 |             \
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

An empty exception tuple becomes `suppress()`; an explicit shadowed `BaseException` remains the argument. See [#18209](https://github.com/astral-sh/ruff/issues/18209).

```py
# Regression tests for: https://github.com/astral-sh/ruff/issues/18209
# snapshot: suppressible-exception
try:
    1 / 0
except ():
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress()` instead of `try`-`except`-`pass`
   --> src/mdtest_snippet.py:121:1
    |
121 | / try:
122 | |     1 / 0
123 | | except ():
124 | |     pass
    | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(): ...`
    |
1   + import contextlib
2   | def foo():
--------------------------------------------------------------------------------
121 | # snapshot: suppressible-exception
    - try:
122 + with contextlib.suppress():
123 |     1 / 0
    - except ():
    -     pass
124 | BaseException = ValueError
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
BaseException = ValueError
# snapshot: suppressible-exception
try:
    int("a")
except BaseException:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(BaseException)` instead of `try`-`except`-`pass`
   --> src/mdtest_snippet.py:127:1
    |
127 | / try:
128 | |     int("a")
129 | | except BaseException:
130 | |     pass
    | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(BaseException): ...`
    |
1   + import contextlib
2   | def foo():
--------------------------------------------------------------------------------
127 | # snapshot: suppressible-exception
    - try:
128 + with contextlib.suppress(BaseException):
129 |     int("a")
    - except BaseException:
    -     pass
    |
note: This is an unsafe fix and may change runtime behavior
```

## Python 3.11 exception groups

```toml
target-version = "py311"
lint.select = ["SIM105"]
```

The ordinary `except` handler is reported in both versions. The `except*` handler is reported starting with Python 3.12.

```py
"""Case: except* and except with py311 and higher"""

# SIM105
try:
    pass
except* ValueError:
    pass

# snapshot: suppressible-exception
try:
    pass
except ValueError:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError)` instead of `try`-`except`-`pass`
  --> src/mdtest_snippet.py:10:1
   |
10 | / try:
11 | |     pass
12 | | except ValueError:
13 | |     pass
   | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError): ...`
   |
3  | # SIM105
4  + import contextlib
5  | try:
--------------------------------------------------------------------------------
10 | # snapshot: suppressible-exception
   - try:
11 + with contextlib.suppress(ValueError):
12 |     pass
   - except ValueError:
   -     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Python 3.12 exception groups

```toml
target-version = "py312"
lint.select = ["SIM105"]
```

The ordinary `except` handler is reported in both versions. The `except*` handler is reported starting with Python 3.12.

```py
"""Case: except* and except with py311 and higher"""

# snapshot: suppressible-exception
try:
    pass
except* ValueError:
    pass

# error: [suppressible-exception]
try:
    pass
except ValueError:
    pass
```

```snapshot
error[SIM105]: Use `contextlib.suppress(ValueError)` instead of `try`-`except`-`pass`
 --> src/mdtest_snippet.py:4:1
  |
4 | / try:
5 | |     pass
6 | | except* ValueError:
7 | |     pass
  | |________^
help: Replace `try`-`except`-`pass` with `with contextlib.suppress(ValueError): ...`
  |
3 | # snapshot: suppressible-exception
  - try:
  -     pass
  - except* ValueError:
4 + import contextlib
5 + with contextlib.suppress(ValueError):
6 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```
