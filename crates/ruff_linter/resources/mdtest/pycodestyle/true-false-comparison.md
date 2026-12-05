# `true-false-comparison` (`E712`)

```toml
target-version = "py315"
lint.select = ["E712"]
```

## Boolean comparisons in conditions

Comparing a condition to `True` or `False` is reported. The unsafe fix replaces a simple equality or
inequality test with the condition or its negation. Both operand orders are recognized.

```py
# snapshot: true-false-comparison
if res == True:
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `True`; use `res:` for truth checks
 --> src/mdtest_snippet.py:2:4
  |
2 | if res == True:
  |    ^^^^^^^^^^^
help: Replace with `res`
  |
1 | # snapshot: true-false-comparison
  - if res == True:
2 + if res:
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: true-false-comparison
if res != False:
    pass
```

```snapshot
error[E712]: Avoid inequality comparisons to `False`; use `res:` for truth checks
 --> src/mdtest_snippet.py:5:4
  |
5 | if res != False:
  |    ^^^^^^^^^^^^
help: Replace with `res`
  |
4 | # snapshot: true-false-comparison
  - if res != False:
5 + if res:
6 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: true-false-comparison
if True != res:
    pass
```

```snapshot
error[E712]: Avoid inequality comparisons to `True`; use `not res:` for false checks
 --> src/mdtest_snippet.py:8:4
  |
8 | if True != res:
  |    ^^^^^^^^^^^
help: Replace with `not res`
  |
7 | # snapshot: true-false-comparison
  - if True != res:
8 + if not res:
9 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: true-false-comparison
if False == res:
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `False`; use `not res:` for false checks
  --> src/mdtest_snippet.py:11:4
   |
11 | if False == res:
   |    ^^^^^^^^^^^^
help: Replace with `not res`
   |
10 | # snapshot: true-false-comparison
   - if False == res:
11 + if not res:
12 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Subscript expressions receive the same truth-check rewrite.

```py
# snapshot: true-false-comparison
if res[1] == True:
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `True`; use `res[1]:` for truth checks
  --> src/mdtest_snippet.py:14:4
   |
14 | if res[1] == True:
   |    ^^^^^^^^^^^^^^
help: Replace with `res[1]`
   |
13 | # snapshot: true-false-comparison
   - if res[1] == True:
14 + if res[1]:
15 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: true-false-comparison
if res[1] != False:
    pass
```

```snapshot
error[E712]: Avoid inequality comparisons to `False`; use `res[1]:` for truth checks
  --> src/mdtest_snippet.py:17:4
   |
17 | if res[1] != False:
   |    ^^^^^^^^^^^^^^^
help: Replace with `res[1]`
   |
16 | # snapshot: true-false-comparison
   - if res[1] != False:
17 + if res[1]:
18 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Both conditions of a nested conditional expression are checked separately. Each fix changes only
its own comparison.

```py
# snapshot: true-false-comparison
# snapshot: true-false-comparison
var = 1 if cond == True else -1 if cond == False else cond
```

```snapshot
error[E712]: Avoid equality comparisons to `True`; use `cond:` for truth checks
  --> src/mdtest_snippet.py:21:12
   |
21 | var = 1 if cond == True else -1 if cond == False else cond
   |            ^^^^^^^^^^^^
help: Replace with `cond`
   |
20 | # snapshot: true-false-comparison
   - var = 1 if cond == True else -1 if cond == False else cond
21 + var = 1 if cond else -1 if cond == False else cond
22 | # snapshot: true-false-comparison
   |
note: This is an unsafe fix and may change runtime behavior


error[E712]: Avoid equality comparisons to `False`; use `not cond:` for false checks
  --> src/mdtest_snippet.py:21:36
   |
21 | var = 1 if cond == True else -1 if cond == False else cond
   |                                    ^^^^^^^^^^^^^
help: Replace with `not cond`
   |
20 | # snapshot: true-false-comparison
   - var = 1 if cond == True else -1 if cond == False else cond
21 + var = 1 if cond == True else -1 if not cond else cond
22 | # snapshot: true-false-comparison
   |
note: This is an unsafe fix and may change runtime behavior
```

A chained equality and inequality comparison uses the general message and offers an identity-based
rewrite for the whole chain.

```py
# snapshot: true-false-comparison
# error: 4 [true-false-comparison] "Avoid equality comparisons to `True` or `False`"
if res == True != False:
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `True` or `False`
  --> src/mdtest_snippet.py:24:4
   |
24 | if res == True != False:
   |    ^^^^^^^^^^^^^^^^^^^^
help: Replace comparison
   |
23 | # error: 4 [true-false-comparison] "Avoid equality comparisons to `True` or `False`"
   - if res == True != False:
24 + if res is True is not False:
25 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Comparing `True` with itself emits only one diagnostic ([#17582](https://github.com/astral-sh/ruff/issues/17582)).

```py
# snapshot: true-false-comparison
if True == True:  # No duplicated diagnostic
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `True`; use `True:` for truth checks
  --> src/mdtest_snippet.py:27:4
   |
27 | if True == True:  # No duplicated diagnostic
   |    ^^^^^^^^^^^^
help: Replace with `True`
   |
26 | # snapshot: true-false-comparison
   - if True == True:  # No duplicated diagnostic
27 + if True:  # No duplicated diagnostic
28 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Parenthesized and compact conditions

The unsafe fix preserves parentheses around the replacement and existing spacing after `if`. A parenthesized `yield` expression also retains the parentheses required in a condition.

```py
# snapshot: true-false-comparison
if (True) == TrueElement or x == TrueElement:
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `True`; use `TrueElement:` for truth checks
 --> src/mdtest_snippet.py:2:4
  |
2 | if (True) == TrueElement or x == TrueElement:
  |    ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `TrueElement`
  |
1 | # snapshot: true-false-comparison
  - if (True) == TrueElement or x == TrueElement:
2 + if (TrueElement) or x == TrueElement:
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: true-false-comparison
if(True) == TrueElement or x == TrueElement:
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `True`; use `TrueElement:` for truth checks
 --> src/mdtest_snippet.py:5:3
  |
5 | if(True) == TrueElement or x == TrueElement:
  |   ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `TrueElement`
  |
4 | # snapshot: true-false-comparison
  - if(True) == TrueElement or x == TrueElement:
5 + if(TrueElement) or x == TrueElement:
6 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: true-false-comparison
if (yield i) == True:
    print("even")
```

```snapshot
error[E712]: Avoid equality comparisons to `True`; use `yield i:` for truth checks
 --> src/mdtest_snippet.py:8:4
  |
8 | if (yield i) == True:
  |    ^^^^^^^^^^^^^^^^^
help: Replace with `yield i`
  |
7 | # snapshot: true-false-comparison
  - if (yield i) == True:
8 + if (yield i):
9 |     print("even")
  |
note: This is an unsafe fix and may change runtime behavior
```
