# `useless-expression` (`B018`)

```toml
target-version = "py315"
lint.select = ["B018"]
```

## Expression statements

Docstrings and string expressions are accepted, while unused literal and collection expressions are reported in class and function bodies.

```py
class Foo1:
    """abc"""


class Foo2:
    """abc"""

    a = 2
    "str"  # Str (no raise)
    f"{int}"  # JoinedStr (no raise)
    # snapshot: useless-expression
    1j  # Number (complex)

    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    1  # Number (int)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    1.0  # Number (float)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    b"foo"  # Binary
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    True  # NameConstant (True)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    False  # NameConstant (False)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    None  # NameConstant (None)
    # snapshot: useless-expression
    [1, 2]  # list

    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    {1, 2}  # set
    # snapshot: useless-expression
    {"foo": "bar"}  # dict
```

```snapshot
error[B018]: Found useless expression. Either assign it to a variable or remove it.
  --> src/mdtest_snippet.py:12:5
   |
12 |     1j  # Number (complex)
   |     ^^


error[B018]: Found useless expression. Either assign it to a variable or remove it.
  --> src/mdtest_snippet.py:27:5
   |
27 |     [1, 2]  # list
   |     ^^^^^^


error[B018]: Found useless expression. Either assign it to a variable or remove it.
  --> src/mdtest_snippet.py:32:5
   |
32 |     {"foo": "bar"}  # dict
   |     ^^^^^^^^^^^^^^
```

The first statement is also checked when it is not a docstring.

```py
class Foo3:
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    123
    a = 2
    "str"
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    1
```

Functions follow the same distinction as classes; an ellipsis body is accepted.

```py
def foo1():
    """my docstring"""


def foo2():
    """my docstring"""
    a = 2
    "str"  # Str (no raise)
    f"{int}"  # JoinedStr (no raise)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    1j  # Number (complex)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    1  # Number (int)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    1.0  # Number (float)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    b"foo"  # Binary
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    True  # NameConstant (True)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    False  # NameConstant (False)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    None  # NameConstant (None)
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    [1, 2]  # list
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    {1, 2}  # set
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    {"foo": "bar"}  # dict


def foo3():
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    123
    a = 2
    "str"
    # error: 5 [useless-expression] "Found useless expression. Either assign it to a variable or remove it."
    3


def foo4(): ...
```

Unused attribute accesses and binary expressions are reported, with a distinct diagnostic for the attribute access on a call result.

```py
def foo5():
    # snapshot: useless-expression
    foo.bar  # Attribute (raise)

    # snapshot: useless-expression
    object().__class__  # Attribute (raise)

    # snapshot: useless-expression
    "foo" + "bar"  # BinOp (raise)
```

```snapshot
error[B018]: Found useless expression. Either assign it to a variable or remove it.
  --> src/mdtest_snippet.py:83:5
   |
83 |     foo.bar  # Attribute (raise)
   |     ^^^^^^^


error[B018]: Found useless attribute access. Either assign it to a variable or remove it.
  --> src/mdtest_snippet.py:86:5
   |
86 |     object().__class__  # Attribute (raise)
   |     ^^^^^^^^^^^^^^^^^^


error[B018]: Found useless expression. Either assign it to a variable or remove it.
  --> src/mdtest_snippet.py:89:5
   |
89 |     "foo" + "bar"  # BinOp (raise)
   |     ^^^^^^^^^^^^^
```
