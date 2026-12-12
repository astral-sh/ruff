# `missing-todo-link` (`TD003`)

```toml
target-version = "py315"
lint.select = ["TD003"]
```

## Links in the following comments

An issue URL or issue identifier in the following comments supplies the link.

```py
# TODO: this comment has a link
# https://github.com/astral-sh/ruff/issues/3870

# TODO: this comment has an issue
# TDO-3870

# TODO: the link has an issue code of the minimum length
# T-001

# TODO: the issue code can be arbitrarily long
# ABCDEFGHIJKLMNOPQRSTUVWXYZ-001
```

## Missing links

A TODO without an issue reference is reported, including when the following comment is ordinary text or the next line contains Python code.

```py
# snapshot: missing-todo-link
# TODO: this comment has no
# link after it
```

```snapshot
error[TD003]: Missing issue link for this TODO
 --> src/mdtest_snippet.py:2:3
  |
2 | # TODO: this comment has no
  |   ^^^^
```

```py
# snapshot: missing-todo-link
# TODO: here's a TODO with no link after it
def foo(x):
    return x
```

```snapshot
error[TD003]: Missing issue link for this TODO
 --> src/mdtest_snippet.py:5:3
  |
5 | # TODO: here's a TODO with no link after it
  |   ^^^^
```

A later reference still applies after intervening comment text, even when a blank line separates the reference from the TODO.

```py
# TODO: here's a TODO on the last line with no link
# Here's more content.
# TDO-3870

# TODO: here's a TODO on the last line with no link
# Here's more content, with a space.

# TDO-3870
```

A new TODO begins a separate directive, so its issue reference does not satisfy the preceding TODO.

```py
# snapshot: missing-todo-link
# TODO: here's a TODO without an issue link
# TODO: followed by a new TODO with an issue link
# TDO-3870
```

```snapshot
error[TD003]: Missing issue link for this TODO
  --> src/mdtest_snippet.py:17:3
   |
17 | # TODO: here's a TODO without an issue link
   |   ^^^^
```

## Nested comments

A TODO after another comment marker is still checked.

```py
# snapshot: missing-todo-link
# foo # TODO: no link!
```

```snapshot
error[TD003]: Missing issue link for this TODO
 --> src/mdtest_snippet.py:2:9
  |
2 | # foo # TODO: no link!
  |         ^^^^
```

## Inline references

An issue URL or number can appear on the TODO line itself. An unrelated number is not an issue reference.

```py
# TODO: https://github.com/astral-sh/ruff/pull/9627 A todo with a link on the same line

# TODO: #9627 A todo with a number on the same line
```

```py
# snapshot: missing-todo-link
# TODO: A todo with a random number, 5431

# TODO: #1234 A separately linked TODO
```

```snapshot
error[TD003]: Missing issue link for this TODO
 --> src/mdtest_snippet.py:5:3
  |
5 | # TODO: A todo with a random number, 5431
  |   ^^^^
```

## TODO on the final line

A TODO on the final line is reported when no issue reference follows it.

```py
# snapshot: missing-todo-link
# TODO: here's a TODO on the last line with no link

```

```snapshot
error[TD003]: Missing issue link for this TODO
 --> src/mdtest_snippet.py:2:3
  |
2 | # TODO: here's a TODO on the last line with no link
  |   ^^^^
```
