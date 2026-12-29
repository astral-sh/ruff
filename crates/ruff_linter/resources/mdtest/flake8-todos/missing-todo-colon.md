# `missing-todo-colon` (`TD004`)

```toml
target-version = "py315"
lint.select = ["TD004"]
```

## Colon after the tag and author

A colon immediately after the author terminates the TODO tag.

```py
# TODO(evanrittenhouse): this has a colon

```

## Missing or misplaced colon

A missing colon is reported for a plain tag, an author, an alternate tag, or a nested directive.
A colon later in a URL does not terminate the tag.

```py
# snapshot: missing-todo-colon
# TODO this has no colon
```

```snapshot
error[TD004]: Missing colon in TODO
 --> src/mdtest_snippet.py:2:3
  |
2 | # TODO this has no colon
  |   ^^^^
```

```py
# error: 3 [missing-todo-colon] "Missing colon in TODO"
# TODO(evanrittenhouse 😀) this has no colon
```

```py
# snapshot: missing-todo-colon
# FIXME add a colon
```

```snapshot
error[TD004]: Missing colon in TODO
 --> src/mdtest_snippet.py:6:3
  |
6 | # FIXME add a colon
  |   ^^^^^
```

```py
# snapshot: missing-todo-colon
# foo # TODO add a colon
```

```snapshot
error[TD004]: Missing colon in TODO
 --> src/mdtest_snippet.py:8:9
  |
8 | # foo # TODO add a colon
  |         ^^^^
```

```py
# error: 3 [missing-todo-colon] "Missing colon in TODO"
# TODO this has a colon but it doesn't terminate the tag, so this should throw. https://www.google.com

```
