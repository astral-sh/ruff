# `missing-todo-description` (`TD005`)

```toml
target-version = "py315"
lint.select = ["TD005"]
```

## Description after the tag

A TODO with text after the colon has a description.

```py
# TODO(evanrittenhouse): this has text, while the errors do not

```

## Empty descriptions

A tag without describing text is reported whether or not it has an author or colon. Alternate and
nested tags are checked as well.

```py
# snapshot: missing-todo-description
# TODO(evanrittenhouse):
```

```snapshot
error[TD005]: Missing issue description after `TODO`
 --> src/mdtest_snippet.py:2:3
  |
2 | # TODO(evanrittenhouse):
  |   ^^^^
```

```py
# error: 3 [missing-todo-description] "Missing issue description after `TODO`"
# TODO(evanrittenhouse)
```

```py
# snapshot: missing-todo-description
# FIXME
```

```snapshot
error[TD005]: Missing issue description after `TODO`
 --> src/mdtest_snippet.py:6:3
  |
6 | # FIXME
  |   ^^^^^
```

```py
# snapshot: missing-todo-description
# foo # TODO

```

```snapshot
error[TD005]: Missing issue description after `TODO`
 --> src/mdtest_snippet.py:8:9
  |
8 | # foo # TODO
  |         ^^^^
```
