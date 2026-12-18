# `str-format-unused-positional-arguments` (`F523`)

```toml
[lint]
select = ["F523"]
```

## Regression tests for [#15557]

These should both trigger the rule, but their fixes should not remove the `format` call. In the
first case, `format` will handle escaping `{{` to `{`, while in the second case, removing the
`format` call would suppress a `KeyError`:

```py
print("{{".format("!"))  # snapshot: str-format-unused-positional-arguments
print("{x}".format("!"))  # snapshot: str-format-unused-positional-arguments
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 0
 --> src/mdtest_snippet.py:1:7
  |
1 | print("{{".format("!"))  # snapshot: str-format-unused-positional-arguments
  |       ^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0
  |
  - print("{{".format("!"))  # snapshot: str-format-unused-positional-arguments
1 + print("{{".format())  # snapshot: str-format-unused-positional-arguments
2 | print("{x}".format("!"))  # snapshot: str-format-unused-positional-arguments
  |


error[F523]: `.format` call has unused arguments at position(s): 0
 --> src/mdtest_snippet.py:2:7
  |
2 | print("{x}".format("!"))  # snapshot: str-format-unused-positional-arguments
  |       ^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0
  |
1 | print("{{".format("!"))  # snapshot: str-format-unused-positional-arguments
  - print("{x}".format("!"))  # snapshot: str-format-unused-positional-arguments
2 + print("{x}".format())  # snapshot: str-format-unused-positional-arguments
  |
```

## Positional format arguments

```toml
target-version = "py315"
lint.select = ["F523"]
```

Explicit field indexes and nested format specifications determine which positional arguments are
used. Not every unused-index pattern can be fixed safely.

```py
# snapshot: str-format-unused-positional-arguments
"{0}".format(1, 2)  # F523
# snapshot: str-format-unused-positional-arguments
"{1}".format(1, 2, 3)  # F523
"{1:{0}}".format(1, 2)  # No issues
# snapshot: str-format-unused-positional-arguments
"{1:{0}}".format(1, 2, 3)  # F523
# snapshot: str-format-unused-positional-arguments
"{0}{2}".format(1, 2)  # F523, # F524
# snapshot: str-format-unused-positional-arguments
"{1.arg[1]!r:0{2['arg']}{1}}".format(1, 2, 3, 4)  # F523
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 1
 --> src/mdtest_snippet.py:2:1
  |
2 | "{0}".format(1, 2)  # F523
  | ^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 1
  |
1 | # snapshot: str-format-unused-positional-arguments
  - "{0}".format(1, 2)  # F523
2 + "{0}".format(1, )  # F523
3 | # snapshot: str-format-unused-positional-arguments
  |


error[F523]: `.format` call has unused arguments at position(s): 0, 2
 --> src/mdtest_snippet.py:4:1
  |
4 | "{1}".format(1, 2, 3)  # F523
  | ^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0, 2


error[F523]: `.format` call has unused arguments at position(s): 2
 --> src/mdtest_snippet.py:7:1
  |
7 | "{1:{0}}".format(1, 2, 3)  # F523
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 2
  |
6 | # snapshot: str-format-unused-positional-arguments
  - "{1:{0}}".format(1, 2, 3)  # F523
7 + "{1:{0}}".format(1, 2, )  # F523
8 | # snapshot: str-format-unused-positional-arguments
  |


error[F523]: `.format` call has unused arguments at position(s): 1
 --> src/mdtest_snippet.py:9:1
  |
9 | "{0}{2}".format(1, 2)  # F523, # F524
  | ^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 1
   |
8  | # snapshot: str-format-unused-positional-arguments
   - "{0}{2}".format(1, 2)  # F523, # F524
9  + "{0}{2}".format(1, )  # F523, # F524
10 | # snapshot: str-format-unused-positional-arguments
   |


error[F523]: `.format` call has unused arguments at position(s): 0, 3
  --> src/mdtest_snippet.py:11:1
   |
11 | "{1.arg[1]!r:0{2['arg']}{1}}".format(1, 2, 3, 4)  # F523
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0, 3
```

