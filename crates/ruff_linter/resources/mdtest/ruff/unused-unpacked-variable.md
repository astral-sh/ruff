# `unused-unpacked-variable` (`RUF059`)

```toml
target-version = "py315"
lint.select = ["RUF059"]
```

## Unpacking and ordinary bindings

Exception targets are not unpacked assignments, whether or not the target is used.

```py
try:
    1 / 0
except ValueError as e:
    pass


try:
    1 / 0
except ValueError as e:
    print(e)
```

The same is true for ordinary local assignments.

```py
def f():
    x = 1
    y = 2
    z = x + y
```

Unused names in an unpacked target are reported and offered an unsafe underscore-prefix fix. A
direct literal unpacking is not reported here.

```py
def f():
    foo = (1, 2)
    (a, b) = (1, 2)

    bar = (1, 2)
    # snapshot: unused-unpacked-variable
    # error: 9 [unused-unpacked-variable] "Unpacked variable `d` is never used"
    (c, d) = bar

    # snapshot: unused-unpacked-variable
    # error: 9 [unused-unpacked-variable] "Unpacked variable `y` is never used"
    (x, y) = baz = bar
```

```snapshot
error[RUF059]: Unpacked variable `c` is never used
  --> src/mdtest_snippet.py:22:6
   |
22 |     (c, d) = bar
   |      ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
21 |     # error: 9 [unused-unpacked-variable] "Unpacked variable `d` is never used"
   -     (c, d) = bar
22 +     (_c, d) = bar
23 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF059]: Unpacked variable `x` is never used
  --> src/mdtest_snippet.py:26:6
   |
26 |     (x, y) = baz = bar
   |      ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
25 |     # error: 9 [unused-unpacked-variable] "Unpacked variable `y` is never used"
   -     (x, y) = baz = bar
26 +     (_x, y) = baz = bar
27 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Calling `locals()` followed by an ordinary assignment is not reported. Names that already match
a dummy-variable pattern are accepted.

```py
def f():
    locals()
    x = 1


def f():
    _ = 1
    __ = 1
    _discarded = 1
```

Ordinary assignments and global or nonlocal declarations remain outside the unpacking check.

```py
a = 1


def f():
    global a

    # Used by `d` via `nonlocal`.
    b = 1

    def c():
        b = 1

    def d():
        nonlocal b
```

A name reused inside a comprehension is not an unused unpacked target.

```py
def f():
    annotations = []
    assert len([annotations for annotations in annotations])
```

The check also reports an unused name in a context manager’s unpacked target.

```py
def f():
    def connect():
        return None, None

    # snapshot: unused-unpacked-variable
    with connect() as (connection, cursor):
        cursor.execute("SELECT * FROM users")
```

```snapshot
error[RUF059]: Unpacked variable `connection` is never used
  --> src/mdtest_snippet.py:58:24
   |
58 |     with connect() as (connection, cursor):
   |                        ^^^^^^^^^^
help: Prefix it with an underscore or any other dummy variable pattern
   |
57 |     # snapshot: unused-unpacked-variable
   -     with connect() as (connection, cursor):
58 +     with connect() as (_connection, cursor):
59 |         cursor.execute("SELECT * FROM users")
   |
note: This is an unsafe fix and may change runtime behavior
```

Both unpacked targets in one `with` item are checked, including in a multiline `with` statement.

```py
def f():
    # snapshot: unused-unpacked-variable
    # error: 55 [unused-unpacked-variable] "Unpacked variable `that` is never used"
    with open("file") as my_file, open("") as ((this, that)):
        print("hello")


def f():
    with (
        open("file") as my_file,
        # snapshot: unused-unpacked-variable
        # error: 29 [unused-unpacked-variable] "Unpacked variable `that` is never used"
        open("") as ((this, that)),
    ):
        print("hello")
```

```snapshot
error[RUF059]: Unpacked variable `this` is never used
  --> src/mdtest_snippet.py:63:49
   |
63 |     with open("file") as my_file, open("") as ((this, that)):
   |                                                 ^^^^
help: Prefix it with an underscore or any other dummy variable pattern
   |
62 |     # error: 55 [unused-unpacked-variable] "Unpacked variable `that` is never used"
   -     with open("file") as my_file, open("") as ((this, that)):
63 +     with open("file") as my_file, open("") as ((_this, that)):
64 |         print("hello")
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF059]: Unpacked variable `this` is never used
  --> src/mdtest_snippet.py:72:23
   |
72 |         open("") as ((this, that)),
   |                       ^^^^
help: Prefix it with an underscore or any other dummy variable pattern
   |
71 |         # error: 29 [unused-unpacked-variable] "Unpacked variable `that` is never used"
   -         open("") as ((this, that)),
72 +         open("") as ((_this, that)),
73 |     ):
   |
