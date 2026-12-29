# Trailing commas (`COM812`, `COM819`)

```toml
target-version = "py315"
lint.select = ["COM812", "COM818", "COM819"]
```

<!-- fmt:off -->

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