Implicit field numbers, including nested fields, also consume positional arguments.

```py
# snapshot: str-format-unused-positional-arguments
"{}".format(1, 2)  # F523
# snapshot: str-format-unused-positional-arguments
"{}".format(1, 2, 3)  # F523
"{:{}}".format(1, 2)  # No issues
# snapshot: str-format-unused-positional-arguments
"{:{}}".format(1, 2, 3)  # F523
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 1
  --> src/mdtest_snippet.py:13:1
   |
13 | "{}".format(1, 2)  # F523
   | ^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 1
   |
12 | # snapshot: str-format-unused-positional-arguments
   - "{}".format(1, 2)  # F523
13 + "{}".format(1, )  # F523
14 | # snapshot: str-format-unused-positional-arguments
   |


error[F523]: `.format` call has unused arguments at position(s): 1, 2
  --> src/mdtest_snippet.py:15:1
   |
15 | "{}".format(1, 2, 3)  # F523
   | ^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 1, 2
   |
14 | # snapshot: str-format-unused-positional-arguments
   - "{}".format(1, 2, 3)  # F523
15 + "{}".format(1, )  # F523
16 | "{:{}}".format(1, 2)  # No issues
   |


error[F523]: `.format` call has unused arguments at position(s): 2
  --> src/mdtest_snippet.py:18:1
   |
18 | "{:{}}".format(1, 2, 3)  # F523
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 2
   |
17 | # snapshot: str-format-unused-positional-arguments
   - "{:{}}".format(1, 2, 3)  # F523
18 + "{:{}}".format(1, 2, )  # F523
19 | "{0}{1}".format(*args)  # No issues
   |
```

Ruff leaves unpacked arguments alone when their usage cannot be established, while reporting unused
explicit arguments.

```py
"{0}{1}".format(*args)  # No issues
"{0}{1}".format(1, *args)  # No issues
"{0}{1}".format(1, 2, *args)  # No issues
# snapshot: str-format-unused-positional-arguments
"{0}{1}".format(1, 2, 3, *args)  # F523
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 2
  --> src/mdtest_snippet.py:23:1
   |
23 | "{0}{1}".format(1, 2, 3, *args)  # F523
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 2
```

Quoted characters inside the format string do not change which arguments are unused.

```py
# snapshot: str-format-unused-positional-arguments
"''1{0}".format(1, 2, 3)  # F523
# snapshot: str-format-unused-positional-arguments
'""{1}{0}'.format(1, 2, 3)  # F523
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 1, 2
  --> src/mdtest_snippet.py:25:1
   |
25 | "''1{0}".format(1, 2, 3)  # F523
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 1, 2
   |
24 | # snapshot: str-format-unused-positional-arguments
   - "''1{0}".format(1, 2, 3)  # F523
25 + "''1{0}".format(1, )  # F523
26 | # snapshot: str-format-unused-positional-arguments
   |


error[F523]: `.format` call has unused arguments at position(s): 2
  --> src/mdtest_snippet.py:27:1
   |
27 | '""{1}{0}'.format(1, 2, 3)  # F523
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 2
   |
26 | # snapshot: str-format-unused-positional-arguments
   - '""{1}{0}'.format(1, 2, 3)  # F523
27 + '""{1}{0}'.format(1, 2, )  # F523
28 | # snapshot: str-format-unused-positional-arguments
   |
```

Dropping an earlier positional argument could change the remaining field indexes, so those cases are
reported without a fix.

