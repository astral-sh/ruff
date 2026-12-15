# `redundant-backslash` (`E502`) fix whitespace

```toml
target-version = "py315"
lint.select = ["E502"]
lint.preview = true
```

<!-- fmt:off -->

## Required continuations and ordinary expressions

An explicit continuation is accepted when the surrounding expression is not otherwise continued. Expressions split inside brackets or parentheses do not require a backslash.

```py
a = 2 + 2

a = (2 + 2)

a = 2 + \
    3 \
    + 4

b = [2 +
    2]

c = (True and
    False)

d = True and \
    False or \
    False \
    and not True

s = {
    'x': 2 +
    2
}

x = "abc" \
    "xyz"

```

## Backslashes inside strings

A backslash inside a string literal is not a redundant statement continuation.

```py
x = """
    (\\
    )
"""

("""hello \
""")

("hello \
")

```

## Dictionary and set literals

Removing the continuation inside a dictionary leaves the space before the backslash untouched.

```py
s = {
    # snapshot: redundant-backslash
    'x': 2 + \
    2
}

```

```snapshot
error[E502]: Redundant backslash
 --> src/mdtest_snippet.py:3:14
  |
3 |     'x': 2 + \
  |              ^
help: Remove redundant backslash
  |
2 |     # snapshot: redundant-backslash
  -     'x': 2 + \
3 +     'x': 2 + 
4 |     2
  |
```

The same applies to a set literal.

```py
# snapshot: redundant-backslash
x = {2 + 4 \
  + 3}

```

```snapshot
error[E502]: Redundant backslash
 --> src/mdtest_snippet.py:8:12
  |
8 | x = {2 + 4 \
  |            ^
help: Remove redundant backslash
  |
7 | # snapshot: redundant-backslash
  - x = {2 + 4 \
8 + x = {2 + 4 
9 |   + 3}
  |
```

## Comments and continued operations

Backslashes in comments are ignored. The backslash after `+ 4` is redundant because the operation is parenthesized.

```py
y = (
    2 + 2  # \
    + 3  # \
    # snapshot: redundant-backslash
    + 4 \
    + 3
)

```

```snapshot
error[E502]: Redundant backslash
 --> src/mdtest_snippet.py:5:9
  |
5 |     + 4 \
  |         ^
help: Remove redundant backslash
  |
4 |     # snapshot: redundant-backslash
  -     + 4 \
5 +     + 4 
6 |     + 3
  |
```

## Adjacent strings

Parentheses already continue an implicitly concatenated string literal.

```py
# snapshot: redundant-backslash
x = ("abc" \
    "xyz")

```

```snapshot
error[E502]: Redundant backslash
 --> src/mdtest_snippet.py:2:12
  |
2 | x = ("abc" \
  |            ^
help: Remove redundant backslash
  |
1 | # snapshot: redundant-backslash
  - x = ("abc" \
2 + x = ("abc" 
3 |     "xyz")
  |
```

## A nested assignment

Removing a redundant continuation from an indented assignment preserves the indentation and the preceding space.

```py
def foo():
    # snapshot: redundant-backslash
    x = (a + \
        2)

```

```snapshot
error[E502]: Redundant backslash
 --> src/mdtest_snippet.py:3:14
  |
3 |     x = (a + \
  |              ^
help: Remove redundant backslash
  |
2 |     # snapshot: redundant-backslash
  -     x = (a + \
3 +     x = (a + 
4 |         2)
  |
```
