# `not-in-test` (`E713`)

```toml
target-version = "py315"
lint.select = ["E713"]
```

## Negated membership tests

Use `not in` instead of negating an `in` comparison. The safe fix moves the negation into the
comparison operator, including comparisons nested in a larger condition.

```py
# snapshot: not-in-test
if not X in Y:
    pass
```

```snapshot
error[E713]: Test for membership should be `not in`
 --> src/mdtest_snippet.py:2:8
  |
2 | if not X in Y:
  |        ^^^^^^
help: Convert to `not in`
  |
1 | # snapshot: not-in-test
  - if not X in Y:
2 + if X not in Y:
3 |     pass
  |
```

```py
# snapshot: not-in-test
if not X.B in Y:
    pass
```

```snapshot
error[E713]: Test for membership should be `not in`
 --> src/mdtest_snippet.py:5:8
  |
5 | if not X.B in Y:
  |        ^^^^^^^^
help: Convert to `not in`
  |
4 | # snapshot: not-in-test
  - if not X.B in Y:
5 + if X.B not in Y:
6 |     pass
  |
```

```py
# snapshot: not-in-test
if not X in Y and Z == "zero":
    pass
```

```snapshot
error[E713]: Test for membership should be `not in`
 --> src/mdtest_snippet.py:8:8
  |
8 | if not X in Y and Z == "zero":
  |        ^^^^^^
help: Convert to `not in`
  |
7 | # snapshot: not-in-test
  - if not X in Y and Z == "zero":
8 + if X not in Y and Z == "zero":
9 |     pass
  |
```

```py
# snapshot: not-in-test
if X == "zero" or not Y in Z:
    pass
```

```snapshot
error[E713]: Test for membership should be `not in`
  --> src/mdtest_snippet.py:11:23
   |
11 | if X == "zero" or not Y in Z:
   |                       ^^^^^^
help: Convert to `not in`
   |
10 | # snapshot: not-in-test
   - if X == "zero" or not Y in Z:
11 + if X == "zero" or Y not in Z:
12 |     pass
   |
```

When the original condition lacks separating spaces, the fix adds the spacing needed by the
rewritten expression.

<!-- fmt:off -->

```py
# snapshot: not-in-test
assert not('name' in request)or not request['name']

```

```snapshot
error[E713]: Test for membership should be `not in`
  --> src/mdtest_snippet.py:14:12
   |
14 | assert not('name' in request)or not request['name']
   |            ^^^^^^^^^^^^^^^^^
help: Convert to `not in`
   |
13 | # snapshot: not-in-test
   - assert not('name' in request)or not request['name']
14 + assert 'name' not in request or not request['name']
   |
```

<!-- fmt:on -->

## Parenthesized membership

The safe fix removes the grouping parentheses when it rewrites the comparison.

```py
# snapshot: not-in-test
if not (X in Y):
    pass
```

```snapshot
error[E713]: Test for membership should be `not in`
 --> src/mdtest_snippet.py:2:9
  |
2 | if not (X in Y):
  |         ^^^^^^
help: Convert to `not in`
  |
1 | # snapshot: not-in-test
  - if not (X in Y):
2 + if X not in Y:
3 |     pass
  |
```
