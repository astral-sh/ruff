# `unclear-boolean-precedence` (`RUF021`)

```toml
target-version = "py315"
lint.select = ["RUF021"]
```

## Boolean operator precedence

`and` binds more tightly than `or`. Ruff safely adds parentheses around an unparenthesized
conjunction in a mixed chain, including when the line has a long trailing comment. See Python’s
[operator precedence](https://docs.python.org/3/reference/expressions.html#operator-precedence).

<!-- fmt:off -->

```py

a, b, c = 1, 0, 2
# snapshot: unclear-boolean-precedence
x = a or b and c  # RUF021: => `a or (b and c)`
# snapshot: unclear-boolean-precedence
x = a or b and c  # looooooooooooooooooooooooooooooong comment but it won't prevent an autofix
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
 --> src/mdtest_snippet.py:4:10
  |
4 | x = a or b and c  # RUF021: => `a or (b and c)`
  |          ^^^^^^^
help: Parenthesize the `and` subexpression
  |
3 | # snapshot: unclear-boolean-precedence
  - x = a or b and c  # RUF021: => `a or (b and c)`
4 + x = a or (b and c)  # RUF021: => `a or (b and c)`
5 | # snapshot: unclear-boolean-precedence
  |


error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
 --> src/mdtest_snippet.py:6:10
  |
6 | x = a or b and c  # looooooooooooooooooooooooooooooong comment but it won't prevent an autofix
  |          ^^^^^^^
help: Parenthesize the `and` subexpression
  |
5 | # snapshot: unclear-boolean-precedence
  - x = a or b and c  # looooooooooooooooooooooooooooooong comment but it won't prevent an autofix
6 + x = a or (b and c)  # looooooooooooooooooooooooooooooong comment but it won't prevent an autofix
7 | a, b, c = 0, 1, 2
  |
```

<!-- fmt:on -->

A conjunction before `or` is parenthesized too.

```py
a, b, c = 0, 1, 2
# snapshot: unclear-boolean-precedence
y = a and b or c  # RUF021: => `(a and b) or c`
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
 --> src/mdtest_snippet.py:9:5
  |
9 | y = a and b or c  # RUF021: => `(a and b) or c`
  |     ^^^^^^^
help: Parenthesize the `and` subexpression
   |
8  | # snapshot: unclear-boolean-precedence
   - y = a and b or c  # RUF021: => `(a and b) or c`
9  + y = (a and b) or c  # RUF021: => `(a and b) or c`
10 | a, b, c, d = 1, 2, 0, 3
   |
```

The same fix makes precedence explicit in an `if` condition.

```py
a, b, c, d = 1, 2, 0, 3
# snapshot: unclear-boolean-precedence
if a or b or c and d:  # RUF021: => `a or b or (c and d)`
    pass
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:12:14
   |
12 | if a or b or c and d:  # RUF021: => `a or b or (c and d)`
   |              ^^^^^^^
help: Parenthesize the `and` subexpression
   |
11 | # snapshot: unclear-boolean-precedence
   - if a or b or c and d:  # RUF021: => `a or b or (c and d)`
12 + if a or b or (c and d):  # RUF021: => `a or b or (c and d)`
13 |     pass
   |
```

Mixed operators are reported in an `elif` condition as well.

```py
a, b, c, d = 0, 0, 2, 3

if bool():
    pass
# snapshot: unclear-boolean-precedence
elif a or b and c or d:  # RUF021: => `a or (b and c) or d`
    pass
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:19:11
   |
19 | elif a or b and c or d:  # RUF021: => `a or (b and c) or d`
   |           ^^^^^^^
help: Parenthesize the `and` subexpression
   |
18 | # snapshot: unclear-boolean-precedence
   - elif a or b and c or d:  # RUF021: => `a or (b and c) or d`
19 + elif a or (b and c) or d:  # RUF021: => `a or (b and c) or d`
20 |     pass
   |
```

Each conjunction in a `while` condition gets its own diagnostic and fix.

```py
a, b, c, d = 0, 1, 0, 2
# snapshot: unclear-boolean-precedence
# snapshot: unclear-boolean-precedence
while a and b or c and d:  # RUF021: => `(a and b) or (c and d)`
    pass
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:24:7
   |
24 | while a and b or c and d:  # RUF021: => `(a and b) or (c and d)`
   |       ^^^^^^^
help: Parenthesize the `and` subexpression
   |
23 | # snapshot: unclear-boolean-precedence
   - while a and b or c and d:  # RUF021: => `(a and b) or (c and d)`
24 + while (a and b) or c and d:  # RUF021: => `(a and b) or (c and d)`
25 |     pass
   |


error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:24:18
   |
24 | while a and b or c and d:  # RUF021: => `(a and b) or (c and d)`
   |                  ^^^^^^^
help: Parenthesize the `and` subexpression
   |
23 | # snapshot: unclear-boolean-precedence
   - while a and b or c and d:  # RUF021: => `(a and b) or (c and d)`
24 + while a and b or (c and d):  # RUF021: => `(a and b) or (c and d)`
25 |     pass
   |
```

A filter in a comprehension is checked in the same way.

```py
b, c, d, e = 2, 3, 0, 4
# snapshot: unclear-boolean-precedence
z = [a for a in range(5) if a or b or c or d and e]
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:28:44
   |
28 | z = [a for a in range(5) if a or b or c or d and e]
   |                                            ^^^^^^^
help: Parenthesize the `and` subexpression
   |
27 | # snapshot: unclear-boolean-precedence
   - z = [a for a in range(5) if a or b or c or d and e]
28 + z = [a for a in range(5) if a or b or c or (d and e)]
29 | a, b, c, d = 0, 1, 3, 0
   |
```

`not` binds more tightly than both operators. Ruff only parenthesizes the conjunction, preserving
any existing parentheses around its operand.

```py
a, b, c, d = 0, 1, 3, 0
# snapshot: unclear-boolean-precedence
assert not a and b or c or d  # RUF021: => `(not a and b) or c or d`

# snapshot: unclear-boolean-precedence
if (not a) and b or c or d:  # RUF021: => `((not a) and b) or c or d`
    if (not a and b) or c or d:  # OK
        pass
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:31:8
   |
31 | assert not a and b or c or d  # RUF021: => `(not a and b) or c or d`
   |        ^^^^^^^^^^^
help: Parenthesize the `and` subexpression
   |
30 | # snapshot: unclear-boolean-precedence
   - assert not a and b or c or d  # RUF021: => `(not a and b) or c or d`
31 + assert (not a and b) or c or d  # RUF021: => `(not a and b) or c or d`
32 |
   |


error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:34:4
   |
34 | if (not a) and b or c or d:  # RUF021: => `((not a) and b) or c or d`
   |    ^^^^^^^^^^^^^
help: Parenthesize the `and` subexpression
   |
33 | # snapshot: unclear-boolean-precedence
   - if (not a) and b or c or d:  # RUF021: => `((not a) and b) or c or d`
34 + if ((not a) and b) or c or d:  # RUF021: => `((not a) and b) or c or d`
35 |     if (not a and b) or c or d:  # OK
   |
```

Chains using only `and` or only `or` are accepted.

```py
x = not a and c  # OK

if a or b or c:  # OK
    pass

while a and b and c:  # OK
    pass
```

An unparenthesized `not` does not trigger this rule on its own.

```py
x = not a or not b or not c  # OK
```

Already parenthesized combinations are accepted.

```py
a, b, c = 1, 0, 2
x = a or (b and c)  # OK
x2 = (a or b) and c  # OK
x3 = (a or b) or c  # OK
x4 = (a and b) and c  # OK
```

Either explicit grouping of `and` and `or` is accepted.

```py
a, b, c = 0, 1, 2
y = (a and b) or c  # OK
yy = a and (b or c)  # OK
```

Explicit grouping is also accepted in `if` and `elif` conditions.

```py
a, b, c, d = 1, 2, 0, 3
if a or b or (c and d):  # OK
    pass

a, b, c, d = 0, 0, 2, 3

if bool():
    pass
elif a or (b and c) or d:  # OK
    pass
```

The same holds for loops and comprehension filters.

```py
a, b, c, d = 0, 1, 0, 2
while (a and b) or (c and d):  # OK
    pass

b, c, d, e = 2, 3, 0, 4
z = [a for a in range(5) if a or b or c or (d and e)]  # OK
```

Parenthesized negations and conjunctions are accepted in nested conditions and assertions.

```py
a, b = 1, 2
if (not a) or b:  # OK
    if (not a) and b:  # OK
        pass

a, b, c, d = 0, 1, 3, 0
assert ((not a) and b) or c or d  # OK
```

## Comments in multiline conditions

Parenthesizing each `and` chain preserves comments both inside and between the chains.

<!-- fmt:off -->

```py
if (
    some_reasonably_long_condition
    # snapshot: unclear-boolean-precedence
    or some_other_reasonably_long_condition
    and some_third_reasonably_long_condition
    # snapshot: unclear-boolean-precedence
    or some_fourth_reasonably_long_condition
    and some_fifth_reasonably_long_condition
    # a comment
    and some_sixth_reasonably_long_condition
    and some_seventh_reasonably_long_condition
    # another comment
    or some_eighth_reasonably_long_condition
):
    pass
```

```snapshot
error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
 --> src/mdtest_snippet.py:4:8
  |
4 |       or some_other_reasonably_long_condition
  |  ________^
5 | |     and some_third_reasonably_long_condition
  | |____________________________________________^
help: Parenthesize the `and` subexpression
  |
3 |     # snapshot: unclear-boolean-precedence
  -     or some_other_reasonably_long_condition
  -     and some_third_reasonably_long_condition
4 +     or (some_other_reasonably_long_condition
5 +     and some_third_reasonably_long_condition)
6 |     # snapshot: unclear-boolean-precedence
  |


error[RUF021]: Parenthesize `a and b` expressions when chaining `and` and `or` together, to make the precedence clear
  --> src/mdtest_snippet.py:7:8
   |
 7 |       or some_fourth_reasonably_long_condition
   |  ________^
 8 | |     and some_fifth_reasonably_long_condition
 9 | |     # a comment
10 | |     and some_sixth_reasonably_long_condition
11 | |     and some_seventh_reasonably_long_condition
   | |______________________________________________^
help: Parenthesize the `and` subexpression
   |
6  |     # snapshot: unclear-boolean-precedence
   -     or some_fourth_reasonably_long_condition
7  +     or (some_fourth_reasonably_long_condition
8  |     and some_fifth_reasonably_long_condition
9  |     # a comment
10 |     and some_sixth_reasonably_long_condition
   -     and some_seventh_reasonably_long_condition
11 +     and some_seventh_reasonably_long_condition)
12 |     # another comment
   |
```

<!-- fmt:on -->
