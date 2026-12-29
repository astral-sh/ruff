# `missing-blank-lines-before-top-level-definition` (`E302`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["E302"]
```

A top-level function needs two blank lines after the preceding module content, even when that content starts on the first line. The fix inserts the missing line before the definition.

<!-- fmt:off -->

## After a module docstring

```py
"""Test where the error is after the module's docstring."""

def fn():  # snapshot: missing-blank-lines-before-top-level-definition
    pass
```

```snapshot
error[E302]: Expected 2 blank lines, found 1
 --> src/mdtest_snippet.py:3:1
  |
3 | def fn():  # snapshot: missing-blank-lines-before-top-level-definition
  | ^^^
help: Add missing blank line(s)
  |
2 |
3 +
4 | def fn():  # snapshot: missing-blank-lines-before-top-level-definition
  |
```

## After an expression

```py
"Test where the first line is a comment, " + "and the rule violation follows it."

def fn():  # snapshot: missing-blank-lines-before-top-level-definition
    pass
```

```snapshot
error[E302]: Expected 2 blank lines, found 1
 --> src/mdtest_snippet.py:3:1
  |
3 | def fn():  # snapshot: missing-blank-lines-before-top-level-definition
  | ^^^
help: Add missing blank line(s)
  |
2 |
3 +
4 | def fn():  # snapshot: missing-blank-lines-before-top-level-definition
  |
```

## After a function

```py
def fn1():
    pass

def fn2():  # snapshot: missing-blank-lines-before-top-level-definition
    pass
```

```snapshot
error[E302]: Expected 2 blank lines, found 1
 --> src/mdtest_snippet.py:4:1
  |
4 | def fn2():  # snapshot: missing-blank-lines-before-top-level-definition
  | ^^^
help: Add missing blank line(s)
  |
3 |
4 +
5 | def fn2():  # snapshot: missing-blank-lines-before-top-level-definition
  |
```

## After a statement

```py
print("Test where the first line is a statement, and the rule violation follows it.")

def fn():  # snapshot: missing-blank-lines-before-top-level-definition
    pass
```

```snapshot
error[E302]: Expected 2 blank lines, found 1
 --> src/mdtest_snippet.py:3:1
  |
3 | def fn():  # snapshot: missing-blank-lines-before-top-level-definition
  | ^^^
help: Add missing blank line(s)
  |
2 |
3 +
4 | def fn():  # snapshot: missing-blank-lines-before-top-level-definition
  |
```

<!-- fmt:on -->
