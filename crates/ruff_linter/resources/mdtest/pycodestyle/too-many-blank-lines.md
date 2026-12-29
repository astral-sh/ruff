# `too-many-blank-lines` (`E303`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["E303"]
```

Three blank lines before a top-level function are excessive, including when the preceding content starts on the first line. The fix removes one blank line.

<!-- fmt:off -->

## After a comment

```py
# Test where the first line is a comment, and the rule violation follows it.



def fn():  # snapshot: too-many-blank-lines
    pass
```

```snapshot
error[E303]: Too many blank lines (3)
 --> src/mdtest_snippet.py:5:1
  |
5 | def fn():  # snapshot: too-many-blank-lines
  | ^^^
help: Remove extraneous blank line(s)
  |
3 |
  -
4 | def fn():  # snapshot: too-many-blank-lines
  |
```

## After a module docstring

```py
"""Test where the error is after the module's docstring."""



def fn():  # snapshot: too-many-blank-lines
    pass
```

```snapshot
error[E303]: Too many blank lines (3)
 --> src/mdtest_snippet.py:5:1
  |
5 | def fn():  # snapshot: too-many-blank-lines
  | ^^^
help: Remove extraneous blank line(s)
  |
3 |
  -
4 | def fn():  # snapshot: too-many-blank-lines
  |
```

## After an expression

```py
"Test where the first line is a comment, " + "and the rule violation follows it."



def fn():  # snapshot: too-many-blank-lines
    pass
```

```snapshot
error[E303]: Too many blank lines (3)
 --> src/mdtest_snippet.py:5:1
  |
5 | def fn():  # snapshot: too-many-blank-lines
  | ^^^
help: Remove extraneous blank line(s)
  |
3 |
  -
4 | def fn():  # snapshot: too-many-blank-lines
  |
```

## After a statement

```py
print("Test where the first line is a statement, and the rule violation follows it.")



def fn():  # snapshot: too-many-blank-lines
    pass
```

```snapshot
error[E303]: Too many blank lines (3)
 --> src/mdtest_snippet.py:5:1
  |
5 | def fn():  # snapshot: too-many-blank-lines
  | ^^^
help: Remove extraneous blank line(s)
  |
3 |
  -
4 | def fn():  # snapshot: too-many-blank-lines
  |
```

<!-- fmt:on -->
