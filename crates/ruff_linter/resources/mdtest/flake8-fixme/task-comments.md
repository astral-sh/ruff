# Task comments (`FIX001`–`FIX004`)

We recognize the marker at the start of a comment regardless of case. Each marker has its own
rule, so a project can allow some kinds of reminders while flagging others.

## To-do items

```toml
target-version = "py315"
lint.select = ["FIX002"]
```

```py
# snapshot: line-contains-todo
# TODO: todo
# snapshot: line-contains-todo
# todo: todo
```

```snapshot
error[FIX002]: Line contains TODO, consider resolving the issue
 --> src/mdtest_snippet.py:2:3
  |
2 | # TODO: todo
  |   ^^^^

error[FIX002]: Line contains TODO, consider resolving the issue
 --> src/mdtest_snippet.py:4:3
  |
4 | # todo: todo
  |   ^^^^
```

A second `#` can introduce a marker inside a longer comment. Looking for a marker after the
final `#` in `# #d#` used to [cause a panic](https://github.com/astral-sh/ruff/pull/13756).

```py
# snapshot: line-contains-todo
# test # TODO: todo


# #d#
```

```snapshot
error[FIX002]: Line contains TODO, consider resolving the issue
 --> src/mdtest_snippet.py:6:10
  |
6 | # test # TODO: todo
  |          ^^^^
```

## Issues marked with `XXX`

```toml
target-version = "py315"
lint.select = ["FIX003"]
```

```py
# snapshot: line-contains-xxx
# XXX: xxx
# snapshot: line-contains-xxx
# xxx: xxx
```

```snapshot
error[FIX003]: Line contains XXX, consider resolving the issue
 --> src/mdtest_snippet.py:2:3
  |
2 | # XXX: xxx
  |   ^^^

error[FIX003]: Line contains XXX, consider resolving the issue
 --> src/mdtest_snippet.py:4:3
  |
4 | # xxx: xxx
  |   ^^^
```

## Hacks

```toml
target-version = "py315"
lint.select = ["FIX004"]
```

```py
# snapshot: line-contains-hack
# HACK: hack
# snapshot: line-contains-hack
# hack: hack
```

```snapshot
error[FIX004]: Line contains HACK, consider resolving the issue
 --> src/mdtest_snippet.py:2:3
  |
2 | # HACK: hack
  |   ^^^^

error[FIX004]: Line contains HACK, consider resolving the issue
 --> src/mdtest_snippet.py:4:3
  |
4 | # hack: hack
  |   ^^^^
```

## Issues marked with `FIXME`

```toml
target-version = "py315"
lint.select = ["FIX001"]
```

```py
# snapshot: line-contains-fixme
# FIXME: fixme
# snapshot: line-contains-fixme
# fixme: fixme
```

```snapshot
error[FIX001]: Line contains FIXME, consider resolving the issue
 --> src/mdtest_snippet.py:2:3
  |
2 | # FIXME: fixme
  |   ^^^^^

error[FIX001]: Line contains FIXME, consider resolving the issue
 --> src/mdtest_snippet.py:4:3
  |
4 | # fixme: fixme
  |   ^^^^^
```
