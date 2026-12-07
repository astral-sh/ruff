# `if-else-assignment-to-same-variable` (`SIM108`)

```toml
target-version = "py315"
lint.select = ["SIM108"]
```

## Assignments, comments, and line length

Assignments to the same variable in both branches can become a conditional expression.

```py
# SIM108
# snapshot: if-else-assignment-to-same-variable
if a:
    b = c
else:
    b = d
```

```snapshot
error[SIM108]: Use ternary operator `b = c if a else d` instead of `if`-`else`-block
 --> src/mdtest_snippet.py:3:1
  |
3 | / if a:
4 | |     b = c
5 | | else:
6 | |     b = d
  | |_________^
help: Replace `if`-`else`-block with `b = c if a else d`
  |
2 | # snapshot: if-else-assignment-to-same-variable
  - if a:
  -     b = c
  - else:
  -     b = d
3 + b = c if a else d
4 | # OK
  |
note: This is an unsafe fix and may change runtime behavior
```

An existing conditional expression and an `elif` chain are left alone. A nested `if`/`else` assignment can still be simplified.

```py
# OK
b = c if a else d

# OK
if a:
    b = c
elif c:
    b = a
else:
    b = d

# OK
if True:
    pass
elif a:
    b = 1
else:
    b = 2

# SIM108
if True:
    pass
else:
    # snapshot: if-else-assignment-to-same-variable
    if a:
        b = 1
    else:
        b = 2
```

```snapshot
error[SIM108]: Use ternary operator `b = 1 if a else 2` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:31:5
   |
31 | /     if a:
32 | |         b = 1
33 | |     else:
34 | |         b = 2
   | |_____________^
help: Replace `if`-`else`-block with `b = 1 if a else 2`
   |
30 |     # snapshot: if-else-assignment-to-same-variable
   -     if a:
   -         b = 1
   -     else:
   -         b = 2
31 +     b = 1 if a else 2
32 | import sys
   |
note: This is an unsafe fix and may change runtime behavior
```

Version and platform guards are accepted. Comments inside the branches prevent a fix, but Ruff still reports the assignment.

```py
import sys

# OK
if sys.version_info >= (3, 9):
    randbytes = random.randbytes
else:
    randbytes = _get_random_bytes

# OK
if sys.platform == "darwin":
    randbytes = random.randbytes
else:
    randbytes = _get_random_bytes

# OK
if sys.platform.startswith("linux"):
    randbytes = random.randbytes
else:
    randbytes = _get_random_bytes


# SIM108 (without fix due to comments)
# snapshot: if-else-assignment-to-same-variable
if x > 0:
    # test test
    abc = x
else:
    # test test test
    abc = -x
```

```snapshot
error[SIM108]: Use ternary operator `abc = x if x > 0 else -x` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:58:1
   |
58 | / if x > 0:
59 | |     # test test
60 | |     abc = x
61 | | else:
62 | |     # test test test
63 | |     abc = -x
   | |____________^
help: Replace `if`-`else`-block with `abc = x if x > 0 else -x`
```

Ruff leaves an overly long conditional expression alone. The length check accounts for the display width of Unicode characters.

```py
# OK (too long)
if parser.errno == BAD_FIRST_LINE:
    req = wrappers.Request(sock, server=self._server)
else:
    req = wrappers.Request(
        sock,
        parser.get_method(),
        parser.get_scheme() or _scheme,
        parser.get_path(),
        parser.get_version(),
        parser.get_query_string(),
        server=self._server,
    )


# SIM108
# snapshot: if-else-assignment-to-same-variable
if a:
    b = "cccccccccccccccccccccccccccccccccß"
else:
    b = "ddddddddddddddddddddddddddddddddd💣"
```

```snapshot
error[SIM108]: Use ternary operator `b = "cccccccccccccccccccccccccccccccccß" if a else "ddddddddddddddddddddddddddddddddd💣"` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:81:1
   |
81 | / if a:
82 | |     b = "cccccccccccccccccccccccccccccccccß"
83 | | else:
84 | |     b = "ddddddddddddddddddddddddddddddddd💣"
   | |_____________________________________________^
help: Replace `if`-`else`-block with `b = "cccccccccccccccccccccccccccccccccß" if a else "ddddddddddddddddddddddddddddddddd💣"`
   |
80 | # snapshot: if-else-assignment-to-same-variable
   - if a:
   -     b = "cccccccccccccccccccccccccccccccccß"
   - else:
   -     b = "ddddddddddddddddddddddddddddddddd💣"
81 + b = "cccccccccccccccccccccccccccccccccß" if a else "ddddddddddddddddddddddddddddddddd💣"
82 | # OK (too long)
   |
note: This is an unsafe fix and may change runtime behavior
```

