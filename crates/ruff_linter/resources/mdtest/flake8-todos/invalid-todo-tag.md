# `invalid-todo-tag` (`TD001`)

```toml
target-version = "py315"
lint.select = ["TD001"]
```

## Recognized TODO tags

`TODO` is accepted. An unrelated tag or ordinary comment is not treated as a TODO directive.

```py
# TODO (evanrittenhouse): this is a valid TODO
# SOME_OTHER_TAG: this is impossible to determine
# this is not a TODO

```

## Alternative tags

`XXX` and `FIXME` are reported, including a directive after another `#` in the same comment.

```py
# snapshot: invalid-todo-tag
# XXX (evanrittenhouse): this is not fine
```

```snapshot
error[TD001]: Invalid TODO tag: `XXX`
 --> src/mdtest_snippet.py:2:3
  |
2 | # XXX (evanrittenhouse): this is not fine
  |   ^^^
```

```py
# snapshot: invalid-todo-tag
# FIXME (evanrittenhouse): this is not fine
```

```snapshot
error[TD001]: Invalid TODO tag: `FIXME`
 --> src/mdtest_snippet.py:4:3
  |
4 | # FIXME (evanrittenhouse): this is not fine
  |   ^^^^^
```

```py
# snapshot: invalid-todo-tag
# foo # XXX: this isn't fine either

```

```snapshot
error[TD001]: Invalid TODO tag: `XXX`
 --> src/mdtest_snippet.py:6:9
  |
6 | # foo # XXX: this isn't fine either
  |         ^^^
```
