# `useless-comparison` (`B015`)

```toml
target-version = "py315"
lint.select = ["B015"]
```

## Comparisons used as statements

A comparison used only as an expression statement has no effect. Assertions and conditions consume
their comparison results and are not reported.

```py
assert 1 == 1

# snapshot: useless-comparison
1 == 1

assert 1 in (1, 2)

# snapshot: useless-comparison
1 in (1, 2)


if 1 == 2:
    pass
```

```snapshot
error[B015]: Pointless comparison. Did you mean to assign a value? Otherwise, prepend `assert` or remove it.
 --> src/mdtest_snippet.py:4:1
  |
4 | 1 == 1
  | ^^^^^^


error[B015]: Pointless comparison. Did you mean to assign a value? Otherwise, prepend `assert` or remove it.
 --> src/mdtest_snippet.py:9:1
  |
9 | 1 in (1, 2)
  | ^^^^^^^^^^^
```

## Function scope

A comparison at the end of a function receives a message suggesting a return. A comparison
followed by another statement receives the ordinary message.

```py
def test():
    assert 1 in (1, 2)

    # snapshot: useless-comparison
    1 in (1, 2)


def test2():
    # snapshot: useless-comparison
    1 in (1, 2)
    return
```

```snapshot
error[B015]: Pointless comparison at end of function scope. Did you mean to return the expression result?
 --> src/mdtest_snippet.py:5:5
  |
5 |     1 in (1, 2)
  |     ^^^^^^^^^^^


error[B015]: Pointless comparison. Did you mean to assign a value? Otherwise, prepend `assert` or remove it.
  --> src/mdtest_snippet.py:10:5
   |
10 |     1 in (1, 2)
   |     ^^^^^^^^^^^
```

## Other expression contexts

A bare comparison in a class body is also reported. A comprehension condition and a comparison
passed to a call are used expressions.

```py
data = [x for x in [1, 2, 3] if x in (1, 2)]


class TestClass:
    # snapshot: useless-comparison
    1 == 1


print(1 == 1)
```

```snapshot
error[B015]: Pointless comparison. Did you mean to assign a value? Otherwise, prepend `assert` or remove it.
 --> src/mdtest_snippet.py:6:5
  |
6 |     1 == 1
  |     ^^^^^^
```

## Notebook cell expressions

Ruff accepts a cell's final comparison, even when a semicolon suppresses its displayed result or
comments and blank lines follow. Earlier comparisons, comparisons in nested blocks, and the first
comparison in a semicolon-separated statement are still reported.

`B015.ipynb`:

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
       "True"
      ]
     },
     "execution_count": 2,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Simple case\n",
    "x == 1"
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
       "True"
      ]
     },
     "execution_count": 3,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Only skip the last expression\n",
    "# snapshot: useless-comparison\n",
    "x == 1  # B018\n",
    "x == 1"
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
    "    # snapshot: useless-comparison\n",
    "    x == 1"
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
    "x == 1;"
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
       "True"
      ]
     },
     "execution_count": 6,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Semicolons with multiple expressions\n",
    "# snapshot: useless-comparison\n",
    "x == 1; x == 1"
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
       "True"
      ]
     },
     "execution_count": 7,
     "metadata": {},
     "output_type": "execute_result"
    }
   ],
   "source": [
    "# Comments, newlines and whitespace\n",
    "x == 1 # comment\n",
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
error[B015]: Pointless comparison. Did you mean to assign a value? Otherwise, prepend `assert` or remove it.
 --> src/B015.ipynb:cell 3:3:1
  |
3 | x == 1  # B018
  | ^^^^^^


error[B015]: Pointless comparison. Did you mean to assign a value? Otherwise, prepend `assert` or remove it.
 --> src/B015.ipynb:cell 4:4:5
  |
4 |     x == 1
  |     ^^^^^^


error[B015]: Pointless comparison. Did you mean to assign a value? Otherwise, prepend `assert` or remove it.
 --> src/B015.ipynb:cell 6:3:1
  |
3 | x == 1; x == 1
  | ^^^^^^
```