Long replacements are not suggested. A trailing comment prevents the fix.

```py
# OK (too long)
if True:
    if a:
        b = ccccccccccccccccccccccccccccccccccc
    else:
        b = ddddddddddddddddddddddddddddddddddd


# SIM108 (without fix due to trailing comment)
# snapshot: if-else-assignment-to-same-variable
if True:
    exitcode = 0
else:
    exitcode = 1  # Trailing comment
```

```snapshot
error[SIM108]: Use ternary operator `exitcode = 0 if True else 1` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:95:1
   |
95 | / if True:
96 | |     exitcode = 0
97 | | else:
98 | |     exitcode = 1  # Trailing comment
   | |________________^
help: Replace `if`-`else`-block with `exitcode = 0 if True else 1`
```

Comments on a single-line branch also prevent the fix.

<!-- fmt:off -->

```py
# SIM108
# snapshot: if-else-assignment-to-same-variable
if True: x = 3  # Foo
else: x = 5
```

```snapshot
error[SIM108]: Use ternary operator `x = 3 if True else 5` instead of `if`-`else`-block
   --> src/mdtest_snippet.py:101:1
    |
101 | / if True: x = 3  # Foo
102 | | else: x = 5
    | |___________^
help: Replace `if`-`else`-block with `x = 3 if True else 5`
```

<!-- fmt:on -->

A comment on the `if` header prevents the fix.

```py
# SIM108
# snapshot: if-else-assignment-to-same-variable
if True:  # Foo
    x = 3
else:
    x = 5
```

```snapshot
error[SIM108]: Use ternary operator `x = 3 if True else 5` instead of `if`-`else`-block
   --> src/mdtest_snippet.py:105:1
    |
105 | / if True:  # Foo
106 | |     x = 3
107 | | else:
108 | |     x = 5
    | |_________^
help: Replace `if`-`else`-block with `x = 3 if True else 5`
```

Yield expressions and `TYPE_CHECKING` guards are left alone.

```py
# OK
def f():
    if True:
        x = yield 3
    else:
        x = yield 5


from typing import TYPE_CHECKING

# OK
if TYPE_CHECKING:
    x = 3
else:
    x = 5
```

## Boolean simplifications and quote preservation

When a branch repeats the condition, Ruff can use `and` instead of a conditional expression.

```py
# snapshot: if-else-assignment-to-same-variable
if not cond:
    z = cond
else:
    z = other_cond
```

```snapshot
error[SIM108]: Use binary operator `z = cond and other_cond` instead of `if`-`else`-block
 --> src/mdtest_snippet.py:2:1
  |
2 | / if not cond:
3 | |     z = cond
4 | | else:
5 | |     z = other_cond
  | |__________________^
help: Replace `if`-`else`-block with `z = cond and other_cond`
  |
1 | # snapshot: if-else-assignment-to-same-variable
  - if not cond:
  -     z = cond
  - else:
  -     z = other_cond
2 + z = cond and other_cond
3 | # snapshot: if-else-assignment-to-same-variable
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: if-else-assignment-to-same-variable
if cond:
    z = not cond
else:
    z = other_cond
```

```snapshot
error[SIM108]: Use binary operator `z = not cond and other_cond` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:7:1
   |
 7 | / if cond:
 8 | |     z = not cond
 9 | | else:
10 | |     z = other_cond
   | |__________________^
help: Replace `if`-`else`-block with `z = not cond and other_cond`
  |
6 | # snapshot: if-else-assignment-to-same-variable
  - if cond:
  -     z = not cond
  - else:
  -     z = other_cond
7 + z = not cond and other_cond
8 | # snapshot: if-else-assignment-to-same-variable
  |
note: This is an unsafe fix and may change runtime behavior
```

Boolean and numeric literals remain distinct even when they compare equal.

```py
# snapshot: if-else-assignment-to-same-variable
if True:
    z = 1
else:
    z = other
```

```snapshot
error[SIM108]: Use ternary operator `z = 1 if True else other` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:12:1
   |
12 | / if True:
13 | |     z = 1
14 | | else:
15 | |     z = other
   | |_____________^
help: Replace `if`-`else`-block with `z = 1 if True else other`
   |
11 | # snapshot: if-else-assignment-to-same-variable
   - if True:
   -     z = 1
   - else:
   -     z = other
12 + z = 1 if True else other
13 | # snapshot: if-else-assignment-to-same-variable
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: if-else-assignment-to-same-variable
if False:
    z = 1
else:
    z = other
```

