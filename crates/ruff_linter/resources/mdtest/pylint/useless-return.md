# `useless-return` (`PLR1711`)

```toml
target-version = "py315"
lint.select = ["PLR1711"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Implicit return values

A final `return None` can be removed when the function already returns `None` implicitly. The safe
fix preserves a trailing comment.

```py
import sys


def print_python_version():
    print(sys.version)
    # snapshot: useless-return
    return None  # [useless-return]
```

```snapshot
error[PLR1711]: Useless `return` statement at end of function
 --> src/mdtest_snippet.py:7:5
  |
7 |     return None  # [useless-return]
  |     ^^^^^^^^^^^
help: Remove useless `return` statement
  |
6 |     # snapshot: useless-return
  -     return None  # [useless-return]
7 +     # [useless-return]
8 | class SomeClass:
  |
```

The same deletion applies to a method.

```py
class SomeClass:
    def print_python_version(self):
        print(sys.version)
        # snapshot: useless-return
        return None  # [useless-return]
```

```snapshot
error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:12:9
   |
12 |         return None  # [useless-return]
   |         ^^^^^^^^^^^
help: Remove useless `return` statement
   |
11 |         # snapshot: useless-return
   -         return None  # [useless-return]
12 +         # [useless-return]
13 | def print_python_version():
   |
```

Early returns, a conditional return, and a function whose only statement after its docstring is its
return are accepted.

```py
def print_python_version():
    if 2 * 2 == 4:
        return
    print(sys.version)


def print_python_version():
    if 2 * 2 == 4:
        return None
    return


def print_python_version():
    if 2 * 2 == 4:
        return None


def print_python_version():
    """This function returns None."""
    return None
```

A docstring followed by other body statements does not prevent removal of a redundant final return.

```py
def print_python_version():
    """This function returns None."""
    print(sys.version)
    # snapshot: useless-return
    return None  # [useless-return]
```

```snapshot
error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:37:5
   |
37 |     return None  # [useless-return]
   |     ^^^^^^^^^^^
help: Remove useless `return` statement
   |
36 |     # snapshot: useless-return
   -     return None  # [useless-return]
37 +     # [useless-return]
38 | class BaseCache:
   |
```

A return annotation admitting other values prevents this check; an explicit `None` return annotation
does not.

```py
class BaseCache:
    def get(self, key: str) -> str | None:
        print(f"{key} not found")
        return None

    def get(self, key: str) -> None:
        print(f"{key} not found")
        # snapshot: useless-return
        return None
```

```snapshot
error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:46:9
   |
46 |         return None
   |         ^^^^^^^^^^^
help: Remove useless `return` statement
   |
45 |         # snapshot: useless-return
   -         return None
46 | def print_python_version():
   |
```

Trailing comments survive removal from both functions and methods
([#28861](https://github.com/astral-sh/ruff/issues/28861)).

```py
def print_python_version():
    print(sys.version)

    # snapshot: useless-return
    return  # trailing comment is preserved


class SomeClass:
    def print_python_version(self):
        print(sys.version)
        # snapshot: useless-return
        return None  # trailing comment is preserved
```

```snapshot
error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:51:5
   |
51 |     return  # trailing comment is preserved
   |     ^^^^^^
help: Remove useless `return` statement
   |
50 |     # snapshot: useless-return
   -     return  # trailing comment is preserved
51 +     # trailing comment is preserved
52 |
   |


error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:58:9
   |
58 |         return None  # trailing comment is preserved
   |         ^^^^^^^^^^^
help: Remove useless `return` statement
   |
57 |         # snapshot: useless-return
   -         return None  # trailing comment is preserved
58 +         # trailing comment is preserved
59 | def print_python_version():
   |
```

Semicolon-separated statements retain comments and any earlier statement on the same line.

<!-- fmt:off -->

```py
def print_python_version():
    print(sys.version)
    # snapshot: useless-return
    return; # comment after a semicolon is preserved


def print_python_version():
    # snapshot: useless-return
    print(sys.version); return  # comment after a same-line `return` is preserved


```

```snapshot
error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:62:5
   |
62 |     return; # comment after a semicolon is preserved
   |     ^^^^^^
help: Remove useless `return` statement
   |
61 |     # snapshot: useless-return
   -     return; # comment after a semicolon is preserved
62 +     # comment after a semicolon is preserved
63 |
   |


error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:67:25
   |
67 |     print(sys.version); return  # comment after a same-line `return` is preserved
   |                         ^^^^^^
help: Remove useless `return` statement
   |
66 |     # snapshot: useless-return
   -     print(sys.version); return  # comment after a same-line `return` is preserved
67 +     print(sys.version); # comment after a same-line `return` is preserved
68 |
   |
```

<!-- fmt:on -->

A comment inside a parenthesized return expression is removed with the return, so that fix is
unsafe.

```py
def print_python_version():
    print(sys.version)
    # snapshot: useless-return
    return (  # comment inside the `return` makes the fix unsafe
        None
    )
```

```snapshot
error[PLR1711]: Useless `return` statement at end of function
  --> src/mdtest_snippet.py:73:5
   |
73 | /     return (  # comment inside the `return` makes the fix unsafe
74 | |         None
75 | |     )
   | |_____^
help: Remove useless `return` statement
   |
72 |     # snapshot: useless-return
   -     return (  # comment inside the `return` makes the fix unsafe
   -         None
   -     )
   |
note: This is an unsafe fix and may change runtime behavior
```
