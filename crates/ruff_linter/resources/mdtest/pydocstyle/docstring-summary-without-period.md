# `docstring-summary-without-period` (`D400`)

```toml
target-version = "py315"
lint.select = ["D400"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Summary punctuation

Ruff offers an unsafe fix to add a period to a one-line string summary.

```py
def f():
    # snapshot: docstring-summary-without-period
    "Here's a line without a period"
    ...
```

```snapshot
error[D400]: First line should end with a period
 --> src/mdtest_snippet.py:3:5
  |
3 |     "Here's a line without a period"
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period
  |
2 |     # snapshot: docstring-summary-without-period
  -     "Here's a line without a period"
3 +     "Here's a line without a period."
4 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```

The same rule checks triple-quoted summaries.

```py
def f():
    # snapshot: docstring-summary-without-period
    """Here's a line without a period"""
    ...
```

```snapshot
error[D400]: First line should end with a period
 --> src/mdtest_snippet.py:7:5
  |
7 |     """Here's a line without a period"""
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period
  |
6 |     # snapshot: docstring-summary-without-period
  -     """Here's a line without a period"""
7 +     """Here's a line without a period."""
8 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```

For a summary that spans multiple lines, the period is added at the end of the logical summary.

```py
def f():
    # snapshot: docstring-summary-without-period
    """
    Here's a line without a period,
    but here's the next line
    """
    ...
```

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:11:5
   |
11 | /     """
12 | |     Here's a line without a period,
13 | |     but here's the next line
14 | |     """
   | |_______^
help: Add period
   |
12 |     Here's a line without a period,
   -     but here's the next line
13 +     but here's the next line.
14 |     """
   |
note: This is an unsafe fix and may change runtime behavior
```

The closing quotes can follow the summary text.

```py
def f():
    # snapshot: docstring-summary-without-period
    """
    Here's a line without a period,
    but here's the next line"""
    ...
```

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:18:5
   |
18 | /     """
19 | |     Here's a line without a period,
20 | |     but here's the next line"""
   | |_______________________________^
help: Add period
   |
19 |     Here's a line without a period,
   -     but here's the next line"""
20 +     but here's the next line."""
21 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Whitespace before the closing quotes is preserved.

<!-- fmt:off -->

```py
def f():
    # snapshot: docstring-summary-without-period
    """
    Here's a line without a period,
    but here's the next line with trailing space """
    ...


```

<!-- fmt:on -->

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:24:5
   |
24 | /     """
25 | |     Here's a line without a period,
26 | |     but here's the next line with trailing space """
   | |____________________________________________________^
help: Add period
   |
25 |     Here's a line without a period,
   -     but here's the next line with trailing space """
26 +     but here's the next line with trailing space. """
27 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Raw one-line strings use the same punctuation fix.

```py
def f():
    # snapshot: docstring-summary-without-period
    r"Here's a line without a period"
    ...
```

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:32:5
   |
32 |     r"Here's a line without a period"
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period
   |
31 |     # snapshot: docstring-summary-without-period
   -     r"Here's a line without a period"
32 +     r"Here's a line without a period."
33 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Raw triple-quoted strings are checked too.

```py
def f():
    # snapshot: docstring-summary-without-period
    r"""Here's a line without a period"""
    ...
```

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:36:5
   |
36 |     r"""Here's a line without a period"""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add period
   |
35 |     # snapshot: docstring-summary-without-period
   -     r"""Here's a line without a period"""
36 +     r"""Here's a line without a period."""
37 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

A raw summary can span lines.

```py
def f():
    # snapshot: docstring-summary-without-period
    r"""
    Here's a line without a period,
    but here's the next line
    """
    ...
```

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:40:5
   |
40 | /     r"""
41 | |     Here's a line without a period,
42 | |     but here's the next line
43 | |     """
   | |_______^
help: Add period
   |
41 |     Here's a line without a period,
   -     but here's the next line