```snapshot
error[SIM108]: Use ternary operator `z = 1 if False else other` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:17:1
   |
17 | / if False:
18 | |     z = 1
19 | | else:
20 | |     z = other
   | |_____________^
help: Replace `if`-`else`-block with `z = 1 if False else other`
   |
16 | # snapshot: if-else-assignment-to-same-variable
   - if False:
   -     z = 1
   - else:
   -     z = other
17 + z = 1 if False else other
18 | # snapshot: if-else-assignment-to-same-variable
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: if-else-assignment-to-same-variable
if 1:
    z = True
else:
    z = other
```

```snapshot
error[SIM108]: Use ternary operator `z = True if 1 else other` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:22:1
   |
22 | / if 1:
23 | |     z = True
24 | | else:
25 | |     z = other
   | |_____________^
help: Replace `if`-`else`-block with `z = True if 1 else other`
   |
21 | # snapshot: if-else-assignment-to-same-variable
   - if 1:
   -     z = True
   - else:
   -     z = other
22 + z = True if 1 else other
23 | # snapshot: if-else-assignment-to-same-variable
   |
note: This is an unsafe fix and may change runtime behavior
```

Repeated calls are not collapsed into a binary expression, because that would change the number of calls.

```py
# snapshot: if-else-assignment-to-same-variable
if foo():
    z = foo()
else:
    z = other
```

```snapshot
error[SIM108]: Use ternary operator `z = foo() if foo() else other` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:27:1
   |
27 | / if foo():
28 | |     z = foo()
29 | | else:
30 | |     z = other
   | |_____________^
help: Replace `if`-`else`-block with `z = foo() if foo() else other`
   |
26 | # snapshot: if-else-assignment-to-same-variable
   - if foo():
   -     z = foo()
   - else:
   -     z = other
27 + z = foo() if foo() else other
28 | # snapshot: if-else-assignment-to-same-variable
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: if-else-assignment-to-same-variable
if foo():
    z = not foo()
else:
    z = other
```

```snapshot
error[SIM108]: Use ternary operator `z = not foo() if foo() else other` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:32:1
   |
32 | / if foo():
33 | |     z = not foo()
34 | | else:
35 | |     z = other
   | |_____________^
help: Replace `if`-`else`-block with `z = not foo() if foo() else other`
   |
31 | # snapshot: if-else-assignment-to-same-variable
   - if foo():
   -     z = not foo()
   - else:
   -     z = other
32 + z = not foo() if foo() else other
33 | # snapshot: if-else-assignment-to-same-variable
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix preserves the quote style of f-strings in each branch.

```py
# snapshot: if-else-assignment-to-same-variable
if cond:
    var = "str"
else:
    var = f"{first}-{second}"
```

```snapshot
error[SIM108]: Use ternary operator `var = "str" if cond else f"{first}-{second}"` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:37:1
   |
37 | / if cond:
38 | |     var = "str"
39 | | else:
40 | |     var = f"{first}-{second}"
   | |_____________________________^
help: Replace `if`-`else`-block with `var = "str" if cond else f"{first}-{second}"`
   |
36 | # snapshot: if-else-assignment-to-same-variable
   - if cond:
   -     var = "str"
   - else:
   -     var = f"{first}-{second}"
37 + var = "str" if cond else f"{first}-{second}"
38 | # snapshot: if-else-assignment-to-same-variable
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: if-else-assignment-to-same-variable
if cond:
    var = "str"
else:
    var = f'{first}-{second}'
```

<!-- fmt:on -->

```snapshot
error[SIM108]: Use ternary operator `var = "str" if cond else f'{first}-{second}'` instead of `if`-`else`-block
  --> src/mdtest_snippet.py:42:1
   |
42 | / if cond:
43 | |     var = "str"
44 | | else:
45 | |     var = f'{first}-{second}'
   | |_____________________________^
help: Replace `if`-`else`-block with `var = "str" if cond else f'{first}-{second}'`
   |
41 | # snapshot: if-else-assignment-to-same-variable
   - if cond:
   -     var = "str"
   - else:
   -     var = f'{first}-{second}'
42 + var = "str" if cond else f'{first}-{second}'
   |
note: This is an unsafe fix and may change runtime behavior
```

## Tab indentation and line length

A replacement that would exceed the configured line length is not suggested. Tabs count according to the configured tab width.

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
if True:
	if a:
		b = ccccccccccccccccccccccccccccccccccc
	else:
		b = ddddddddddddddddddddddddddddddddddd
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->
