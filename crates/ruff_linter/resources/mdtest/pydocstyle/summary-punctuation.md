# Punctuation at the end of a docstring summary (`D400`, `D415`)

```toml
target-version = "py315"
lint.select = ["D400", "D415"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Questions and exclamations

`D400` requires a period. `D415` also accepts a question mark or an exclamation point. We report
the missing period, but we don't offer a fix that would append one to the existing punctuation.

```py
def f():
    # snapshot: docstring-summary-without-period
    "Here's a line ending in a question mark?"
    ...


def f():
    # snapshot: docstring-summary-without-period
    """Here's a line ending in an exclamation mark!"""
    ...
```

```snapshot
error[D400]: First line should end with a period
 --> src/mdtest_snippet.py:3:5
  |
3 |     "Here's a line ending in a question mark?"
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period

error[D400]: First line should end with a period
 --> src/mdtest_snippet.py:9:5
  |
9 |     """Here's a line ending in an exclamation mark!"""
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period
```

## Colons and semicolons

Neither rule accepts a colon or semicolon. Both diagnostics include help, but we leave it to
the author to choose how to end the sentence.

```py
def f():
    # snapshot: docstring-summary-without-period
    # snapshot: docstring-summary-without-terminal-punctuation
    """Here's a line ending in a colon:"""
    ...


def f():
    # snapshot: docstring-summary-without-period
    # snapshot: docstring-summary-without-terminal-punctuation
    """Here's a line ending in a semi colon;"""
    ...
```

```snapshot
error[D400]: First line should end with a period
 --> src/mdtest_snippet.py:4:5
  |
4 |     """Here's a line ending in a colon:"""
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period

error[D415]: First line should end with a period, question mark, or exclamation point
 --> src/mdtest_snippet.py:4:5
  |
4 |     """Here's a line ending in a colon:"""
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add closing punctuation

error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:11:5
   |
11 |     """Here's a line ending in a semi colon;"""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period

error[D415]: First line should end with a period, question mark, or exclamation point
  --> src/mdtest_snippet.py:11:5
   |
11 |     """Here's a line ending in a semi colon;"""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add closing punctuation
```

## Trailing spaces

Both fixes insert the period immediately after the last word. The two spaces before the
closing quotes stay in place.

<!-- fmt:off -->

```py {data-mdtest-trailing-newline="false"}
def f():
    # snapshot: docstring-summary-without-period
    # snapshot: docstring-summary-without-terminal-punctuation
    """Here's a line ending with a whitespace  """
    ...
```

<!-- fmt:on -->

```snapshot
error[D400]: First line should end with a period
 --> src/mdtest_snippet.py:4:5
  |
4 |     """Here's a line ending with a whitespace  """
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period
  |
3 |     # snapshot: docstring-summary-without-terminal-punctuation
  -     """Here's a line ending with a whitespace  """
4 +     """Here's a line ending with a whitespace.  """
5 |     ...
  |
note: This is an unsafe fix and may change runtime behavior

error[D415]: First line should end with a period, question mark, or exclamation point
 --> src/mdtest_snippet.py:4:5
  |
4 |     """Here's a line ending with a whitespace  """
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add closing punctuation
  |
3 |     # snapshot: docstring-summary-without-terminal-punctuation
  -     """Here's a line ending with a whitespace  """
4 +     """Here's a line ending with a whitespace.  """
5 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```
