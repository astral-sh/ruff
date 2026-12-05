# `missing-todo-author` (`TD002`)

```toml
target-version = "py315"
lint.select = ["TD002"]
```

## Author forms

An author can be parenthesized or prefixed with `@`, with or without a space after the tag.
Additional text after the author is accepted.

```py
# TODO (evanrittenhouse): this has an author
# TODO(evanrittenhouse): this has an author
# TODO (evanrittenhouse) and more: this has an author
# TODO(evanrittenhouse) and more: this has an author
# TODO@mayrholu: this has an author
# TODO @mayrholu: this has an author
# TODO@mayrholu and more: this has an author
# TODO @mayrholu and more: this has an author

```

## Missing authors

A colon or a space alone does not supply an author. The diagnostic highlights the directive tag,
including alternate tags and directives nested after another `#`.

```py
# snapshot: missing-todo-author
# TODO: this has no author
```

```snapshot
error[TD002]: Missing author in TODO; try: `# TODO(<author_name>): ...` or `# TODO @<author_name>: ...`
 --> src/mdtest_snippet.py:2:3
  |
2 | # TODO: this has no author
  |   ^^^^
```

```py
# snapshot: missing-todo-author
# FIXME: neither does this
```

```snapshot
error[TD002]: Missing author in TODO; try: `# TODO(<author_name>): ...` or `# TODO @<author_name>: ...`
 --> src/mdtest_snippet.py:4:3
  |
4 | # FIXME: neither does this
  |   ^^^^^
```

```py
# error: 3 [missing-todo-author] "Missing author in TODO; try:"
# TODO : and neither does this
```

```py
# snapshot: missing-todo-author
# foo # TODO: this doesn't either

```

```snapshot
error[TD002]: Missing author in TODO; try: `# TODO(<author_name>): ...` or `# TODO @<author_name>: ...`
 --> src/mdtest_snippet.py:8:9
  |
8 | # foo # TODO: this doesn't either
  |         ^^^^
```
