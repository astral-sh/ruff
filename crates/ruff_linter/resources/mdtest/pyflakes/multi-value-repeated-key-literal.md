# `multi-value-repeated-key-literal` (`F601`)

```toml
target-version = "py315"
lint.select = ["F601"]
```

## Repeated literal keys

Ruff reports repeated string, tuple, numeric, and bytes keys. Numeric keys can also collide when
their types differ.

```py
x = {
    "a": 1,
    # snapshot: multi-value-repeated-key-literal
    "a": 2,
    "b": 3,
    ("a", "b"): 3,
    # snapshot: multi-value-repeated-key-literal
    ("a", "b"): 4,
    1.0: 2,
    # snapshot: multi-value-repeated-key-literal
    1: 0,
    # error: 5 [multi-value-repeated-key-literal] "Dictionary key literal `1` repeated (`1` hashes to the same value as `1.0`)"
    1: 3,
    b"123": 1,
    # snapshot: multi-value-repeated-key-literal
    b"123": 4,
}
```

```snapshot
error[F601]: Dictionary key literal `"a"` repeated
 --> src/mdtest_snippet.py:4:5
  |
4 |     "a": 2,
  |     ^^^
help: Remove repeated key literal `"a"`


error[F601]: Dictionary key literal `("a", "b")` repeated
 --> src/mdtest_snippet.py:8:5
  |
8 |     ("a", "b"): 4,
  |     ^^^^^^^^^^
help: Remove repeated key literal `("a", "b")`


error[F601]: Dictionary key literal `1` repeated (`1` hashes to the same value as `1.0`)
  --> src/mdtest_snippet.py:11:5
   |
11 |     1: 0,
   |     ^
help: Remove repeated key literal `1`


error[F601]: Dictionary key literal `b"123"` repeated
  --> src/mdtest_snippet.py:16:5
   |
16 |     b"123": 4,
   |     ^^^^^^
help: Remove repeated key literal `b"123"`
```

A duplicate with the same value can also be removed from a one-line dictionary; intervening entries
are retained. Tuple keys are compared as literals.

```py
# snapshot: multi-value-repeated-key-literal
x = {"a": 1, "a": 1}
# snapshot: multi-value-repeated-key-literal
x = {"a": 1, "b": 2, "a": 1}
```

```snapshot
error[F601]: Dictionary key literal `"a"` repeated
  --> src/mdtest_snippet.py:19:14
   |
19 | x = {"a": 1, "a": 1}
   |              ^^^
help: Remove repeated key literal `"a"`
   |
18 | # snapshot: multi-value-repeated-key-literal
   - x = {"a": 1, "a": 1}
19 + x = {"a": 1}
20 | # snapshot: multi-value-repeated-key-literal
   |
note: This is an unsafe fix and may change runtime behavior


error[F601]: Dictionary key literal `"a"` repeated
  --> src/mdtest_snippet.py:21:22
   |
21 | x = {"a": 1, "b": 2, "a": 1}
   |                      ^^^
help: Remove repeated key literal `"a"`
   |
20 | # snapshot: multi-value-repeated-key-literal
   - x = {"a": 1, "b": 2, "a": 1}
21 + x = {"a": 1, "b": 2}
22 | x = {
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
x = {
    ('a', 'b'): 'asdf',
    # snapshot: multi-value-repeated-key-literal
    ('a', 'b'): 'qwer',
}
```

```snapshot
error[F601]: Dictionary key literal `('a', 'b')` repeated
  --> src/mdtest_snippet.py:25:5
   |
25 |     ('a', 'b'): 'qwer',
   |     ^^^^^^^^^^
help: Remove repeated key literal `('a', 'b')`
```

<!-- fmt:on -->

