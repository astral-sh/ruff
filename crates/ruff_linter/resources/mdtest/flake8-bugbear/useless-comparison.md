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
