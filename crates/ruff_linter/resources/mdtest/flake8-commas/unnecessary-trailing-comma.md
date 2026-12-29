# `unnecessary-trailing-comma` (`COM819`)

```toml
target-version = "py315"
lint.select = ["COM812", "COM818", "COM819"]
```

## Invalid syntax

Ruff reports a prohibited trailing comma even when the file also contains syntax errors. It does
not offer a fix for the malformed type-parameter list.

<!-- fmt:off -->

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

## Calls across line breaks

Both argument lists start on a new line. Ruff adds a trailing comma when the closing `)` is
on its own line and removes it when `)` is on the same line as the argument.

<!-- fmt:off -->

```py
(
    process
    (
        value  # snapshot: missing-trailing-comma
    )
)
(
    handlers[key]
    (value,)  # snapshot: unnecessary-trailing-comma
)
```

```snapshot
error[COM812]: Trailing comma missing
 --> src/mdtest_snippet.py:4:14
  |
4 |         value  # snapshot: missing-trailing-comma
  |              ^
help: Add trailing comma
  |
3 |     (
  -         value  # snapshot: missing-trailing-comma
4 +         value,  # snapshot: missing-trailing-comma
5 |     )
  |

error[COM819]: Trailing comma prohibited
 --> src/mdtest_snippet.py:9:11
  |
9 |     (value,)  # snapshot: unnecessary-trailing-comma
  |           ^
help: Remove trailing comma
   |
8  |     handlers[key]
   -     (value,)  # snapshot: unnecessary-trailing-comma
9  +     (value)  # snapshot: unnecessary-trailing-comma
10 | )
   |
```

Without the outer parentheses, the newline ends the statement and `(value,)` is a singleton tuple.

```py
process
(value,)
```

Inside a list, the comma after `first` separates the elements. The comma in `(value,)` makes
the second element a tuple.

```py
items = [
    first,
    (value,),  # ok
]
```

A generator expression needs its own parentheses for a trailing comma to be valid.
Ruff recognizes the second call even with a comment between `sum` and `(`.

```py
totals = [
    sum
    (
        x for x in values  # ok
    ),
    sum
    # comment
    (
        (x for x in values)  # error: [missing-trailing-comma]
    ),
]
```

<!-- fmt:on -->
