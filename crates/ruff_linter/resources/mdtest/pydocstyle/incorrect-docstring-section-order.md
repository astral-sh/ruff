# `incorrect-docstring-section-order` (`D420`)

## Google convention

```toml
target-version = "py315"
lint.preview = false
lint.select = ["D420"]
lint.pydocstyle.convention = "google"
```

### Ordered sections

Argument sections precede return, yield, and exception sections. The argument-section aliases share the same position, so their order relative to one another does not matter.

```py
"""Tests for D420 (section order) with Google convention."""


def correct_order():
    """Summary.

    Args:
        x: Description.

    Keyword Args:
        y: Description.

    Returns:
        int

    Yields:
        int

    Raises:
        ValueError

    Notes:
        Some notes.

    Examples:
        >>> correct_order()
    """


def single_section():
    """Summary.

    Returns:
        int
    """


def correct_args_order():
    """Summary.

    Args:
        x: Description.

    Keyword Args:
        y: Description.

    Returns:
        int
    """


def keyword_args_before_args():
    """Summary.

    Keyword Args:
        y: Description.

    Args:
        x: Description.
    """
```

### Reversed core sections

Ruff reports each core section that appears too late. `Arguments` is an alias for `Args`; intervening unordered sections do not reset the order.

```py
def returns_before_args():
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Returns:
        int

    Args:
        x: Description.
    """
```

```snapshot
error[D420]: Section "Args" appears after section "Returns" but should be before it
 --> src/mdtest_snippet.py:8:5
  |
8 |     Args:
  |     ^^^^
```

```py
def raises_before_returns():
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Raises:
        ValueError

    Returns:
        int
    """
```

```snapshot
error[D420]: Section "Returns" appears after section "Raises" but should be before it
  --> src/mdtest_snippet.py:18:5
   |
18 |     Returns:
   |     ^^^^^^^
```

```py
def raises_before_args():
    # error: 5 [incorrect-docstring-section-order] "Args" appears after section "Raises"
    # error: 5 [incorrect-docstring-section-order] "Returns" appears after section "Raises"
    """Summary.

    Raises:
        ValueError

    Args:
        x: Description.

    Returns:
        int
    """
```

```py
def arguments_alias():
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Returns:
        int

    Arguments:
        x: Description.
    """
```

```snapshot
error[D420]: Section "Arguments" appears after section "Returns" but should be before it
  --> src/mdtest_snippet.py:42:5
   |
42 |     Arguments:
   |     ^^^^^^^^^
```

```py
def returns_then_unordered_then_args():
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Returns:
        int

    Notes:
        Some notes.

    Args:
        x: Description.
    """
```

```snapshot
error[D420]: Section "Args" appears after section "Returns" but should be before it
  --> src/mdtest_snippet.py:55:5
   |
55 |     Args:
   |     ^^^^
```

### Unordered sections and classes

Sections such as `Notes`, `Examples`, and `Attributes` have no prescribed order in the Google convention.

```py
def notes_before_raises_unordered():
    """Summary.

    Notes:
        Some notes.

    Raises:
        ValueError
    """


def unordered_sections_only():
    """Summary.

    Examples:
        >>> func()

    Notes:
        Some notes.
    """


def examples_before_returns():
    """Summary.

    Examples:
        >>> func()

    Returns:
        int
    """


class CorrectClassDocstring:
    """Summary.

    Attributes:
        x: Description.

    Examples:
        >>> obj = CorrectClassDocstring()
    """


class UnorderedClassDocstring:
    """Summary.

    Examples:
        >>> obj = UnorderedClassDocstring()

    Attributes:
        x: Description.
    """
```

### Private functions and ordinary text

The ordering check also applies to private functions. Text without a recognized section heading is accepted.

```py
def _private_function_out_of_order():
    # error: 5 [incorrect-docstring-section-order] "Args" appears after section "Returns"
    """Summary.

    Returns:
        int

    Args:
        x: Description.
    """
```

```py
def no_sections():
    """Summary.

    This is a docstring with no recognized sections at all.
    It just has some plain text that shouldn't trigger D420.
    """


def plain_text_with_section_like_words():
    """Summary.

    Returns the value of x. Notes that this is important.
    This should not be detected as having sections.
    """
```

## NumPy convention

```toml
target-version = "py315"
lint.preview = false
lint.select = ["D420"]
lint.pydocstyle.convention = "numpy"
```

