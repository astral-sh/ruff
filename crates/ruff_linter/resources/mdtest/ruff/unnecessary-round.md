# `unnecessary-round` (`RUF057`)

```toml
target-version = "py315"
lint.select = ["RUF057"]
```

## Rounding integer values

Rounding an integer literal with no `ndigits`, `None`, or a nonnegative literal is unnecessary
and safely removable. Negative or nonliteral `ndigits` values are accepted.

```py
inferred_int = 1
inferred_float = 1.0


# snapshot: unnecessary-round
round(42)  # Error (safe)
# snapshot: unnecessary-round
round(42, None)  # Error (safe)
# snapshot: unnecessary-round
round(42, 2)  # Error (safe)
round(42, -2)  # No error
round(42, inferred_int)  # No error
round(42, 3 + 4)  # No error
round(42, foo)  # No error
```

```snapshot
error[RUF057]: Value being rounded is already an integer
 --> src/mdtest_snippet.py:6:1
  |
6 | round(42)  # Error (safe)
  | ^^^^^^^^^
help: Remove unnecessary `round` call
  |
5 | # snapshot: unnecessary-round
  - round(42)  # Error (safe)
6 + 42  # Error (safe)
7 | # snapshot: unnecessary-round
  |


error[RUF057]: Value being rounded is already an integer
 --> src/mdtest_snippet.py:8:1
  |
8 | round(42, None)  # Error (safe)
  | ^^^^^^^^^^^^^^^
help: Remove unnecessary `round` call
  |
7 | # snapshot: unnecessary-round
  - round(42, None)  # Error (safe)
8 + 42  # Error (safe)
9 | # snapshot: unnecessary-round
  |


error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:10:1
   |
10 | round(42, 2)  # Error (safe)
   | ^^^^^^^^^^^^
help: Remove unnecessary `round` call
   |
9  | # snapshot: unnecessary-round
   - round(42, 2)  # Error (safe)
10 + 42  # Error (safe)
11 | round(42, -2)  # No error
   |
```

A floating-point input is not known to be unchanged by rounding.

```py
round(42.0)  # No error
round(42.0, None)  # No error
round(42.0, 2)  # No error
round(42.0, -2)  # No error
round(42.0, inferred_int)  # No error
round(42.0, 3 + 4)  # No error
round(42.0, foo)  # No error
```

An arithmetic expression known to be an integer receives the same safe fix.

```py
# snapshot: unnecessary-round
round(4 + 2)  # Error (safe)
# error: 1 [unnecessary-round] "Value being rounded is already an integer"
round(4 + 2, None)  # Error (safe)
# error: 1 [unnecessary-round] "Value being rounded is already an integer"
round(4 + 2, 2)  # Error (safe)
round(4 + 2, -2)  # No error
round(4 + 2, inferred_int)  # No error
round(4 + 2, 3 + 4)  # No error
round(4 + 2, foo)  # No error
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:23:1
   |
23 | round(4 + 2)  # Error (safe)
   | ^^^^^^^^^^^^
help: Remove unnecessary `round` call
   |
22 | # snapshot: unnecessary-round
   - round(4 + 2)  # Error (safe)
23 + 4 + 2  # Error (safe)
24 | # error: 1 [unnecessary-round] "Value being rounded is already an integer"
   |
```

Floating-point arithmetic is accepted.

```py
round(4.0 + 2.0)  # No error
round(4.0 + 2.0, None)  # No error
round(4.0 + 2.0, 2)  # No error
round(4.0 + 2.0, -2)  # No error
round(4.0 + 2.0, inferred_int)  # No error
round(4.0 + 2.0, 3 + 4)  # No error
round(4.0 + 2.0, foo)  # No error
```

An inferred integer binding is reported, but replacing the call is unsafe.

```py
# snapshot: unnecessary-round
round(inferred_int)  # Error (unsafe)
# snapshot: unnecessary-round
round(inferred_int, None)  # Error (unsafe)
# snapshot: unnecessary-round
round(inferred_int, 2)  # Error (unsafe)
round(inferred_int, -2)  # No error
round(inferred_int, inferred_int)  # No error
round(inferred_int, 3 + 4)  # No error
round(inferred_int, foo)  # No error
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:40:1
   |
40 | round(inferred_int)  # Error (unsafe)
   | ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `round` call
   |
39 | # snapshot: unnecessary-round
   - round(inferred_int)  # Error (unsafe)
40 + inferred_int  # Error (unsafe)
41 | # snapshot: unnecessary-round
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:42:1
   |
42 | round(inferred_int, None)  # Error (unsafe)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `round` call
   |
41 | # snapshot: unnecessary-round
   - round(inferred_int, None)  # Error (unsafe)
42 + inferred_int  # Error (unsafe)
43 | # snapshot: unnecessary-round
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:44:1
   |
44 | round(inferred_int, 2)  # Error (unsafe)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `round` call
   |
43 | # snapshot: unnecessary-round
   - round(inferred_int, 2)  # Error (unsafe)
44 + inferred_int  # Error (unsafe)
45 | round(inferred_int, -2)  # No error
   |
note: This is an unsafe fix and may change runtime behavior
```

