# Trailing commas (`COM812`, `COM819`)

```toml
target-version = "py315"
lint.select = ["COM812", "COM818", "COM819"]
```

<!-- fmt:off -->

## Single indices and slices

A trailing comma turns a single index or slice into a one-element tuple. With postponed
annotations, Python stores `1234[key]` and `1234[key,]` as different strings in
`__annotations__` without evaluating either subscript.

```py
from __future__ import annotations

index: 1234[
    key
]
tuple_index: 1234[key,]
slice_index: 1234[
    start:stop
]
```

Each of these subscripts uses `(key,)` as its index.

```py
1.5[key,]
2j[key,]
True[key,]
False[key,]
None[key,]
...[key,]

"abc"[key,]
f"{value}"[key,]
t"{value}"[key,]

obj[key,]
(1234)[key,]
```

## Multiple indices

Both `1234[x, y]` and `1234[x, y,]` use the tuple `(x, y)` as the key.

```py
1234[
    x,
    y  # snapshot: missing-trailing-comma
]
1234[x, y,]  # snapshot: unnecessary-trailing-comma
```

```snapshot
error[COM812]: Trailing comma missing
 --> src/mdtest_snippet.py:3:6
  |
3 |     y  # snapshot: missing-trailing-comma
  |      ^
help: Add trailing comma
  |
2 |     x,
  -     y  # snapshot: missing-trailing-comma
3 +     y,  # snapshot: missing-trailing-comma
4 | ]
  |

error[COM819]: Trailing comma prohibited
 --> src/mdtest_snippet.py:5:10
  |
5 | 1234[x, y,]  # snapshot: unnecessary-trailing-comma
  |          ^
help: Remove trailing comma
  |
4 | ]
  - 1234[x, y,]  # snapshot: unnecessary-trailing-comma
5 + 1234[x, y]  # snapshot: unnecessary-trailing-comma
  |
```

## Lists after a literal

After a logical newline, `[` starts a list.

```py
value = 1234
[
    key  # error: [missing-trailing-comma]
]

value = 1234
[key,]  # error: [unnecessary-trailing-comma]
```

## Subscripts across line breaks

Ruff preserves both keys in `rows[0][column,]` when each subscript starts on a new line.

```py
cell = (
    rows
    [
        0
    ]

    # Columns use tuple keys.
    [column,]
)

first = (
    "abc"
    [
        0
    ]
)

prefix = (
    f"{value}"
    [
        :3
    ]
)
```

## Nested lists

After `[` or `,`, the next `[` starts a nested list even on a new line.

```py
rows = [
    [key,],  # error: [unnecessary-trailing-comma]
    [
        key  # error: [missing-trailing-comma]
    ],
]
```

## Invalid syntax

Ruff reports a prohibited trailing comma even when the file also contains syntax errors. It does
not offer a fix for the malformed type-parameter list.

```py
# Check for `flake8-commas` violation for a file containing syntax errors.
(
    # snapshot: invalid-syntax
    *args
)

# snapshot: invalid-syntax
# snapshot: unnecessary-trailing-comma
def foo[(param1='test', param2='test',):
    pass


```

```snapshot
error[invalid-syntax]: Starred expression cannot be used here
 --> src/mdtest_snippet.py:4:5
  |
4 |     *args
  |     ^^^^^

error[invalid-syntax]: Type parameter list cannot be empty
 --> src/mdtest_snippet.py:9:9
  |
9 | def foo[(param1='test', param2='test',):
  |         ^

error[COM819]: Trailing comma prohibited
 --> src/mdtest_snippet.py:9:38
  |
9 | def foo[(param1='test', param2='test',):
  |                                      ^
help: Remove trailing comma
```

<!-- fmt:on -->
