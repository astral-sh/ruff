# `negate-not-equal-op` (`SIM202`)

```toml
target-version = "py315"
lint.select = ["SIM202"]
```

## Negated comparisons

Negating a comparison with `!=` can be replaced with `==`. The fix is unsafe because custom comparison
methods can return values other than booleans.

```py
# snapshot: negate-not-equal-op
if not a != b:
    pass

# snapshot: negate-not-equal-op
if not a != (b + c):
    pass

# snapshot: negate-not-equal-op
if not (a + b) != c:
    pass
```

```snapshot
error[SIM202]: Use `a == b` instead of `not a != b`
 --> src/mdtest_snippet.py:2:4
  |
2 | if not a != b:
  |    ^^^^^^^^^^
help: Replace with `==` operator
  |
1 | # snapshot: negate-not-equal-op
  - if not a != b:
2 + if a == b:
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM202]: Use `a == b + c` instead of `not a != b + c`
 --> src/mdtest_snippet.py:6:4
  |
6 | if not a != (b + c):
  |    ^^^^^^^^^^^^^^^^
help: Replace with `==` operator
  |
5 | # snapshot: negate-not-equal-op
  - if not a != (b + c):
6 + if a == b + c:
7 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM202]: Use `a + b == c` instead of `not a + b != c`
  --> src/mdtest_snippet.py:10:4
   |
10 | if not (a + b) != c:
   |    ^^^^^^^^^^^^^^^^
help: Replace with `==` operator
   |
9  | # snapshot: negate-not-equal-op
   - if not (a + b) != c:
10 + if a + b == c:
11 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Accepted comparisons and guards

Other operators, unnegated comparisons, exception guards, and comparison-method implementations
are left unchanged.

```py
# OK
if not a == b:
    pass

# OK
if a != b:
    pass

# OK
if not a != b:
    raise ValueError()


# OK
def __eq__(self, other):
    return not self != other
```