note: This is an unsafe fix and may change runtime behavior
```

An assignment expression in a comprehension can use a name bound by unpacking.

```py
def f():
    exponential, base_multiplier = 1, 2
    hash_map = {
        (exponential := (exponential * base_multiplier) % 3): i + 1 for i in range(2)
    }
    return hash_map
```

When `_x` is already bound, prefixing `x` would shadow it, so Ruff reports `x` without a fix
([#18507](https://github.com/astral-sh/ruff/issues/18507)).

<!-- fmt:off -->

```py


def f(_x):
    # snapshot: unused-unpacked-variable
    x, = "1"
    print(_x)

```

```snapshot
error[RUF059]: Unpacked variable `x` is never used
  --> src/mdtest_snippet.py:85:5
   |
85 |     x, = "1"
   |     ^
help: Prefix it with an underscore or any other dummy variable pattern
```

<!-- fmt:on -->

## Chained assignment targets

Unpacking an unknown value reports each unused target.

```py
def f(tup):
    # snapshot: unused-unpacked-variable
    # error: 8 [unused-unpacked-variable] "Unpacked variable `y` is never used"
    x, y = tup
```

```snapshot
error[RUF059]: Unpacked variable `x` is never used
 --> src/mdtest_snippet.py:4:5
  |
4 |     x, y = tup
  |     ^
help: Prefix it with an underscore or any other dummy variable pattern
  |
3 |     # error: 8 [unused-unpacked-variable] "Unpacked variable `y` is never used"
  -     x, y = tup
4 +     _x, y = tup
5 | def f():
  |
note: This is an unsafe fix and may change runtime behavior
```

A direct literal assignment is not reported.

```py
def f():
    x, y = 1, 2  # ok
```

A used unpacked name and a separately used chained target are accepted; the unused unpacked name
is still reported.

```py
def f():
    # snapshot: unused-unpacked-variable
    (x, y) = coords = 1, 2
    if x > 1:
        print(coords)
```

```snapshot
error[RUF059]: Unpacked variable `y` is never used
 --> src/mdtest_snippet.py:9:9
  |
9 |     (x, y) = coords = 1, 2
  |         ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
8  |     # snapshot: unused-unpacked-variable
   -     (x, y) = coords = 1, 2
9  +     (x, _y) = coords = 1, 2
10 |     if x > 1:
   |
note: This is an unsafe fix and may change runtime behavior
```

The unpacked target is also checked when it precedes a chained assignment.

```py
def f():
    # snapshot: unused-unpacked-variable
    # error: 9 [unused-unpacked-variable] "Unpacked variable `y` is never used"
    (x, y) = coords = 1, 2
```

```snapshot
error[RUF059]: Unpacked variable `x` is never used
  --> src/mdtest_snippet.py:15:6
   |
15 |     (x, y) = coords = 1, 2
   |      ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
14 |     # error: 9 [unused-unpacked-variable] "Unpacked variable `y` is never used"
   -     (x, y) = coords = 1, 2
15 +     (_x, y) = coords = 1, 2
16 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

The same applies when the unpacked target follows another assignment target.

```py
def f():
    # snapshot: unused-unpacked-variable
    # error: 18 [unused-unpacked-variable] "Unpacked variable `y` is never used"
    coords = (x, y) = 1, 2
```

```snapshot
error[RUF059]: Unpacked variable `x` is never used
  --> src/mdtest_snippet.py:19:15
   |
19 |     coords = (x, y) = 1, 2
   |               ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
18 |     # error: 18 [unused-unpacked-variable] "Unpacked variable `y` is never used"
   -     coords = (x, y) = 1, 2
19 +     coords = (_x, y) = 1, 2
20 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

The double literal unpacking in this example is not reported.

```py
def f():
    (a, b) = (x, y) = 1, 2  # ok
```

## Context managers and chained unpacking

A plain context-manager target is outside this check; an unpacked target is checked. Multiple
plain context-manager targets are accepted.

<!-- fmt:off -->

```py


def f():
    with foo() as x1:
        pass

    # snapshot: unused-unpacked-variable
    # error: 24 [unused-unpacked-variable] "Unpacked variable `y2` is never used"
    with foo() as (x2, y2):
        pass

    with (foo() as x3, foo() as y3, foo() as z3):
        pass

```

```snapshot
error[RUF059]: Unpacked variable `x2` is never used
 --> src/mdtest_snippet.py:9:20
  |
9 |     with foo() as (x2, y2):
  |                    ^^
help: Prefix it with an underscore or any other dummy variable pattern
   |
8  |     # error: 24 [unused-unpacked-variable] "Unpacked variable `y2` is never used"
   -     with foo() as (x2, y2):
9  +     with foo() as (_x2, y2):
10 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Chained assignments are checked with the unpacked target on either side of the other target. A
direct literal unpacking is accepted.