42 +     but here's the next line.
43 |     """
   |
note: This is an unsafe fix and may change runtime behavior
```

A raw docstring may close on the summary line.

```py
def f():
    # snapshot: docstring-summary-without-period
    r"""
    Here's a line without a period,
    but here's the next line"""
    ...
```

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:47:5
   |
47 | /     r"""
48 | |     Here's a line without a period,
49 | |     but here's the next line"""
   | |_______________________________^
help: Add period
   |
48 |     Here's a line without a period,
   -     but here's the next line"""
49 +     but here's the next line."""
50 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Its trailing space remains after the inserted period.

<!-- fmt:off -->

```py
def f():
    # snapshot: docstring-summary-without-period
    r"""
    Here's a line without a period,
    but here's the next line with trailing space """
    ...


```

<!-- fmt:on -->

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:53:5
   |
53 | /     r"""
54 | |     Here's a line without a period,
55 | |     but here's the next line with trailing space """
   | |____________________________________________________^
help: Add period
   |
54 |     Here's a line without a period,
   -     but here's the next line with trailing space """
55 +     but here's the next line with trailing space. """
56 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Sphinx and Google parameter sections without a summary are accepted.

```py
def f(rounds: list[int], number: int) -> bool:
    """
    :param rounds: list - rounds played.
    :param number: int - round number.
    :return:  bool - was the round played?
    """
    return number in rounds


def f(rounds: list[int], number: int) -> bool:
    """
    Args:
        rounds (list): rounds played.
        number (int): round number.

    Returns:
        bool: was the round played?
    """
    return number in rounds
```

An unrecognized underlined heading such as `My example` is treated as the summary.

```py
def f():
    # snapshot: docstring-summary-without-period
    """
    My example
    ==========

    My example explanation
    """
```

```snapshot
error[D400]: First line should end with a period
  --> src/mdtest_snippet.py:80:5
   |
80 | /     """
81 | |     My example
82 | |     ==========
83 | |
84 | |     My example explanation
85 | |     """
   | |_______^
help: Add period
   |
80 |     """
   -     My example
81 +     My example.
82 |     ==========
   |
note: This is an unsafe fix and may change runtime behavior
```

## A summary with closing quotes on the final line

Both rules report the same multiline docstring and offer their respective fixes.

```toml
target-version = "py315"
lint.select = ["D209", "D400"]
```

```py
def lorem():
    # snapshot: docstring-summary-without-period
    # snapshot: missing-newline-after-last-docstring-paragraph
    """lorem ipsum dolor sit amet consectetur adipiscing elit
    sed do eiusmod tempor incididunt ut labore et dolore magna aliqua"""
```

```snapshot
error[D400]: First line should end with a period
 --> src/mdtest_snippet.py:4:5
  |
4 | /     """lorem ipsum dolor sit amet consectetur adipiscing elit
5 | |     sed do eiusmod tempor incididunt ut labore et dolore magna aliqua"""
  | |________________________________________________________________________^
help: Add period
  |
4 |     """lorem ipsum dolor sit amet consectetur adipiscing elit
  -     sed do eiusmod tempor incididunt ut labore et dolore magna aliqua"""
5 +     sed do eiusmod tempor incididunt ut labore et dolore magna aliqua."""
  |
note: This is an unsafe fix and may change runtime behavior


error[D209]: Multi-line docstring closing quotes should be on a separate line
 --> src/mdtest_snippet.py:4:5
  |
4 | /     """lorem ipsum dolor sit amet consectetur adipiscing elit
5 | |     sed do eiusmod tempor incididunt ut labore et dolore magna aliqua"""
  | |________________________________________________________________________^
help: Move closing quotes to new line
  |
4 |     """lorem ipsum dolor sit amet consectetur adipiscing elit
  -     sed do eiusmod tempor incididunt ut labore et dolore magna aliqua"""
5 +     sed do eiusmod tempor incididunt ut labore et dolore magna aliqua
6 +     """
  |
```
