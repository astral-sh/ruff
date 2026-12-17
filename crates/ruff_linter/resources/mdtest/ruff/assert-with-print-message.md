# `assert-with-print-message` (`RUF030`)

```toml
target-version = "py315"
lint.select = ["RUF030"]
```

## Printed assertion messages

Using `print` as an assertion message is reported: it returns `None`. Ruff offers an unsafe
replacement with the printed text, joining implicitly concatenated literals.

<!-- fmt:off -->

```py
U00A0 = "\u00a0"

# snapshot: assert-with-print-message
assert True, print("This print is not intentional.")

# snapshot: assert-with-print-message
assert True, print("This print" " is not intentional.")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
 --> src/mdtest_snippet.py:4:14
  |
4 | assert True, print("This print is not intentional.")
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
  |
3 | # snapshot: assert-with-print-message
  - assert True, print("This print is not intentional.")
4 + assert True, "This print is not intentional."
5 |
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF030]: `print()` call in `assert` statement is likely unintentional
 --> src/mdtest_snippet.py:7:14
  |
7 | assert True, print("This print" " is not intentional.")
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
  |
6 | # snapshot: assert-with-print-message
  - assert True, print("This print" " is not intentional.")
7 + assert True, "This print is not intentional."
8 |
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Separate positional strings are joined with spaces, including when an argument itself contains
adjacent literals.

<!-- fmt:off -->

```py

# snapshot: assert-with-print-message
assert True, print("This print", "is not intentional")

# snapshot: assert-with-print-message
assert True, print("This " "print", "is not intentional.")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:10:14
   |
10 | assert True, print("This print", "is not intentional")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
9  | # snapshot: assert-with-print-message
   - assert True, print("This print", "is not intentional")
10 + assert True, "This print is not intentional"
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:13:14
   |
13 | assert True, print("This " "print", "is not intentional.")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
12 | # snapshot: assert-with-print-message
   - assert True, print("This " "print", "is not intentional.")
13 + assert True, "This print is not intentional."
14 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A nonliteral argument becomes an interpolation in an f-string. Different quote styles are combined
into one string.

<!-- fmt:off -->

```py

# snapshot: assert-with-print-message
assert True, print("This", print.__name__, "is not intentional.")

# snapshot: assert-with-print-message
assert True, print("This print", 'is not intentional', """and should be removed""")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:16:14
   |
16 | assert True, print("This", print.__name__, "is not intentional.")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
15 | # snapshot: assert-with-print-message
   - assert True, print("This", print.__name__, "is not intentional.")
16 + assert True, f"This {print.__name__} is not intentional."
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:19:14
   |
19 | assert True, print("This print", 'is not intentional', """and should be removed""")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
18 | # snapshot: assert-with-print-message
   - assert True, print("This print", 'is not intentional', """and should be removed""")
19 + assert True, "This print is not intentional and should be removed"
20 | # snapshot: assert-with-print-message
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A literal separator is preserved, and `sep=None` uses the default space.

```py
# snapshot: assert-with-print-message
assert True, print("This print", "is not intentional", sep="|")

# snapshot: assert-with-print-message
assert True, print("This print", "is not intentional", sep=None)
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:21:14
   |
21 | assert True, print("This print", "is not intentional", sep="|")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
20 | # snapshot: assert-with-print-message
   - assert True, print("This print", "is not intentional", sep="|")
21 + assert True, "This print|is not intentional"
22 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:24:14
   |
24 | assert True, print("This print", "is not intentional", sep=None)
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
23 | # snapshot: assert-with-print-message
   - assert True, print("This print", "is not intentional", sep=None)
24 + assert True, "This print is not intentional"
25 | # snapshot: assert-with-print-message
   |
note: This is an unsafe fix and may change runtime behavior
```

A variable separator is interpolated into an f-string.

```py
# snapshot: assert-with-print-message
assert True, print("This print", "is not intentional", sep=U00A0)
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:26:14
   |
26 | assert True, print("This print", "is not intentional", sep=U00A0)
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
25 | # snapshot: assert-with-print-message
   - assert True, print("This print", "is not intentional", sep=U00A0)
26 + assert True, f"This print{U00A0}is not intentional"
27 | # snapshot: assert-with-print-message
   |
note: This is an unsafe fix and may change runtime behavior
```

An f-string with no replacements simplifies to a string literal.

```py
# snapshot: assert-with-print-message
assert True, print(f"This f-string is just a literal.")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:28:14
   |
28 | assert True, print(f"This f-string is just a literal.")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
27 | # snapshot: assert-with-print-message
   - assert True, print(f"This f-string is just a literal.")
28 + assert True, "This f-string is just a literal."
29 | # snapshot: assert-with-print-message
   |