```py
def f():
    (x1, y1) = (1, 2)
    # snapshot: unused-unpacked-variable
    # error: 10 [unused-unpacked-variable] "Unpacked variable `y2` is never used"
    (x2, y2) = coords2 = (1, 2)
    # snapshot: unused-unpacked-variable
    # error: 20 [unused-unpacked-variable] "Unpacked variable `y3` is never used"
    coords3 = (x3, y3) = (1, 2)
```

```snapshot
error[RUF059]: Unpacked variable `x2` is never used
  --> src/mdtest_snippet.py:19:6
   |
19 |     (x2, y2) = coords2 = (1, 2)
   |      ^^
help: Prefix it with an underscore or any other dummy variable pattern
   |
18 |     # error: 10 [unused-unpacked-variable] "Unpacked variable `y2` is never used"
   -     (x2, y2) = coords2 = (1, 2)
19 +     (_x2, y2) = coords2 = (1, 2)
20 |     # snapshot: unused-unpacked-variable
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF059]: Unpacked variable `x3` is never used
  --> src/mdtest_snippet.py:22:16
   |
22 |     coords3 = (x3, y3) = (1, 2)
   |                ^^
help: Prefix it with an underscore or any other dummy variable pattern
   |
21 |     # error: 20 [unused-unpacked-variable] "Unpacked variable `y3` is never used"
   -     coords3 = (x3, y3) = (1, 2)
22 +     coords3 = (_x3, y3) = (1, 2)
23 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Unpacked targets are checked for a user-defined context manager as well.

```py
def f():
    # snapshot: unused-unpacked-variable
    # error: 27 [unused-unpacked-variable] "Unpacked variable `y` is never used"
    with Nested(m) as (x, y):
        pass
```

```snapshot
error[RUF059]: Unpacked variable `x` is never used
  --> src/mdtest_snippet.py:26:24
   |
26 |     with Nested(m) as (x, y):
   |                        ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
25 |     # error: 27 [unused-unpacked-variable] "Unpacked variable `y` is never used"
   -     with Nested(m) as (x, y):
26 +     with Nested(m) as (_x, y):
27 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

An outer assignment followed by the unpacked target is handled the same way.

```py
def f():
    # snapshot: unused-unpacked-variable
    # error: 20 [unused-unpacked-variable] "Unpacked variable `b` is never used"
    toplevel = (a, b) = lexer.get_token()
```

```snapshot
error[RUF059]: Unpacked variable `a` is never used
  --> src/mdtest_snippet.py:31:17
   |
31 |     toplevel = (a, b) = lexer.get_token()
   |                 ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
30 |     # error: 20 [unused-unpacked-variable] "Unpacked variable `b` is never used"
   -     toplevel = (a, b) = lexer.get_token()
31 +     toplevel = (_a, b) = lexer.get_token()
32 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

The unpacked target can also precede the outer assignment.

```py
def f():
    # snapshot: unused-unpacked-variable
    # error: 9 [unused-unpacked-variable] "Unpacked variable `b` is never used"
    (a, b) = toplevel = lexer.get_token()
```

```snapshot
error[RUF059]: Unpacked variable `a` is never used
  --> src/mdtest_snippet.py:35:6
   |
35 |     (a, b) = toplevel = lexer.get_token()
   |      ^
help: Prefix it with an underscore or any other dummy variable pattern
   |
34 |     # error: 9 [unused-unpacked-variable] "Unpacked variable `b` is never used"
   -     (a, b) = toplevel = lexer.get_token()
35 +     (_a, b) = toplevel = lexer.get_token()
   |
note: This is an unsafe fix and may change runtime behavior
```

## Used and dummy unpacked names

Unused unpacked targets are prefixed individually, while an ordinary assignment remains outside
this rule ([#8441](https://github.com/astral-sh/ruff/issues/8441)).

```py
def foo(): ...


def bar():
    a = foo()
    # snapshot: unused-unpacked-variable
    # error: 8 [unused-unpacked-variable] "Unpacked variable `c` is never used"
    b, c = foo()
```

```snapshot
error[RUF059]: Unpacked variable `b` is never used
 --> src/mdtest_snippet.py:8:5
  |
8 |     b, c = foo()
  |     ^
help: Prefix it with an underscore or any other dummy variable pattern
  |
7 |     # error: 8 [unused-unpacked-variable] "Unpacked variable `c` is never used"
  -     b, c = foo()
8 +     _b, c = foo()
9 | def baz():
  |
note: This is an unsafe fix and may change runtime behavior
```

Used names and names beginning with an underscore are accepted.

```py
def baz():
    d, _e = foo()
    print(d)


def qux():
    f, _ = foo()
    print(f)


def quux():
    g, h = foo()
    print(g, h)


def quuz():
    _i, _j = foo()
```
