# `unnecessary-subscript-reversal` (`C415`)

```toml
target-version = "py315"
lint.select = ["C415"]
```

## Reversed slices

A complete reverse slice is redundant inside `set`, `reversed`, or `sorted`; the check also
recognizes an explicit `reverse` argument.

```py
lst = [2, 1, 3]
# snapshot: unnecessary-subscript-reversal
a = set(lst[::-1])
# snapshot: unnecessary-subscript-reversal
b = reversed(lst[::-1])
# snapshot: unnecessary-subscript-reversal
c = sorted(lst[::-1])
# snapshot: unnecessary-subscript-reversal
d = sorted(lst[::-1], reverse=True)
```

```snapshot
error[C415]: Unnecessary subscript reversal of iterable within `set()`
 --> src/mdtest_snippet.py:3:5
  |
3 | a = set(lst[::-1])
  |     ^^^^^^^^^^^^^^


error[C415]: Unnecessary subscript reversal of iterable within `reversed()`
 --> src/mdtest_snippet.py:5:5
  |
5 | b = reversed(lst[::-1])
  |     ^^^^^^^^^^^^^^^^^^^


error[C415]: Unnecessary subscript reversal of iterable within `sorted()`
 --> src/mdtest_snippet.py:7:5
  |
7 | c = sorted(lst[::-1])
  |     ^^^^^^^^^^^^^^^^^


error[C415]: Unnecessary subscript reversal of iterable within `sorted()`
 --> src/mdtest_snippet.py:9:5
  |
9 | d = sorted(lst[::-1], reverse=True)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Slices with bounds or a different step are accepted.

```py
e = set(lst[2:-1])
f = set(lst[:1:-1])
g = set(lst[::1])
h = set(lst[::-2])
```
