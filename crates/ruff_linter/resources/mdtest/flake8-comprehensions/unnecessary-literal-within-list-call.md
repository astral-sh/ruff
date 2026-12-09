# `unnecessary-literal-within-list-call` (`C410`)

```toml
target-version = "py315"
lint.select = ["C410"]
```

## List literals and tuples

The outer `list` call is redundant for a list literal; a tuple literal can be rewritten as a list
literal.

```py
# snapshot: unnecessary-literal-within-list-call
l1 = list([1, 2])
# snapshot: unnecessary-literal-within-list-call
l2 = list((1, 2))
# snapshot: unnecessary-literal-within-list-call
l3 = list([])
# snapshot: unnecessary-literal-within-list-call
l4 = list(())
```

```snapshot
error[C410]: Unnecessary list literal passed to `list()` (remove the outer call to `list()`)
 --> src/mdtest_snippet.py:2:6
  |
2 | l1 = list([1, 2])
  |      ^^^^^^^^^^^^
help: Remove outer `list()` call
  |
1 | # snapshot: unnecessary-literal-within-list-call
  - l1 = list([1, 2])
2 + l1 = [1, 2]
3 | # snapshot: unnecessary-literal-within-list-call
  |
note: This is an unsafe fix and may change runtime behavior


error[C410]: Unnecessary tuple literal passed to `list()` (rewrite as a single list literal)
 --> src/mdtest_snippet.py:4:6
  |
4 | l2 = list((1, 2))
  |      ^^^^^^^^^^^^
help: Rewrite as a single list literal
  |
3 | # snapshot: unnecessary-literal-within-list-call
  - l2 = list((1, 2))
4 + l2 = [1, 2]
5 | # snapshot: unnecessary-literal-within-list-call
  |
note: This is an unsafe fix and may change runtime behavior


error[C410]: Unnecessary list literal passed to `list()` (remove the outer call to `list()`)
 --> src/mdtest_snippet.py:6:6
  |
6 | l3 = list([])
  |      ^^^^^^^^
help: Remove outer `list()` call
  |
5 | # snapshot: unnecessary-literal-within-list-call
  - l3 = list([])
6 + l3 = []
7 | # snapshot: unnecessary-literal-within-list-call
  |
note: This is an unsafe fix and may change runtime behavior


error[C410]: Unnecessary tuple literal passed to `list()` (rewrite as a single list literal)
 --> src/mdtest_snippet.py:8:6
  |
8 | l4 = list(())
  |      ^^^^^^^^
help: Rewrite as a single list literal
  |
7 | # snapshot: unnecessary-literal-within-list-call
  - l4 = list(())
8 + l4 = []
9 | # snapshot: unnecessary-literal-within-list-call
  |
note: This is an unsafe fix and may change runtime behavior
```

A comment attached to the outer call is removed by the unsafe fix.

```py
# snapshot: unnecessary-literal-within-list-call
list(  # comment
    [1, 2]
)
```

```snapshot
error[C410]: Unnecessary list literal passed to `list()` (remove the outer call to `list()`)
  --> src/mdtest_snippet.py:10:1
   |
10 | / list(  # comment
11 | |     [1, 2]
12 | | )
   | |_^
help: Remove outer `list()` call
   |
9  | # snapshot: unnecessary-literal-within-list-call
   - list(  # comment
   -     [1, 2]
   - )
10 + [1, 2]
11 | # snapshot: unnecessary-literal-within-list-call
   |
note: This is an unsafe fix and may change runtime behavior
```

A comment inside the list literal is preserved.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-list-call
list([  # comment
    1, 2
])
```

<!-- fmt:on -->

```snapshot
error[C410]: Unnecessary list literal passed to `list()` (remove the outer call to `list()`)
  --> src/mdtest_snippet.py:14:1
   |
14 | / list([  # comment
15 | |     1, 2
16 | | ])
   | |__^
help: Remove outer `list()` call
   |
13 | # snapshot: unnecessary-literal-within-list-call
   - list([  # comment
14 + [  # comment
15 |     1, 2
   - ])
16 + ]
17 | # Skip when too many positional arguments
   |
note: This is an unsafe fix and may change runtime behavior
```

Calls with multiple positional arguments are not rewritten.

```py
# Skip when too many positional arguments
# See https://github.com/astral-sh/ruff/issues/15810
list([1], [2])
```
