# `empty-comment` (`PLR2044`)

```toml
target-version = "py315"
lint.select = ["PLR2044"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Trailing empty comments

Ruff can safely remove an empty trailing comment while keeping the preceding statement and any
non-empty comment on a neighboring line.

```py
def foo():  # this comment is OK, the one below is not
    # snapshot: empty-comment
    pass  #
```

```snapshot
error[PLR2044]: Line with empty comment
 --> src/mdtest_snippet.py:3:11
  |
3 |     pass  #
  |           ^
help: Delete the empty comment
  |
2 |     # snapshot: empty-comment
  -     pass  #
3 +     pass
4 | α = 1
  |
```

The same edit works when the statement before `#` contains a non-ASCII identifier and no intervening
space.

<!-- fmt:off -->

```py
α = 1
# snapshot: empty-comment
α#

```

```snapshot
error[PLR2044]: Line with empty comment
 --> src/mdtest_snippet.py:6:2
  |
6 | α#
  |  ^
help: Delete the empty comment
  |
5 | # snapshot: empty-comment
  - α#
6 + α
  |
```

<!-- fmt:on -->