note: This is an unsafe fix and may change runtime behavior
```

Existing f-string replacements are preserved when joined with other arguments or a literal
separator.

```py
# snapshot: assert-with-print-message
assert True, print("This print", f"is not {'intentional':s}")

# snapshot: assert-with-print-message
assert True, print("This print", f"is not {'intentional':s}", sep="|")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:30:14
   |
30 | assert True, print("This print", f"is not {'intentional':s}")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
29 | # snapshot: assert-with-print-message
   - assert True, print("This print", f"is not {'intentional':s}")
30 + assert True, f"This print is not {'intentional':s}"
31 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:33:14
   |
33 | assert True, print("This print", f"is not {'intentional':s}", sep="|")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
32 | # snapshot: assert-with-print-message
   - assert True, print("This print", f"is not {'intentional':s}", sep="|")
33 + assert True, f"This print|is not {'intentional':s}"
34 | # snapshot: assert-with-print-message
   |
note: This is an unsafe fix and may change runtime behavior
```

A single f-string is kept, and an otherwise unused separator does not change its output.

```py
# snapshot: assert-with-print-message
assert True, print(f"This print is not {'intentional':s}")

# snapshot: assert-with-print-message
assert True, print(f"This print is not {'intentional':s}", sep="|")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:35:14
   |
35 | assert True, print(f"This print is not {'intentional':s}")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
34 | # snapshot: assert-with-print-message
   - assert True, print(f"This print is not {'intentional':s}")
35 + assert True, f"This print is not {'intentional':s}"
36 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:38:14
   |
38 | assert True, print(f"This print is not {'intentional':s}", sep="|")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
37 | # snapshot: assert-with-print-message
   - assert True, print(f"This print is not {'intentional':s}", sep="|")
38 + assert True, f"This print is not {'intentional':s}"
39 | condition = "True is True"
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiple nonliteral arguments and a variable separator all remain interpolated.

```py
condition = "True is True"
maintainer = "John Doe"
# snapshot: assert-with-print-message
assert True, print(
    "Unreachable due to", condition, f", ask {maintainer} for advice", sep=U00A0
)
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:42:14
   |
42 |   assert True, print(
   |  ______________^
43 | |     "Unreachable due to", condition, f", ask {maintainer} for advice", sep=U00A0
44 | | )
   | |_^
help: Remove `print`
   |
41 | # snapshot: assert-with-print-message
   - assert True, print(
   -     "Unreachable due to", condition, f", ask {maintainer} for advice", sep=U00A0
   - )
42 + assert True, f"Unreachable due to{U00A0}{condition}{U00A0}, ask {maintainer} for advice"
43 | # snapshot: assert-with-print-message
   |
note: This is an unsafe fix and may change runtime behavior
```

With no printed arguments, the unsafe fix removes the assertion message, whether or not a
separator is supplied.

```py
# snapshot: assert-with-print-message
assert True, print()

# snapshot: assert-with-print-message
assert True, print(sep=" ")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:46:14
   |
46 | assert True, print()
   |              ^^^^^^^
help: Remove `print`
   |
45 | # snapshot: assert-with-print-message
   - assert True, print()
46 + assert True
47 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:49:14
   |
49 | assert True, print(sep=" ")
   |              ^^^^^^^^^^^^^^
help: Remove `print`
   |
48 | # snapshot: assert-with-print-message
   - assert True, print(sep=" ")
49 + assert True
50 | def print(s: str):
   |
note: This is an unsafe fix and may change runtime behavior
```

A shadowed `print` function is accepted.

```py
def print(s: str):
    return "This is my assertion error message: " + s


assert True, print("this print shall not be removed.")
```

An explicit `builtins.print` call is still recognized after the unqualified name is shadowed.

```py
import builtins

# snapshot: assert-with-print-message
assert True, builtins.print("This print should be removed.")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
  --> src/mdtest_snippet.py:58:14
   |
58 | assert True, builtins.print("This print should be removed.")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
   |
57 | # snapshot: assert-with-print-message
   - assert True, builtins.print("This print should be removed.")
58 + assert True, "This print should be removed."
   |
note: This is an unsafe fix and may change runtime behavior
```

## Escaping joined messages

Ruff joins the printed arguments and escapes quotation marks in the replacement assertion message.

<!-- fmt:off -->

```py
# snapshot: assert-with-print-message
assert True, print("This print", 'is not "intentional"', """and "should" be 'removed'""")
```

```snapshot
error[RUF030]: `print()` call in `assert` statement is likely unintentional
 --> src/mdtest_snippet.py:2:14
  |
2 | assert True, print("This print", 'is not "intentional"', """and "should" be 'removed'""")
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `print`
  |
1 | # snapshot: assert-with-print-message
  - assert True, print("This print", 'is not "intentional"', """and "should" be 'removed'""")
2 + assert True, "This print is not \"intentional\" and \"should\" be 'removed'"
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
