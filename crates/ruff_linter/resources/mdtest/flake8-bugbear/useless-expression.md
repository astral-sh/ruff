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

## Notebook cell expressions

A cell’s final expression is accepted, including when a semicolon suppresses its output or
comments and blank lines follow. Earlier expressions and expressions in nested blocks are still
reported.

`B018.ipynb`:

```ipynb
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": 1,
   "id": "33faf7ad-a3fd-4ac4-a0c3-52e507ed49df",
   "metadata": {},
   "outputs": [],
   "source": [
    "x = 1"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 2,
   "id": "481fb4bf-c1b9-47da-927f-3cfdfe4b49ec",
   "metadata": {},
   "outputs": [
    {
     "data": {
      "text/plain": [
       "1"
      ]
     },
     "execution_count": 2,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Simple case\n",
    "x"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 3,
   "id": "2f0c65a5-0a0e-4080-afce-5a8ed0d706df",
   "metadata": {},
   "outputs": [
    {
     "data": {
      "text/plain": [
       "1"
      ]
     },
     "execution_count": 3,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Only skip the last expression\n",
    "# snapshot: useless-expression\n",
    "x  # B018\n",
    "x"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 4,
   "id": "5a3fd75d-26d9-44f7-b013-1684aabfd0ae",
   "metadata": {},
   "outputs": [],
   "source": [
    "# Nested expressions isn't relevant\n",
    "if True:\n",
    "    # snapshot: useless-expression\n",
    "    x"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 5,
   "id": "e00e1afa-b76c-4774-be2a-7223641579e4",
   "metadata": {},
   "outputs": [],
   "source": [
    "# Semicolons shouldn't affect the output\n",
    "x;"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 6,
   "id": "05eab5b9-e2ba-4954-8ef3-b035a79573fe",
   "metadata": {},
   "outputs": [
    {
     "data": {
      "text/plain": [
       "1"
      ]
     },
     "execution_count": 6,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Semicolons with multiple expressions\n",
    "# snapshot: useless-expression\n",
    "x; x"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 7,
   "id": "9cbbddc5-83fc-4fdb-81ab-53a3912ae898",
   "metadata": {},
   "outputs": [
    {
     "data": {
      "text/plain": [
       "1"
      ]
     },
     "execution_count": 7,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Comments, newlines and whitespace\n",
    "x  # comment\n",
    "\n",
    "# another comment"
   ]
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "Python (ruff-playground)",
   "language": "python",
   "name": "ruff-playground"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.11.3"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 5
}
```

```snapshot
error[B018]: Found useless expression. Either assign it to a variable or remove it.
 --> src/B018.ipynb:cell 3:3:1
  |
3 | x  # B018
  | ^


error[B018]: Found useless expression. Either assign it to a variable or remove it.
 --> src/B018.ipynb:cell 4:4:5
  |
4 |     x
  |     ^


error[B018]: Found useless expression. Either assign it to a variable or remove it.
 --> src/B018.ipynb:cell 6:3:1
  |
3 | x; x
  | ^
```