### Ordered sections

The NumPy convention defines an order for recognized sections. A single section or a correctly ordered subset is accepted.

```py
"""Tests for D420 (section order) with NumPy convention."""


def correct_order():
    """Summary.

    Extended Summary
    ----------------
    More details.

    Parameters
    ----------
    x : int
        Description.

    Attributes
    ----------
    attr : int

    Methods
    -------
    method

    Returns
    -------
    int

    Yields
    ------
    int

    Receives
    --------
    int

    Other Parameters
    ----------------
    y : int
        Description.

    Raises
    ------
    ValueError

    Warns
    -----
    UserWarning

    Warnings
    --------
    Be careful.

    See Also
    --------
    other_func

    Notes
    -----
    Some notes.

    References
    ----------
    [1] Reference.

    Examples
    --------
    >>> correct_order()
    """


def single_section():
    """Summary.

    Returns
    -------
    int
    """


def correct_partial():
    """Summary.

    Parameters
    ----------
    x : int
        Description.

    Returns
    -------
    int

    Examples
    --------
    >>> func()
    """
```

### Reversed sections

Ruff reports out-of-order headings, including aliases such as `Other Params`. Section underlines are not part of the diagnostic range.

```py
def single_swap():
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Notes
    -----
    Some notes.

    Returns
    -------
    int
    """
```

```snapshot
error[D420]: Section "Returns" appears after section "Notes" but should be before it
 --> src/mdtest_snippet.py:9:5
  |
9 |     Returns
  |     ^^^^^^^
```

```py
def multiple_out_of_order():
    # error: 5 [incorrect-docstring-section-order] "Returns" appears after section "Examples"
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Examples
    --------
    >>> func()

    Returns
    -------
    int

    Notes
    -----
    Some notes.
    """
```

```snapshot
error[D420]: Section "Notes" appears after section "Examples" but should be before it
  --> src/mdtest_snippet.py:26:5
   |
26 |     Notes
   |     ^^^^^
```

```py
def notes_before_warns():
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Notes
    -----
    Some notes.

    Warns
    -----
    UserWarning
    """
```

```snapshot
error[D420]: Section "Warns" appears after section "Notes" but should be before it
  --> src/mdtest_snippet.py:38:5
   |
38 |     Warns
   |     ^^^^^
```

```py
def other_params_alias():
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Other Params
    ------------
    y : int
        Description.

    Parameters
    ----------
    x : int
        Description.
    """
```

```snapshot
error[D420]: Section "Parameters" appears after section "Other Params" but should be before it
  --> src/mdtest_snippet.py:51:5
   |
51 |     Parameters
   |     ^^^^^^^^^^
```

### Classes and private functions

Class sections and private function docstrings follow the same ordering rules.

```py
class CorrectClassDocstring:
    """Summary.

    Attributes
    ----------
    x : int
        Description.

    Methods
    -------
    do_something
    """
```

```py
class WrongClassDocstring:
    # snapshot: incorrect-docstring-section-order
    """Summary.

    Methods
    -------
    do_something

    Attributes
    ----------
    x : int
        Description.
    """
```

```snapshot
error[D420]: Section "Attributes" appears after section "Methods" but should be before it
  --> src/mdtest_snippet.py:21:5
   |
21 |     Attributes
   |     ^^^^^^^^^^
```

```py
def _private_function_out_of_order():
    # error: 5 [incorrect-docstring-section-order] "Returns" appears after section "Notes"
    """Summary.

    Notes
    -----
    Some notes.

    Returns
    -------
    int
    """
```

### Unrecognized headings and ordinary text

Unrecognized headings do not introduce an ordering constraint. Plain text that mentions a section name is also accepted.

```py
def unrecognized_sections_only():
    """Summary.

    Custom Section
    --------------
    Some content.

    Another Custom
    --------------
    More content.
    """


def unrecognized_mixed_with_recognized():
    """Summary.

    Parameters
    ----------
    x : int
        Description.

    Custom Section
    --------------
    Some content.

    Returns
    -------
    int
    """


def no_sections():
    """Summary.

    This is a docstring with no recognized sections at all.
    It just has some plain text that shouldn't trigger D420.
    """


def plain_text_with_section_like_words():
    """Summary.

    Returns the value of x. Notes that this is important.
    This should not be detected as having sections.
    """
```
