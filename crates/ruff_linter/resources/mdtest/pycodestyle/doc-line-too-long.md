# `doc-line-too-long` (`W505`)

```toml
target-version = "py315"
lint.select = ["W505"]
lint.pycodestyle.max-doc-length = 50
```

## Standalone strings and comments

The configured limit applies to standalone strings and standalone comments, including module and function docstrings. An inline comment after Python code and a string passed to a function are not doc lines.

```py
#!/usr/bin/env python3
# snapshot: doc-line-too-long
"""Here's a top-level docstring that's over the limit."""
```

```snapshot
error[W505]: Doc line too long (57 > 50)
 --> src/mdtest_snippet.py:3:51
  |
3 | """Here's a top-level docstring that's over the limit."""
  |                                                   ^^^^^^^
```

```py
def f1():
    # snapshot: doc-line-too-long
    """Here's a docstring that's also over the limit."""

    x = 1  # Here's a comment that's over the limit, but it's not standalone.

    # error: 51 "Doc line too long (56 > 50)"
    # Here's a standalone comment that's over the limit.

    x = 2
    # snapshot: doc-line-too-long
    # Another standalone that is preceded by a newline and indent token and is over the limit.

    print("Here's a string that's over the limit, but it's not a docstring.")
```

```snapshot
error[W505]: Doc line too long (56 > 50)
 --> src/mdtest_snippet.py:6:51
  |
6 |     """Here's a docstring that's also over the limit."""
  |                                                   ^^^^^^


error[W505]: Doc line too long (94 > 50)
  --> src/mdtest_snippet.py:15:51
   |
15 |     # Another standalone that is preceded by a newline and indent token and is over the limit.
   |                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: doc-line-too-long
"This is also considered a docstring, and is over the limit."
```

```snapshot
error[W505]: Doc line too long (61 > 50)
  --> src/mdtest_snippet.py:19:51
   |
19 | "This is also considered a docstring, and is over the limit."
   |                                                   ^^^^^^^^^^^
```

## Unicode display width

The same limit counts display columns rather than UTF-8 bytes. Multibyte and wide characters can move the diagnostic’s start column within a standalone string.

```py
#!/usr/bin/env python3
# snapshot: doc-line-too-long
"""Here's a top-level ß9💣2ℝing that's over theß9💣2ℝ."""
```

```snapshot
error[W505]: Doc line too long (57 > 50)
 --> src/mdtest_snippet.py:3:50
  |
3 | """Here's a top-level ß9💣2ℝing that's over theß9💣2ℝ."""
  |                                                    ^^^^^^
```

```py
def f1():
    # snapshot: doc-line-too-long
    """Here's a ß9💣2ℝing that's also over theß9💣2ℝ."""

    x = 1  # Here's a comment that's over theß9💣2ℝ, but it's not standalone.

    # error: 51 "Doc line too long (56 > 50)"
    # Here's a standalone comment that's over theß9💣2ℝ.

    x = 2
    # error: 51 "Doc line too long (94 > 50)"
    # Another standalone that is preceded by a newline and indent token and is over theß9💣2ℝ.

    print("Here's a string that's over theß9💣2ℝ, but it's not a ß9💣2ℝing.")
```

```snapshot
error[W505]: Doc line too long (56 > 50)
 --> src/mdtest_snippet.py:6:49
  |
6 |     """Here's a ß9💣2ℝing that's also over theß9💣2ℝ."""
  |                                                   ^^^^^^
```

```py
# snapshot: doc-line-too-long
"This is also considered a ß9💣2ℝing, and is over theß9💣2ℝ."
```

```snapshot
error[W505]: Doc line too long (61 > 50)
  --> src/mdtest_snippet.py:19:50
   |
19 | "This is also considered a ß9💣2ℝing, and is over theß9💣2ℝ."
   |                                                   ^^^^^^^^^^^
```

## Closing delimiters

The doc-line limit applies to interior lines. A closing delimiter on the same line counts toward
the line length.

```py
def f2():
    # snapshot: doc-line-too-long
    """Here's a multi-line docstring.

    It's over the limit on this line, which isn't the first line in the docstring.
    """


def f3():
    # snapshot: doc-line-too-long
    """Here's a multi-line docstring.

    It's over the limit on this line, which isn't the first line in the docstring."""
```

```snapshot
error[W505]: Doc line too long (82 > 50)
 --> src/mdtest_snippet.py:5:51
  |
5 |     It's over the limit on this line, which isn't the first line in the docstring.
  |                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[W505]: Doc line too long (85 > 50)
  --> src/mdtest_snippet.py:13:51
   |
13 |     It's over the limit on this line, which isn't the first line in the docstring."""
   |                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Non-ASCII display width

The highlighted range starts at the configured display width when a docstring contains multibyte
and wide characters, including when the closing delimiter shares the overlong line.

```py
def f2():
    # snapshot: doc-line-too-long
    """Here's a multi-line ß9💣2ℝing.

    It's over theß9💣2ℝ on this line, which isn't the first line in the ß9💣2ℝing.
    """


def f3():
    # snapshot: doc-line-too-long
    """Here's a multi-line ß9💣2ℝing.

    It's over theß9💣2ℝ on this line, which isn't the first line in the ß9💣2ℝing."""
```

```snapshot
error[W505]: Doc line too long (82 > 50)
 --> src/mdtest_snippet.py:5:50
  |
5 |     It's over theß9💣2ℝ on this line, which isn't the first line in the ß9💣2ℝing.
  |                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[W505]: Doc line too long (85 > 50)
  --> src/mdtest_snippet.py:13:50
   |
13 |     It's over theß9💣2ℝ on this line, which isn't the first line in the ß9💣2ℝing."""
   |                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
