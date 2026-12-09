# `invalid-todo-capitalization` (`TD006`)

```toml
target-version = "py315"
lint.select = ["TD006"]
```

## Uppercase tags and ordinary words

The uppercase `TODO` tag is accepted. A word that merely starts with those letters is not a tag.

```py
# TODO (evanrittenhouse): this is a valid TODO
# Todoism is a word which starts with todo, but is not a todo

```

## Capitalization fixes

Mixed-case and lowercase tags are replaced with uppercase `TODO`. The safe edit changes only the
directive, even when it follows another `#` inside the comment.

```py
# snapshot: invalid-todo-capitalization
# ToDo (evanrittenhouse): invalid capitalization
```

```snapshot
error[TD006]: Invalid TODO capitalization: `ToDo` should be `TODO`
 --> src/mdtest_snippet.py:2:3
  |
2 | # ToDo (evanrittenhouse): invalid capitalization
  |   ^^^^
help: Replace `ToDo` with `TODO`
  |
1 | # snapshot: invalid-todo-capitalization
  - # ToDo (evanrittenhouse): invalid capitalization
2 + # TODO (evanrittenhouse): invalid capitalization
3 | # snapshot: invalid-todo-capitalization
  |
```

```py
# snapshot: invalid-todo-capitalization
# todo (evanrittenhouse): another invalid capitalization
```

```snapshot
error[TD006]: Invalid TODO capitalization: `todo` should be `TODO`
 --> src/mdtest_snippet.py:4:3
  |
4 | # todo (evanrittenhouse): another invalid capitalization
  |   ^^^^
help: Replace `todo` with `TODO`
  |
3 | # snapshot: invalid-todo-capitalization
  - # todo (evanrittenhouse): another invalid capitalization
4 + # TODO (evanrittenhouse): another invalid capitalization
5 | # snapshot: invalid-todo-capitalization
  |
```

```py
# snapshot: invalid-todo-capitalization
# foo # todo: invalid capitalization

```

```snapshot
error[TD006]: Invalid TODO capitalization: `todo` should be `TODO`
 --> src/mdtest_snippet.py:6:9
  |
6 | # foo # todo: invalid capitalization
  |         ^^^^
help: Replace `todo` with `TODO`
  |
5 | # snapshot: invalid-todo-capitalization
  - # foo # todo: invalid capitalization
6 + # foo # TODO: invalid capitalization
  |
```
