# `compare-with-tuple` (`SIM109`)

```toml
target-version = "py315"
lint.select = ["SIM109"]
```

## Equality comparisons joined by or

Repeated comparisons of the same name can be replaced with a tuple membership test. The unsafe fix
can occur inside a larger boolean expression.

```py
# snapshot: compare-with-tuple
if a == b or a == c:
    d

# snapshot: compare-with-tuple
if (a == b or a == c) and None:
    d

# snapshot: compare-with-tuple
if a == b or a == c or None:
    d
```

```snapshot
error[SIM109]: Use `a in (b, c)` instead of multiple equality comparisons
 --> src/mdtest_snippet.py:2:4
  |
2 | if a == b or a == c:
  |    ^^^^^^^^^^^^^^^^
help: Replace with `a in (b, c)`
  |
1 | # snapshot: compare-with-tuple
  - if a == b or a == c:
2 + if a in (b, c):
3 |     d
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM109]: Use `a in (b, c)` instead of multiple equality comparisons
 --> src/mdtest_snippet.py:6:5
  |
6 | if (a == b or a == c) and None:
  |     ^^^^^^^^^^^^^^^^
help: Replace with `a in (b, c)`
  |
5 | # snapshot: compare-with-tuple
  - if (a == b or a == c) and None:
6 + if (a in (b, c)) and None:
7 |     d
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM109]: Use `a in (b, c)` instead of multiple equality comparisons
  --> src/mdtest_snippet.py:10:4
   |
10 | if a == b or a == c or None:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a in (b, c)`
   |
9  | # snapshot: compare-with-tuple
   - if a == b or a == c or None:
10 + if a in (b, c) or None:
11 |     d
   |
note: This is an unsafe fix and may change runtime behavior
```

When an unmatched operand falls between the comparisons, the current fix moves it after the merged
membership test ([#18945](https://github.com/astral-sh/ruff/issues/18945)).

```py
# snapshot: compare-with-tuple
if a == b or None or a == c:
    d
```

```snapshot
error[SIM109]: Use `a in (b, c)` instead of multiple equality comparisons
  --> src/mdtest_snippet.py:13:4
   |
13 | if a == b or None or a == c:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a in (b, c)`
   |
12 | # snapshot: compare-with-tuple
   - if a == b or None or a == c:
13 + if a in (b, c) or None:
14 |     d
   |
note: This is an unsafe fix and may change runtime behavior
```

An unmatched operand that already precedes both comparisons stays first in the fix.

```py
# snapshot: compare-with-tuple
if None or a == b or a == c:
    d
```

```snapshot
error[SIM109]: Use `a in (b, c)` instead of multiple equality comparisons
  --> src/mdtest_snippet.py:16:4
   |
16 | if None or a == b or a == c:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a in (b, c)`
   |
15 | # snapshot: compare-with-tuple
   - if None or a == b or a == c:
16 + if None or a in (b, c):
17 |     d
   |
note: This is an unsafe fix and may change runtime behavior
```

An existing membership test, a comparator call that may have effects, and comments inside the
compared expression are accepted.

```py
# OK
if a in (b, c):
    d

# OK
if a == b or a == c():
    d

# OK
if (
    a == b
    # This comment prevents us from raising SIM109
    or a == c
):
    d
```
