# `not-is-test` (`E714`)

```toml
target-version = "py315"
lint.select = ["E714"]
```

## Negated identity tests

Use `is not` instead of negating an `is` comparison. The safe fix applies to both ordinary names and
attribute expressions.

```py
# snapshot: not-is-test
if not X is Y:
    pass
```

```snapshot
error[E714]: Test for object identity should be `is not`
 --> src/mdtest_snippet.py:2:8
  |
2 | if not X is Y:
  |        ^^^^^^
help: Convert to `is not`
  |
1 | # snapshot: not-is-test
  - if not X is Y:
2 + if X is not Y:
3 |     pass
  |
```

```py
# snapshot: not-is-test
if not X.B is Y:
    pass
```

```snapshot
error[E714]: Test for object identity should be `is not`
 --> src/mdtest_snippet.py:5:8
  |
5 | if not X.B is Y:
  |        ^^^^^^^^
help: Convert to `is not`
  |
4 | # snapshot: not-is-test
  - if not X.B is Y:
5 + if X.B is not Y:
6 |     pass
  |
```

## Other negated identity comparisons

Negating a chained identity comparison or an `is not` comparison is accepted.

```py
if not X is Y is not Z:
    pass

if not X is not Y:
    pass
```

## Other comparisons and membership tests

The comparison rules accept these expressions. A negation inside a container does not negate the
membership test itself.

```toml
target-version = "py315"
lint.select = ["E711", "E712", "E713", "E714"]
```

```py
if x not in y:
    pass

if not (X in Y or X is Z):
    pass

if x is not y:
    pass

if X is not Y is not Z:
    pass

if TrueElement.get_element(True) == TrueElement.get_element(False):
    pass

assert (not foo) in bar
assert {"x": not foo} in bar
assert [42, not foo] in bar
```

## Parenthesized membership without `E713`

Negated membership is accepted by the rules for comparisons to `None` and Boolean literals and by
the negated-identity rule. `E713` is deliberately not selected here.

```toml
target-version = "py315"
lint.select = ["E711", "E712", "E714"]
```

```py
if not (X in Y):
    pass
```

## Boolean comparison without `E712`

A comparison to a Boolean literal is accepted by the selected rules; this section does not select
the rule that diagnoses comparisons to Boolean literals.

```toml
target-version = "py315"
lint.select = ["E711", "E713", "E714"]
```

```py
if (True) == TrueElement or x == TrueElement:
    pass
```

## Escaped argument in a negated identity test

The membership rule accepts a negated identity comparison. The identity fix preserves the
regular-expression argument verbatim.

```toml
target-version = "py315"
lint.select = ["E713", "E714"]
```

```py
# snapshot: not-is-test
assert not (re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is None)
```

```snapshot
error[E714]: Test for object identity should be `is not`
 --> src/mdtest_snippet.py:2:13
  |
2 | assert not (re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is None)
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `is not`
  |
1 | # snapshot: not-is-test
  - assert not (re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is None)
2 + assert re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is not None
  |
```