```py
# snapshot: str-format-unused-positional-arguments
"{1}{2}".format(1, 2, 3)  # F523, # F524
# snapshot: str-format-unused-positional-arguments
"{1}{3}".format(1, 2, 3, 4)  # F523, # F524
# snapshot: str-format-unused-positional-arguments
"{1} {8}".format(0, 1)  # F523, # F524
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 0
  --> src/mdtest_snippet.py:29:1
   |
29 | "{1}{2}".format(1, 2, 3)  # F523, # F524
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0


error[F523]: `.format` call has unused arguments at position(s): 0, 2
  --> src/mdtest_snippet.py:31:1
   |
31 | "{1}{3}".format(1, 2, 3, 4)  # F523, # F524
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0, 2


error[F523]: `.format` call has unused arguments at position(s): 0
  --> src/mdtest_snippet.py:33:1
   |
33 | "{1} {8}".format(0, 1)  # F523, # F524
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0
```

The check preserves multiline call syntax and can remove a final argument while keeping keyword
arguments.

<!-- fmt:off -->

```py
# snapshot: str-format-unused-positional-arguments
(''
.format(2))

# snapshot: str-format-unused-positional-arguments
"Hello".format("world")
# snapshot: str-format-unused-positional-arguments
"Hello".format("world", key="value")

```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 0
  --> src/mdtest_snippet.py:35:2
   |
35 |   (''
   |  __^
36 | | .format(2))
   | |__________^
help: Remove unused positional arguments at position(s): 0
   |
34 | # snapshot: str-format-unused-positional-arguments
   - (''
   - .format(2))
35 + ('')
36 |
   |


error[F523]: `.format` call has unused arguments at position(s): 0
  --> src/mdtest_snippet.py:39:1
   |
39 | "Hello".format("world")
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0
   |
38 | # snapshot: str-format-unused-positional-arguments
   - "Hello".format("world")
39 + "Hello"
40 | # snapshot: str-format-unused-positional-arguments
   |


error[F523]: `.format` call has unused arguments at position(s): 0
  --> src/mdtest_snippet.py:41:1
   |
41 | "Hello".format("world", key="value")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 0
   |
40 | # snapshot: str-format-unused-positional-arguments
   - "Hello".format("world", key="value")
41 + "Hello".format(key="value")
42 |
   |
```

<!-- fmt:on -->

For <https://github.com/astral-sh/ruff/issues/18806>, dropping an unused argument with side effects
is unsafe; a side effect in an argument that remains does not make removal unsafe.

```py
# snapshot: str-format-unused-positional-arguments
"Hello, {0}".format("world", print(1))

# snapshot: str-format-unused-positional-arguments
"Hello, {0}".format(print(1), "Pikachu")
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 1
  --> src/mdtest_snippet.py:44:1
   |
44 | "Hello, {0}".format("world", print(1))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 1
   |
43 | # snapshot: str-format-unused-positional-arguments
   - "Hello, {0}".format("world", print(1))
44 + "Hello, {0}".format("world", )
45 |
   |
note: This is an unsafe fix and may change runtime behavior


error[F523]: `.format` call has unused arguments at position(s): 1
  --> src/mdtest_snippet.py:47:1
   |
47 | "Hello, {0}".format(print(1), "Pikachu")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 1
   |
46 | # snapshot: str-format-unused-positional-arguments
   - "Hello, {0}".format(print(1), "Pikachu")
47 + "Hello, {0}".format(print(1), )
   |
```

## Escaped quotation marks

Escaped quotation marks in the format string are preserved when unused arguments are removed.

```toml
target-version = "py315"
lint.select = ["F523"]
```

<!-- fmt:off -->

```py
# snapshot: str-format-unused-positional-arguments
"\"\"{1}{0}".format(1, 2, 3)  # F523
```

```snapshot
error[F523]: `.format` call has unused arguments at position(s): 2
 --> src/mdtest_snippet.py:2:1
  |
2 | "\"\"{1}{0}".format(1, 2, 3)  # F523
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused positional arguments at position(s): 2
  |
1 | # snapshot: str-format-unused-positional-arguments
  - "\"\"{1}{0}".format(1, 2, 3)  # F523
2 + "\"\"{1}{0}".format(1, 2, )  # F523
  |
```

<!-- fmt:on -->

[#15557]: https://github.com/astral-sh/ruff/issues/15557
