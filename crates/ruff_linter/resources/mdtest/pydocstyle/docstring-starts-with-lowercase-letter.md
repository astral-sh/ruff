# `docstring-starts-with-lowercase-letter` (`D403`)

```toml
target-version = "py315"
lint.select = ["D403"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Capitalizing the first word

Ruff offers a safe fix to capitalize the first word of a summary.

```py
def bad_function():
    # snapshot: docstring-starts-with-lowercase-letter
    """this docstring is not capitalized"""
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `this` -> `This`
 --> src/mdtest_snippet.py:3:5
  |
3 |     """this docstring is not capitalized"""
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Capitalize `this` to `This`
  |
2 |     # snapshot: docstring-starts-with-lowercase-letter
  -     """this docstring is not capitalized"""
3 +     """This docstring is not capitalized"""
4 | def good_function():
  |
```

Already-capitalized summaries remain accepted, including when they start on the next line or are preceded by a space.

<!-- fmt:off -->

```py
def good_function():
    """This docstring is capitalized."""

def other_function():
    """
    This docstring is capitalized."""

def another_function():
    """ This docstring is capitalized."""

```

<!-- fmt:on -->

These non-ASCII or non-alphabetic first words are not changed.

```py
def utf8_function():
    """éste docstring is capitalized."""


def uppercase_char_not_possible():
    """'args' is not capitalized."""


def non_alphabetic():
    """th!is is not capitalized."""


def non_ascii():
    """th•s is not capitalized."""


def all_caps():
    """th•s is not capitalized."""
```

A single lowercase word can be capitalized with or without terminal punctuation.

```py
def single_word():
    # snapshot: docstring-starts-with-lowercase-letter
    """singleword."""


def single_word_no_dot():
    # snapshot: docstring-starts-with-lowercase-letter
    """singleword"""
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:34:5
   |
34 |     """singleword."""
   |     ^^^^^^^^^^^^^^^^^
help: Capitalize `singleword` to `Singleword`
   |
33 |     # snapshot: docstring-starts-with-lowercase-letter
   -     """singleword."""
34 +     """Singleword."""
35 |
   |


error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:39:5
   |
39 |     """singleword"""
   |     ^^^^^^^^^^^^^^^^
help: Capitalize `singleword` to `Singleword`
   |
38 |     # snapshot: docstring-starts-with-lowercase-letter
   -     """singleword"""
39 +     """Singleword"""
40 | def single_word_newline():
   |
```

The first word can occur on the opening line of a multiline docstring.

<!-- fmt:off -->

```py
def single_word_newline():
    # snapshot: docstring-starts-with-lowercase-letter
    """singleword

    """

```

<!-- fmt:on -->

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:42:5
   |
42 | /     """singleword
43 | |
44 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
41 |     # snapshot: docstring-starts-with-lowercase-letter
   -     """singleword
42 +     """Singleword
43 |
   |
```

Terminal punctuation does not prevent the same capitalization.

<!-- fmt:off -->

```py
def single_word_dot_newline():
    # snapshot: docstring-starts-with-lowercase-letter
    """singleword.

    """

```

<!-- fmt:on -->

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:48:5
   |
48 | /     """singleword.
49 | |
50 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
47 |     # snapshot: docstring-starts-with-lowercase-letter
   -     """singleword.
48 +     """Singleword.
49 |
   |
```

The first word may instead start on the line after the opening quotes.

```py
def single_word_second_line():
    # snapshot: docstring-starts-with-lowercase-letter
    """
    singleword
    """
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:54:5
   |
54 | /     """
55 | |     singleword
56 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
54 |     """
   -     singleword
55 +     Singleword
56 |     """
   |
```

That form can also include a period.

```py
def single_word_dot_second_line():
    # snapshot: docstring-starts-with-lowercase-letter
    """
    singleword.
    """
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:59:5
   |
59 | /     """
60 | |     singleword.
61 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
59 |     """
   -     singleword.
60 +     Singleword.
61 |     """
   |
```

Further paragraphs remain unchanged when the first word is capitalized.

```py
def single_word_then_more_text():
    # snapshot: docstring-starts-with-lowercase-letter
    """singleword

    This is more text.
    """
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:64:5
   |
64 | /     """singleword
65 | |
66 | |     This is more text.
67 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
63 |     # snapshot: docstring-starts-with-lowercase-letter
   -     """singleword
64 +     """Singleword
65 |
   |
```

A period before those paragraphs is preserved.

```py
def single_word_dot_then_more_text():
    # snapshot: docstring-starts-with-lowercase-letter
    """singleword.

    This is more text.
    """
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:70:5
   |
70 | /     """singleword.
71 | |
72 | |     This is more text.
73 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
69 |     # snapshot: docstring-starts-with-lowercase-letter
   -     """singleword.
70 +     """Singleword.
71 |
   |
```

The fix also preserves following paragraphs when the summary starts on the second line.

```py
def single_word_second_line_then_more_text():
    # snapshot: docstring-starts-with-lowercase-letter
    """
    singleword

    This is more text.
    """
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:76:5
   |
76 | /     """
77 | |     singleword
78 | |
79 | |     This is more text.
80 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
76 |     """
   -     singleword
77 +     Singleword
78 |
   |
```

A period and following paragraph are preserved in the same layout, including at the end of the file.

```py
def single_word_dot_second_line_then_more_text():
    # snapshot: docstring-starts-with-lowercase-letter
    """
    singleword.

    This is more text.
    """
```

```snapshot
error[D403]: First word of the docstring should be capitalized: `singleword` -> `Singleword`
  --> src/mdtest_snippet.py:83:5
   |
83 | /     """
84 | |     singleword.
85 | |
86 | |     This is more text.
87 | |     """
   | |_______^
help: Capitalize `singleword` to `Singleword`
   |
83 |     """
   -     singleword.
84 +     Singleword.
85 |
   |
```
