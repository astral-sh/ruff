# `blank-line-after-function-docstring` (`D202`)

```toml
target-version = "py315"
lint.select = ["D202"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Nested functions and comments

A nested function may follow a docstring immediately or after one blank line.

<!-- fmt:off -->

```py
"""Test: blank-line-after-function-docstring special-cases around comment handling."""

# OK
def outer():
    """This is a docstring."""
    def inner():
        return

    return inner


# OK
def outer():
    """This is a docstring."""

    def inner():
        return

    return inner


```

<!-- fmt:on -->

A comment directly before the nested function is also allowed.

<!-- fmt:off -->

```py
# OK
def outer():
    """This is a docstring."""
    # This is a comment.
    def inner():
        return

    return inner


```

<!-- fmt:on -->

One blank line before that comment remains acceptable.

```py
# OK
def outer():
    """This is a docstring."""

    # This is a comment.
    def inner():
        return

    return inner
```

The same exception applies to consecutive comments.

```py
# OK
def outer():
    """This is a docstring."""

    # This is a comment.
    # Followed by another comment.
    def inner():
        return

    return inner
```

Two blank lines before the nested function are removed.

<!-- fmt:off -->

```py
# D202
def outer():
    # snapshot: blank-line-after-function-docstring
    """This is a docstring."""


    def inner():
        return

    return inner


```

<!-- fmt:on -->

```snapshot
error[D202]: No blank lines allowed after function docstring (found 2)
  --> src/mdtest_snippet.py:54:5
   |
54 |     """This is a docstring."""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove blank line(s) after function docstring
   |
54 |     """This is a docstring."""
   -
   -
55 |     def inner():
   |
```

The fix also removes two blank lines before an intervening comment.

<!-- fmt:off -->

```py
# D202
def outer():
    # snapshot: blank-line-after-function-docstring
    """This is a docstring."""


    # This is a comment.
    def inner():
        return

    return inner


```

<!-- fmt:on -->

```snapshot
error[D202]: No blank lines allowed after function docstring (found 2)
  --> src/mdtest_snippet.py:66:5
   |
66 |     """This is a docstring."""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove blank line(s) after function docstring
   |
66 |     """This is a docstring."""
   -
   -
67 |     # This is a comment.
   |
```

A blank line before a comment is removed when another blank line separates the comment from the nested function.

```py
# D202
def outer():
    # snapshot: blank-line-after-function-docstring
    """This is a docstring."""

    # This is a comment.

    def inner():
        return

    return inner
```

```snapshot
error[D202]: No blank lines allowed after function docstring (found 1)
  --> src/mdtest_snippet.py:79:5
   |
79 |     """This is a docstring."""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove blank line(s) after function docstring
   |
79 |     """This is a docstring."""
   -
80 |     # This is a comment.
   |
```
