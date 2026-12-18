# `f-string-docstring` (`B021`)

```toml
target-version = "py315"
lint.select = ["B021"]
```

## Module, function and class documentation

Python treats an f-string in docstring position as an expression rather than documentation. Ruff
reports it even when the f-string contains no placeholders.

```py
# snapshot: f-string-docstring
f"""
A module docstring must be a literal string.
An f-string is not stored in __doc__.
"""
```

```snapshot
error[B021]: f-string used as docstring. Python will interpret this as a joined string, rather than a docstring.
 --> src/mdtest_snippet.py:2:1
  |
2 | / f"""
3 | | A module docstring must be a literal string.
4 | | An f-string is not stored in __doc__.
5 | | """
  | |___^
```

A literal string is a docstring; an interpolated f-string at the start of a function or class body
is not.

```py
VARIABLE = "world"


def foo1():
    """hello world!"""


def foo2():
    f"""hello {VARIABLE}!"""  # snapshot: f-string-docstring
```

```snapshot
error[B021]: f-string used as docstring. Python will interpret this as a joined string, rather than a docstring.
  --> src/mdtest_snippet.py:14:5
   |
14 |     f"""hello {VARIABLE}!"""  # snapshot: f-string-docstring
   |     ^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
class bar1:
    """hello world!"""


class bar2:
    f"""hello {VARIABLE}!"""  # snapshot: f-string-docstring
```

```snapshot
error[B021]: f-string used as docstring. Python will interpret this as a joined string, rather than a docstring.
  --> src/mdtest_snippet.py:20:5
   |
20 |     f"""hello {VARIABLE}!"""  # snapshot: f-string-docstring
   |     ^^^^^^^^^^^^^^^^^^^^^^^^
```

The same result holds for other triple-quoted function and class definitions.

```py
def foo1():
    """hello world!"""


def foo2():
    f"""hello {VARIABLE}!"""  # error: [f-string-docstring] "f-string used as docstring. Python will interpret this as a joined string, rather than a docstring."


class bar1:
    """hello world!"""


class bar2:
    f"""hello {VARIABLE}!"""  # error: [f-string-docstring] "f-string used as docstring. Python will interpret this as a joined string, rather than a docstring."
```

Single-quoted strings and f-strings follow the same rule.

```py
def foo1():
    "hello world!"


def foo2():
    f"hello {VARIABLE}!"  # snapshot: f-string-docstring
```

```snapshot
error[B021]: f-string used as docstring. Python will interpret this as a joined string, rather than a docstring.
  --> src/mdtest_snippet.py:40:5
   |
40 |     f"hello {VARIABLE}!"  # snapshot: f-string-docstring
   |     ^^^^^^^^^^^^^^^^^^^^
```

```py
class bar1:
    "hello world!"


class bar2:
    f"hello {VARIABLE}!"  # snapshot: f-string-docstring
```

```snapshot
error[B021]: f-string used as docstring. Python will interpret this as a joined string, rather than a docstring.
  --> src/mdtest_snippet.py:46:5
   |
46 |     f"hello {VARIABLE}!"  # snapshot: f-string-docstring
   |     ^^^^^^^^^^^^^^^^^^^^
```

```py
def foo1():
    "hello world!"


def foo2():
    f"hello {VARIABLE}!"  # error: [f-string-docstring] "f-string used as docstring. Python will interpret this as a joined string, rather than a docstring."


class bar1:
    "hello world!"


class bar2:
    f"hello {VARIABLE}!"  # error: [f-string-docstring] "f-string used as docstring. Python will interpret this as a joined string, rather than a docstring."
```

Only the body’s first statement is checked in this way. Later f-strings, including one passed to
a call, are ordinary expressions.

```py
def baz():
    f"""I'm probably a docstring: {VARIABLE}!"""  # snapshot: f-string-docstring
    print(f"""I'm a normal string""")
    f"""Don't detect me!"""
```

```snapshot
error[B021]: f-string used as docstring. Python will interpret this as a joined string, rather than a docstring.
  --> src/mdtest_snippet.py:62:5
   |
62 |     f"""I'm probably a docstring: {VARIABLE}!"""  # snapshot: f-string-docstring
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
