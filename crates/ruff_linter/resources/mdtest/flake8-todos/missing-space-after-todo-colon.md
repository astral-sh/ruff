# `missing-space-after-todo-colon` (`TD007`)

```toml
target-version = "py315"
lint.select = ["TD007"]
```

## Space after the colon

A space after the tag or author colon is accepted.

```py
# TODO(evanrittenhouse): this has a space after a colon
# TODO: so does this

```

## Missing space

The diagnostic highlights the TODO directive when its colon is followed immediately by text. The
check also applies to alternate and nested tags.

```py
# snapshot: missing-space-after-todo-colon
# TODO(evanrittenhouse):this has no space after a colon
```

```snapshot
error[TD007]: Missing space after colon in TODO
 --> src/mdtest_snippet.py:2:3
  |
2 | # TODO(evanrittenhouse):this has no space after a colon
  |   ^^^^
```

```py
# error: 3 [missing-space-after-todo-colon] "Missing space after colon in TODO"
# TODO (evanrittenhouse):this doesn't either
```

```py
# error: 3 [missing-space-after-todo-colon] "Missing space after colon in TODO"
# TODO:neither does this
```

```py
# snapshot: missing-space-after-todo-colon
# FIXME:and lastly neither does this
```

```snapshot
error[TD007]: Missing space after colon in TODO
 --> src/mdtest_snippet.py:8:3
  |
8 | # FIXME:and lastly neither does this
  |   ^^^^^
```

```py
# snapshot: missing-space-after-todo-colon
# foo # TODO:this is really the last one

```

```snapshot
error[TD007]: Missing space after colon in TODO
  --> src/mdtest_snippet.py:10:9
   |
10 | # foo # TODO:this is really the last one
   |         ^^^^
```

## Colon outside the tag

A colon later in the description is not the tag terminator, so this rule does not check its spacing.

```py
# TODO this colon doesn't terminate the tag, so don't check it. https://www.google.com

```
