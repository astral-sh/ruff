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

## Accepted comparisons and escaped expressions

Other negation and membership forms are accepted. Rewriting a negated identity comparison preserves a regular-expression argument verbatim.

```py
if not X is Y is not Z:
    pass

if not X is not Y:
    pass

if x not in y:
    pass

if not (X in Y or X is Z):
    pass

if not (X in Y):
    pass

if x is not y:
    pass

if X is not Y is not Z:
    pass

if TrueElement.get_element(True) == TrueElement.get_element(False):
    pass

if (True) == TrueElement or x == TrueElement:
    pass

assert (not foo) in bar
assert {"x": not foo} in bar
assert [42, not foo] in bar
```

```py
# snapshot: not-is-test
assert not (re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is None)
```

```snapshot
error[E714]: Test for object identity should be `is not`
  --> src/mdtest_snippet.py:32:13
   |
32 | assert not (re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is None)
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `is not`
   |
31 | # snapshot: not-is-test
   - assert not (re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is None)
32 + assert re.search(r"^.:\\Users\\[^\\]*\\Downloads\\.*") is not None
   |
```
