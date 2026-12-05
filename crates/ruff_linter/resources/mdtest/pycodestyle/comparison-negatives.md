# Accepted comparison expressions

## Other comparisons and membership tests

These comparisons and membership tests do not trigger the selected comparison rules. A negation
inside a container also does not negate the membership test itself.

```toml
target-version = "py315"
lint.select = ["E711", "E712"]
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

## Parenthesized membership

A parenthesized membership test is accepted.

```toml
target-version = "py315"
lint.select = ["E711", "E712"]
```

```py
if not (X in Y):
    pass
```

## Boolean comparisons with other expressions

Comparing a parenthesized Boolean literal with another expression is accepted by the selected
rules.

```toml
target-version = "py315"
lint.select = ["E711"]
```

```py
if (True) == TrueElement or x == TrueElement:
    pass
```
