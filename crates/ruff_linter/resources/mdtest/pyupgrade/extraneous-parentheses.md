# `extraneous-parentheses` (`UP034`)

```toml
target-version = "py315"
lint.select = ["UP034"]
```

## Parenthesized call arguments

Ruff safely removes redundant parentheses around a single call argument.

```py
# snapshot: extraneous-parentheses
print(("foo"))
```

```snapshot
error[UP034]: Avoid extraneous parentheses
 --> src/mdtest_snippet.py:2:7
  |
2 | print(("foo"))
  |       ^^^^^^^
help: Remove extraneous parentheses
  |
1 | # snapshot: extraneous-parentheses
  - print(("foo"))
2 + print("foo")
3 | # snapshot: extraneous-parentheses
  |
```

Parentheses inside a string literal are preserved.

```py
# snapshot: extraneous-parentheses
print(("hell((goodbye))o"))
```

```snapshot
error[UP034]: Avoid extraneous parentheses
 --> src/mdtest_snippet.py:4:7
  |
4 | print(("hell((goodbye))o"))
  |       ^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous parentheses
  |
3 | # snapshot: extraneous-parentheses
  - print(("hell((goodbye))o"))
4 + print("hell((goodbye))o")
5 |
  |
```

Additional nested parentheses and non-string literals are handled as well.

<!-- fmt:off -->

```py

# snapshot: extraneous-parentheses
print((("foo")))
```

```snapshot
error[UP034]: Avoid extraneous parentheses
 --> src/mdtest_snippet.py:7:7
  |
7 | print((("foo")))
  |       ^^^^^^^^^
help: Remove extraneous parentheses
  |
6 | # snapshot: extraneous-parentheses
  - print((("foo")))
7 + print(("foo"))
8 |
  |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: extraneous-parentheses
print((((1))))
```

```snapshot
error[UP034]: Avoid extraneous parentheses
  --> src/mdtest_snippet.py:10:7
   |
10 | print((((1))))
   |       ^^^^^^^
help: Remove extraneous parentheses
   |
9  | # snapshot: extraneous-parentheses
   - print((((1))))
10 + print(((1)))
11 | # snapshot: extraneous-parentheses
   |
```

<!-- fmt:on -->

The argument can itself be a call.

```py
# snapshot: extraneous-parentheses
print(("foo{}".format(1)))
```

```snapshot
error[UP034]: Avoid extraneous parentheses
  --> src/mdtest_snippet.py:12:7
   |
12 | print(("foo{}".format(1)))
   |       ^^^^^^^^^^^^^^^^^^^
help: Remove extraneous parentheses
   |
11 | # snapshot: extraneous-parentheses
   - print(("foo{}".format(1)))
12 + print("foo{}".format(1))
13 |
   |
```

The surrounding call and its argument may span multiple lines.

<!-- fmt:off -->

```py

print(
    # snapshot: extraneous-parentheses
    ("foo{}".format(1))
)
```

```snapshot
error[UP034]: Avoid extraneous parentheses
  --> src/mdtest_snippet.py:16:5
   |
16 |     ("foo{}".format(1))
   |     ^^^^^^^^^^^^^^^^^^^
help: Remove extraneous parentheses
   |
15 |     # snapshot: extraneous-parentheses
   -     ("foo{}".format(1))
16 +     "foo{}".format(1)
17 | )
   |
```

<!-- fmt:on -->

An extra layer can be removed around a `yield` expression while retaining the required parentheses.

<!-- fmt:off -->

```py

def f():
    # snapshot: extraneous-parentheses
    x = int(((yield 1)))
```

```snapshot
error[UP034]: Avoid extraneous parentheses
  --> src/mdtest_snippet.py:21:13
   |
21 |     x = int(((yield 1)))
   |             ^^^^^^^^^^^
help: Remove extraneous parentheses
   |
20 |     # snapshot: extraneous-parentheses
   -     x = int(((yield 1)))
21 +     x = int((yield 1))
22 |
   |
```

<!-- fmt:on -->

The same rewrite works in an indented call.

<!-- fmt:off -->

```py

if True:
    print(
        # snapshot: extraneous-parentheses
        ("foo{}".format(1))
    )
```

```snapshot
error[UP034]: Avoid extraneous parentheses
  --> src/mdtest_snippet.py:26:9
   |
26 |         ("foo{}".format(1))
   |         ^^^^^^^^^^^^^^^^^^^
help: Remove extraneous parentheses
   |
25 |         # snapshot: extraneous-parentheses
   -         ("foo{}".format(1))
26 +         "foo{}".format(1)
27 |     )
   |
```

<!-- fmt:on -->

A sole generator-expression argument does not need an extra pair of parentheses.

```py
# snapshot: extraneous-parentheses
print((x for x in range(3)))
```

```snapshot
error[UP034]: Avoid extraneous parentheses
  --> src/mdtest_snippet.py:29:7
   |
29 | print((x for x in range(3)))
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous parentheses
   |
28 | # snapshot: extraneous-parentheses
   - print((x for x in range(3)))
29 + print(x for x in range(3))
30 | # OK
   |
```

Tuple arguments, empty tuples, generator expressions alongside another argument, and required
`yield` parentheses are preserved.

```py
# OK
print("foo")

# OK
print((1, 2, 3))

# OK
print(())

# OK
print((1,))

# OK
sum((block.code for block in blocks), [])


# OK
def f():
    x = int((yield 1))


# OK
sum((i for i in range(3)), [])
```