An inferred floating-point binding is accepted.

```py
round(inferred_float)  # No error
round(inferred_float, None)  # No error
round(inferred_float, 2)  # No error
round(inferred_float, -2)  # No error
round(inferred_float, inferred_int)  # No error
round(inferred_float, 3 + 4)  # No error
round(inferred_float, foo)  # No error
```

A value whose type is unknown is not reported.

```py
round(lorem)  # No error
round(lorem, None)  # No error
round(lorem, 2)  # No error
round(lorem, -2)  # No error
round(lorem, inferred_int)  # No error
round(lorem, 3 + 4)  # No error
round(lorem, foo)  # No error
```

The fix retains parentheses around an argument spanning multiple lines
([#15598](https://github.com/astral-sh/ruff/issues/15598)).

<!-- fmt:off -->

```py

# snapshot: unnecessary-round
round(-
1)
# snapshot: unnecessary-round
round(1
*1
)
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:65:1
   |
65 | / round(-
66 | | 1)
   | |__^
help: Remove unnecessary `round` call
   |
64 | # snapshot: unnecessary-round
   - round(-
65 + (-
66 | 1)
   |


error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:68:1
   |
68 | / round(1
69 | | *1
70 | | )
   | |_^
help: Remove unnecessary `round` call
   |
67 | # snapshot: unnecessary-round
   - round(1
   - *1
   - )
68 + (1
69 + *1)
70 |
   |
```

<!-- fmt:on -->

A comment inside the removed call makes the fix unsafe.

<!-- fmt:off -->

```py

# snapshot: unnecessary-round
round(# a comment
17
)
# snapshot: unnecessary-round
round(
    17 # a comment
)
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:73:1
   |
73 | / round(# a comment
74 | | 17
75 | | )
   | |_^
help: Remove unnecessary `round` call
   |
72 | # snapshot: unnecessary-round
   - round(# a comment
73 | 17
   - )
74 | # snapshot: unnecessary-round
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:77:1
   |
77 | / round(
78 | |     17 # a comment
79 | | )
   | |_^
help: Remove unnecessary `round` call
   |
76 | # snapshot: unnecessary-round
   - round(
   -     17 # a comment
   - )
77 + 17
78 | print(round(125, **{"ndigits": -2}))
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Unpacked positional or keyword arguments can supply negative `ndigits`, so these calls are not
rewritten ([#21209](https://github.com/astral-sh/ruff/issues/21209)).

```py
print(round(125, **{"ndigits": -2}))
print(round(125, *[-2]))
```

An assignment expression remains parenthesized after the call is removed.

```py
# snapshot: unnecessary-round
round(value := 1)
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:83:1
   |
83 | round(value := 1)
   | ^^^^^^^^^^^^^^^^^
help: Remove unnecessary `round` call
   |
82 | # snapshot: unnecessary-round
   - round(value := 1)
83 + (value := 1)
84 | # snapshot: unnecessary-round
   |
```

An integer literal still needs parentheses before attribute access.

```py
# snapshot: unnecessary-round
round(1).real
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:85:1
   |
85 | round(1).real
   | ^^^^^^^^
help: Remove unnecessary `round` call
   |
84 | # snapshot: unnecessary-round
   - round(1).real
85 + (1).real
86 |
   |
```

Parentheses keep the replacement separate from an adjacent keyword.

<!-- fmt:off -->

```py

# snapshot: unnecessary-round
round(1)and True
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:88:1
   |
88 | round(1)and True
   | ^^^^^^^^
help: Remove unnecessary `round` call
   |
87 | # snapshot: unnecessary-round
   - round(1)and True
88 + (1)and True
89 |
   |
```

<!-- fmt:on -->

Parentheses around the callee are removed along with the call.

<!-- fmt:off -->

```py

def parenthesized_callee():
    # snapshot: unnecessary-round
    return(round)(1)
```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:92:11
   |
92 |     return(round)(1)
   |           ^^^^^^^^^^
help: Remove unnecessary `round` call
   |
91 |     # snapshot: unnecessary-round
   -     return(round)(1)
92 +     return(1)
93 |
   |
```

<!-- fmt:on -->

A comment within explicit argument parentheses is preserved, but the fix is unsafe.

<!-- fmt:off -->

```py

# snapshot: unnecessary-round
round((  # Keep the argument comment.
    1
))

```

```snapshot
error[RUF057]: Value being rounded is already an integer
  --> src/mdtest_snippet.py:95:1
   |
95 | / round((  # Keep the argument comment.
96 | |     1
97 | | ))
   | |__^
help: Remove unnecessary `round` call
   |
94 | # snapshot: unnecessary-round
   - round((  # Keep the argument comment.
95 + (  # Keep the argument comment.
96 |     1
   - ))
97 + )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
