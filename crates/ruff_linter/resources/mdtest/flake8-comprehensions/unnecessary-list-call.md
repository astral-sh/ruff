# `unnecessary-list-call` (`C411`)

```toml
target-version = "py315"
lint.select = ["C411"]
```

## List comprehensions

Calling `list` on a list comprehension is redundant; the unsafe fix removes the outer call.

```py
x = [1, 2, 3]
# snapshot: unnecessary-list-call
list([i for i in x])
```

```snapshot
error[C411]: Unnecessary `list()` call (remove the outer call to `list()`)
 --> src/mdtest_snippet.py:3:1
  |
3 | list([i for i in x])
  | ^^^^^^^^^^^^^^^^^^^^
help: Remove outer `list()` call
  |
2 | # snapshot: unnecessary-list-call
  - list([i for i in x])
3 + [i for i in x]
4 | # Skip when too many positional arguments
  |
note: This is an unsafe fix and may change runtime behavior
```

Calls with extra positional or keyword arguments are accepted.

```py
# Skip when too many positional arguments
# or keyword argument present.
# See https://github.com/astral-sh/ruff/issues/15810
list([x for x in "XYZ"], [])
list([x for x in "XYZ"], foo=[])
```

## Unpacking comprehensions

Python 3.15 unpacking comprehensions are recognized too.

```py
xs = [[1], [2]]

# snapshot: unnecessary-list-call
list([*x for x in xs])
```

```snapshot
error[C411]: Unnecessary `list()` call (remove the outer call to `list()`)
 --> src/mdtest_snippet.py:4:1
  |
4 | list([*x for x in xs])
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove outer `list()` call
  |
3 | # snapshot: unnecessary-list-call
  - list([*x for x in xs])
4 + [*x for x in xs]
  |
note: This is an unsafe fix and may change runtime behavior
```