For [#4897](https://github.com/astral-sh/ruff/issues/4897), redundant parentheses around either
value do not prevent the duplicate-key fix.

<!-- fmt:off -->

```py
# snapshot: multi-value-repeated-key-literal
t={"x":"test123", "x":("test123")}
```

```snapshot
error[F601]: Dictionary key literal `"x"` repeated
  --> src/mdtest_snippet.py:28:19
   |
28 | t={"x":"test123", "x":("test123")}
   |                   ^^^
help: Remove repeated key literal `"x"`
   |
27 | # snapshot: multi-value-repeated-key-literal
   - t={"x":"test123", "x":("test123")}
28 + t={"x":"test123"}
29 | # snapshot: multi-value-repeated-key-literal
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: multi-value-repeated-key-literal
t={"x":("test123"), "x":"test123"}
```

```snapshot
error[F601]: Dictionary key literal `"x"` repeated
  --> src/mdtest_snippet.py:30:21
   |
30 | t={"x":("test123"), "x":"test123"}
   |                     ^^^
help: Remove repeated key literal `"x"`
   |
29 | # snapshot: multi-value-repeated-key-literal
   - t={"x":("test123"), "x":"test123"}
30 + t={"x":("test123")}
31 | x = {
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Booleans, integers, floats, and complex-number literals can compare as equivalent dictionary keys.
Calls and a sufficiently large integer paired with a rounded complex literal are accepted.

```py
x = {
    1: "abc",
    # snapshot: multi-value-repeated-key-literal
    1: "def",
    # snapshot: multi-value-repeated-key-literal
    True: "ghi",
    0: "foo",
    # snapshot: multi-value-repeated-key-literal
    0: "bar",
    # snapshot: multi-value-repeated-key-literal
    False: "baz",
}

x = {(f(), 2): 1, (f(), 2.0): 2}
x = {9007199254740993: 1, 9007199254740993 + 0j: 2}
```

```snapshot
error[F601]: Dictionary key literal `1` repeated
  --> src/mdtest_snippet.py:34:5
   |
34 |     1: "def",
   |     ^
help: Remove repeated key literal `1`


error[F601]: Dictionary key literal `True` repeated (`True` hashes to the same value as `1`)
  --> src/mdtest_snippet.py:36:5
   |
36 |     True: "ghi",
   |     ^^^^
help: Remove repeated key literal `True`


error[F601]: Dictionary key literal `0` repeated
  --> src/mdtest_snippet.py:39:5
   |
39 |     0: "bar",
   |     ^
help: Remove repeated key literal `0`


error[F601]: Dictionary key literal `False` repeated (`False` hashes to the same value as `0`)
  --> src/mdtest_snippet.py:41:5
   |
41 |     False: "baz",
   |     ^^^^^
help: Remove repeated key literal `False`
```

Regression for <https://github.com/astral-sh/ruff/pull/25982#pullrequestreview-4495269928>: signed
zero and complex literals retain their Python equality and hashing relationships.

```py
# snapshot: multi-value-repeated-key-literal
x = {False: 1, -0: 2}
# snapshot: multi-value-repeated-key-literal
x = {-0: 1, False: 2}
# snapshot: multi-value-repeated-key-literal
x = {True: 1, 1 + 0j: 2}
# snapshot: multi-value-repeated-key-literal
x = {1 + 0j: 1, True: 2}
# snapshot: multi-value-repeated-key-literal
x = {-1: 1, -1 + 0j: 2}
# snapshot: multi-value-repeated-key-literal
x = {-1 + 0j: 1, -1: 2}
# snapshot: multi-value-repeated-key-literal
x = {-1 + 2j: 1, -1 + 2j: 2}
```

```snapshot
error[F601]: Dictionary key literal `-0` repeated (`-0` hashes to the same value as `False`)
  --> src/mdtest_snippet.py:47:16
   |
47 | x = {False: 1, -0: 2}
   |                ^^
help: Remove repeated key literal `-0`


error[F601]: Dictionary key literal `False` repeated (`False` hashes to the same value as `-0`)
  --> src/mdtest_snippet.py:49:13
   |
49 | x = {-0: 1, False: 2}
   |             ^^^^^
help: Remove repeated key literal `False`


error[F601]: Dictionary key literal `1 + 0j` repeated (`1 + 0j` hashes to the same value as `True`)
  --> src/mdtest_snippet.py:51:15
   |
51 | x = {True: 1, 1 + 0j: 2}
   |               ^^^^^^
help: Remove repeated key literal `1 + 0j`


error[F601]: Dictionary key literal `True` repeated (`True` hashes to the same value as `1 + 0j`)
  --> src/mdtest_snippet.py:53:17
   |
53 | x = {1 + 0j: 1, True: 2}
   |                 ^^^^
help: Remove repeated key literal `True`


error[F601]: Dictionary key literal `-1 + 0j` repeated (`-1 + 0j` hashes to the same value as `-1`)
  --> src/mdtest_snippet.py:55:13
   |
55 | x = {-1: 1, -1 + 0j: 2}
   |             ^^^^^^^
help: Remove repeated key literal `-1 + 0j`


error[F601]: Dictionary key literal `-1` repeated (`-1` hashes to the same value as `-1 + 0j`)
  --> src/mdtest_snippet.py:57:18
   |
57 | x = {-1 + 0j: 1, -1: 2}
   |                  ^^
help: Remove repeated key literal `-1`


error[F601]: Dictionary key literal `-1 + 2j` repeated
  --> src/mdtest_snippet.py:59:18
   |
59 | x = {-1 + 2j: 1, -1 + 2j: 2}
   |                  ^^^^^^^
help: Remove repeated key literal `-1 + 2j`
```

## Repeated values and interleaved key types

Ruff reports every repeated literal key, but only offers the unsafe deletion when the repeated key has the same value as an earlier entry.

The repeated value can appear at the end of the dictionary.

```py
x = {
    "a": 1,
    # snapshot: multi-value-repeated-key-literal
    "a": 2,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 3,
    "a": 3,  # snapshot: multi-value-repeated-key-literal
}
```

```snapshot
error[F601]: Dictionary key literal `"a"` repeated
 --> src/mdtest_snippet.py:4:5
  |
4 |     "a": 2,
  |     ^^^
help: Remove repeated key literal `"a"`


error[F601]: Dictionary key literal `"a"` repeated
 --> src/mdtest_snippet.py:7:5
  |
7 |     "a": 3,  # snapshot: multi-value-repeated-key-literal
  |     ^^^
help: Remove repeated key literal `"a"`
  |
5 |     # error: 5 [multi-value-repeated-key-literal]
  -     "a": 3,
6 |     "a": 3,  # snapshot: multi-value-repeated-key-literal
  |
note: This is an unsafe fix and may change runtime behavior
```

The same deletion remains available when another value follows.

```py
x = {
    "a": 1,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 2,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 3,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 3,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 4,
}
```

A repeated value at the beginning does not hide later conflicting values.

```py
x = {
    "a": 1,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 1,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 2,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 3,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 4,
}
```

Variable keys are separate from literal keys, even when they use the same spelling.

```py
x = {
    a: 1,
    "a": 1,
    a: 1,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 2,
    a: 2,
    # error: 5 [multi-value-repeated-key-literal]
    "a": 3,
    a: 3,
    "a": 3,  # snapshot: multi-value-repeated-key-literal
    a: 4,
}
```

```snapshot
error[F601]: Dictionary key literal `"a"` repeated
  --> src/mdtest_snippet.py:41:5
   |
41 |     "a": 3,  # snapshot: multi-value-repeated-key-literal
   |     ^^^
help: Remove repeated key literal `"a"`
   |
39 |     "a": 3,
   -     a: 3,
   -     "a": 3,  # snapshot: multi-value-repeated-key-literal
40 +     a: 3,  # snapshot: multi-value-repeated-key-literal
41 |     a: 4,
   |
note: This is an unsafe fix and may change runtime behavior
```
