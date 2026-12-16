# `unnecessary-literal-dict` (`C406`)

```toml
target-version = "py315"
lint.select = ["C406"]
```

## Dictionary literals

A list or tuple of key-value pairs passed to `dict` can be rewritten as a dictionary literal.

```py
# snapshot: unnecessary-literal-dict
d1 = dict([(1, 2)])
# snapshot: unnecessary-literal-dict
d2 = dict(((1, 2),))
```

```snapshot
error[C406]: Unnecessary list literal (rewrite as a dict literal)
 --> src/mdtest_snippet.py:2:6
  |
2 | d1 = dict([(1, 2)])
  |      ^^^^^^^^^^^^^^
help: Rewrite as a dict literal
  |
1 | # snapshot: unnecessary-literal-dict
  - d1 = dict([(1, 2)])
2 + d1 = {1: 2}
3 | # snapshot: unnecessary-literal-dict
  |
note: This is an unsafe fix and may change runtime behavior


error[C406]: Unnecessary tuple literal (rewrite as a dict literal)
 --> src/mdtest_snippet.py:4:6
  |
4 | d2 = dict(((1, 2),))
  |      ^^^^^^^^^^^^^^^
help: Rewrite as a dict literal
  |
3 | # snapshot: unnecessary-literal-dict
  - d2 = dict(((1, 2),))
4 + d2 = {1: 2,}
5 | # snapshot: unnecessary-literal-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

Empty list and tuple arguments can also be replaced with `{}`. An empty `dict()` call is outside
this check.

```py
# snapshot: unnecessary-literal-dict
d3 = dict([])
# snapshot: unnecessary-literal-dict
d4 = dict(())
d5 = dict()
```

```snapshot
error[C406]: Unnecessary list literal (rewrite as a dict literal)
 --> src/mdtest_snippet.py:6:6
  |
6 | d3 = dict([])
  |      ^^^^^^^^
help: Rewrite as a dict literal
  |
5 | # snapshot: unnecessary-literal-dict
  - d3 = dict([])
6 + d3 = {}
7 | # snapshot: unnecessary-literal-dict
  |
note: This is an unsafe fix and may change runtime behavior


error[C406]: Unnecessary tuple literal (rewrite as a dict literal)
 --> src/mdtest_snippet.py:8:6
  |
8 | d4 = dict(())
  |      ^^^^^^^^
help: Rewrite as a dict literal
  |
7 | # snapshot: unnecessary-literal-dict
  - d4 = dict(())
8 + d4 = {}
9 | d5 = dict()
  |
note: This is an unsafe fix and may change runtime behavior
```
