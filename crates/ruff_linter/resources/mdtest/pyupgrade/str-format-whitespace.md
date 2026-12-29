# `str-format` (`UP032`) fix whitespace

```toml
target-version = "py315"
lint.select = ["UP032"]
```

## Formatting adjacent strings

The conversion preserves the comments between adjacent strings and leaves indentation where the continued `.format` call was removed.

<!-- fmt:off -->

```py
(
    # snapshot: str-format
    (
        # comment
        "{a}"
        # comment
        "{b}"
    )
    # comment
    .format(a=1, b=1)
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:3:5
   |
 3 | /     (
 4 | |         # comment
 5 | |         "{a}"
 6 | |         # comment
 7 | |         "{b}"
 8 | |     )
 9 | |     # comment
10 | |     .format(a=1, b=1)
   | |_____________________^
help: Convert to f-string
   |
4  |         # comment
   -         "{a}"
5  +         f"{1}"
6  |         # comment
   -         "{b}"
7  +         f"{1}"
8  |     )
9  |     # comment
   -     .format(a=1, b=1)
10 +     
11 | )
   |
```

<!-- fmt:on -->
