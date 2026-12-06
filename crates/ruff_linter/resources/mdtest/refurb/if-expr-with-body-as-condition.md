# `if-expr-with-body-as-condition` (`FURB110`)

```toml
target-version = "py315"
lint.select = ["FURB110"]
```

## Repeated condition

A conditional expression that returns its condition when truthy can use `or`. The fix is unsafe
when evaluating the repeated expression has effects.

```py
z = x if x else y  # snapshot: if-expr-with-body-as-condition
z = x() if x() else y()  # snapshot: if-expr-with-body-as-condition
```

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
 --> src/mdtest_snippet.py:1:5
  |
1 | z = x if x else y  # snapshot: if-expr-with-body-as-condition
  |     ^^^^^^^^^^^^^
help: Replace with `or` operator
  |
  - z = x if x else y  # snapshot: if-expr-with-body-as-condition
1 + z = x or y  # snapshot: if-expr-with-body-as-condition
2 | z = x() if x() else y()  # snapshot: if-expr-with-body-as-condition
  |


error[FURB110]: Replace ternary `if` expression with `or` operator
 --> src/mdtest_snippet.py:2:5
  |
2 | z = x() if x() else y()  # snapshot: if-expr-with-body-as-condition
  |     ^^^^^^^^^^^^^^^^^^^
help: Replace with `or` operator
  |
1 | z = x if x else y  # snapshot: if-expr-with-body-as-condition
  - z = x() if x() else y()  # snapshot: if-expr-with-body-as-condition
2 + z = x() or y()  # snapshot: if-expr-with-body-as-condition
  |
note: This is an unsafe fix and may change runtime behavior
```

## Parentheses and comments

Parentheses needed to retain comments are kept, while comments removed with the repeated condition
make the fix unsafe.

<!-- fmt:off -->

```py
# snapshot: if-expr-with-body-as-condition
z = x if (
    # Test for x.
    x
) else (
    # Test for y.
    y
)

```

<!-- fmt:on -->

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
 --> src/mdtest_snippet.py:2:5
  |
2 |   z = x if (
  |  _____^
3 | |     # Test for x.
4 | |     x
5 | | ) else (
6 | |     # Test for y.
7 | |     y
8 | | )
  | |_^
help: Replace with `or` operator
  |
1 | # snapshot: if-expr-with-body-as-condition
  - z = x if (
2 + z = (
3 |     # Test for x.
4 |     x
  - ) else (
5 + ) or (
6 |     # Test for y.
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
z = (
    # snapshot: if-expr-with-body-as-condition
    x if (
        # Test for x.
        x
    ) else (
        # Test for y.
        y
    )
)

```

<!-- fmt:on -->

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
  --> src/mdtest_snippet.py:12:5
   |
12 | /     x if (
13 | |         # Test for x.
14 | |         x
15 | |     ) else (
16 | |         # Test for y.
17 | |         y
18 | |     )
   | |_____^
help: Replace with `or` operator
   |
11 |     # snapshot: if-expr-with-body-as-condition
   -     x if (
12 +     (
13 |         # Test for x.
14 |         x
   -     ) else (
15 +     ) or (
16 |         # Test for y.
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
z = (
    # snapshot: if-expr-with-body-as-condition
    x if
    # If true, use x.
    x
    # Otherwise, use y.
    else
    y
)

```

<!-- fmt:on -->

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
  --> src/mdtest_snippet.py:23:5
   |
23 | /     x if
24 | |     # If true, use x.
25 | |     x
26 | |     # Otherwise, use y.
27 | |     else
28 | |     y
   | |_____^
help: Replace with `or` operator
   |
22 |     # snapshot: if-expr-with-body-as-condition
   -     x if
   -     # If true, use x.
   -     x
   -     # Otherwise, use y.
   -     else
   -     y
23 +     x or y
24 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

A conditional fallback is parenthesized so the `or` expression keeps its original precedence.

<!-- fmt:off -->

```py
z = (
    # snapshot: if-expr-with-body-as-condition
    x
    if x
    else y
    if y > 0
    else None
)

```

<!-- fmt:on -->

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
  --> src/mdtest_snippet.py:33:5
   |
33 | /     x
34 | |     if x
35 | |     else y
36 | |     if y > 0
37 | |     else None
   | |_____________^
help: Replace with `or` operator
   |
32 |     # snapshot: if-expr-with-body-as-condition
   -     x
   -     if x
   -     else y
33 +     x or (y
34 |     if y > 0
   -     else None
35 +     else None)
36 | )
   |
```

A comment between the condition and the `else` branch is removed by an unsafe fix.

```py
z = (
    # snapshot: if-expr-with-body-as-condition
    x
    if x
    # text
    else y
)
```

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
  --> src/mdtest_snippet.py:42:5
   |
42 | /     x
43 | |     if x
44 | |     # text
45 | |     else y
   | |__________^
help: Replace with `or` operator
   |
41 |     # snapshot: if-expr-with-body-as-condition
   -     x
   -     if x
   -     # text
   -     else y
42 +     x or y
43 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Explicit line continuations

The same safe replacement handles explicit line continuations in either part of the conditional
expression.

<!-- fmt:off -->

```py
# snapshot: if-expr-with-body-as-condition
z = x \
    if x else y  # FURB110

```

<!-- fmt:on -->

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
 --> src/mdtest_snippet.py:2:5
  |
2 |   z = x \
  |  _____^
3 | |     if x else y  # FURB110
  | |_______________^
help: Replace with `or` operator
  |
1 | # snapshot: if-expr-with-body-as-condition
  - z = x \
  -     if x else y  # FURB110
2 + z = x or y  # FURB110
3 |
  |
```

<!-- fmt:off -->

```py
# snapshot: if-expr-with-body-as-condition
z = x if x \
    else  \
        y  # FURB110

```

<!-- fmt:on -->

```snapshot
error[FURB110]: Replace ternary `if` expression with `or` operator
 --> src/mdtest_snippet.py:6:5
  |
6 |   z = x if x \
  |  _____^
7 | |     else  \
8 | |         y  # FURB110
  | |_________^
help: Replace with `or` operator
  |
5 | # snapshot: if-expr-with-body-as-condition
  - z = x if x \
  -     else  \
  -         y  # FURB110
6 + z = x or y  # FURB110
  |
```
