# `extraneous-parentheses` (`UP034`) fix whitespace

```toml
target-version = "py315"
lint.select = ["UP034"]
```

## Removing multiline parentheses

Removing the redundant inner parentheses leaves their indentation on the two resulting blank lines.

<!-- fmt:off -->

```py
# UP034
print(
    # snapshot: extraneous-parentheses
    (
        "foo"
    )
)
```

```snapshot
error[UP034]: Avoid extraneous parentheses
 --> src/mdtest_snippet.py:4:5
  |
4 | /     (
5 | |         "foo"
6 | |     )
  | |_____^
help: Remove extraneous parentheses
  |
3 |     # snapshot: extraneous-parentheses
  -     (
4 +     
5 |         "foo"
  -     )
6 +     
7 | )
  |
```

<!-- fmt:on -->
