# `except-with-non-exception-classes` (`B030`)

```toml
target-version = "py315"
lint.select = ["B030"]
```

## Invalid exception expressions

An exception handler must name an exception class or a tuple of exception classes. Ruff highlights
the invalid element, including a nested tuple that cannot itself be an exception class. Unpacking
a collection does not make a nested tuple valid.

```py
try:
    pass
# snapshot: except-with-non-exception-classes
except 1:
    pass

try:
    pass
# snapshot: except-with-non-exception-classes
except (1, ValueError):
    pass

try:
    pass
# snapshot: except-with-non-exception-classes
except (ValueError, (RuntimeError, (KeyError, TypeError))):
    pass

try:
    pass
# snapshot: except-with-non-exception-classes
except (ValueError, *(RuntimeError, (KeyError, TypeError))):
    pass


try:
    pass
# snapshot: except-with-non-exception-classes
except (*a, *(RuntimeError, (KeyError, TypeError))):
    pass


try:
    pass
# snapshot: except-with-non-exception-classes
except* a + (RuntimeError, (KeyError, TypeError)):
    pass
```

```snapshot
error[B030]: `except` handlers should only be exception classes or tuples of exception classes
 --> src/mdtest_snippet.py:4:8
  |
4 | except 1:
  |        ^


error[B030]: `except` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:10:9
   |
10 | except (1, ValueError):
   |         ^


error[B030]: `except` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:16:21
   |
16 | except (ValueError, (RuntimeError, (KeyError, TypeError))):
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B030]: `except` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:22:37
   |
22 | except (ValueError, *(RuntimeError, (KeyError, TypeError))):
   |                                     ^^^^^^^^^^^^^^^^^^^^^


error[B030]: `except` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:29:29
   |
29 | except (*a, *(RuntimeError, (KeyError, TypeError))):
   |                             ^^^^^^^^^^^^^^^^^^^^^


error[B030]: `except*` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:36:28
   |
36 | except* a + (RuntimeError, (KeyError, TypeError)):
   |                            ^^^^^^^^^^^^^^^^^^^^^
```

## Unpacking and computed collections

Unpacked names and unpacked collections of exception classes are allowed. An unknown call or a
concatenation may also produce an appropriate collection at runtime, so these examples are not
reported.

```py
try:
    pass
except (ValueError, *(RuntimeError, TypeError)):  # OK
    pass

try:
    pass
except (ValueError, *[RuntimeError, *(TypeError,)]):  # OK
    pass


try:
    pass
except (*a, *b):  # OK
    pass


try:
    pass
except (*a, *(RuntimeError, TypeError)):  # OK
    pass


try:
    pass
except (*a, *(b, c)):  # OK
    pass


try:
    pass
except (*a, *(*b, *c)):  # OK
    pass


def what_to_catch():
    return ...


try:
    pass
except what_to_catch():  # OK
    pass


try:
    pass
except (a, b) + (c, d):  # OK
    pass


try:
    pass
except* (a, b) + (c, d):  # OK
    pass


try:
    pass
except* (a, (b) + (c)):  # OK
    pass


try:
    pass
except (a, b) + (c, d) + (e, f):  # OK
    pass


try:
    pass
except a + (b, c):  # OK
    pass


try:
    pass
except (ValueError, *(RuntimeError, TypeError), *((ArithmeticError,) + (EOFError,))):
    pass


try:
    pass
except ((a, b) + (c, d)) + ((e, f) + (g)):  # OK
    pass
```

## Other operators and exception groups

Tuple multiplication is not a recognized handler expression. Exception-group handlers receive the
corresponding `except*` message and highlight the same invalid literal, nested tuple or operator
expression.

```py
try:
    pass
# snapshot: except-with-non-exception-classes
except (a, b) * (c, d):
    pass

try:
    pass
# snapshot: except-with-non-exception-classes
except* 1:
    pass

try:
    pass
# snapshot: except-with-non-exception-classes
except* (1, ValueError):
    pass

try:
    pass
# snapshot: except-with-non-exception-classes
except* (ValueError, (RuntimeError, (KeyError, TypeError))):
    pass

try:
    pass
# snapshot: except-with-non-exception-classes
except* (a, b) * (c, d):
    pass
```

```snapshot
error[B030]: `except` handlers should only be exception classes or tuples of exception classes
 --> src/mdtest_snippet.py:4:8
  |
4 | except (a, b) * (c, d):
  |        ^^^^^^^^^^^^^^^


error[B030]: `except*` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:10:9
   |
10 | except* 1:
   |         ^


error[B030]: `except*` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:16:10
   |
16 | except* (1, ValueError):
   |          ^


error[B030]: `except*` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:22:22
   |
22 | except* (ValueError, (RuntimeError, (KeyError, TypeError))):
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B030]: `except*` handlers should only be exception classes or tuples of exception classes
  --> src/mdtest_snippet.py:28:9
   |
28 | except* (a, b) * (c, d):
   |         ^^^^^^^^^^^^^^^
```
