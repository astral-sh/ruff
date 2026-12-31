"""Tests for ignoring section-like headers inside doctest output (Google convention)."""


def doctest_in_google_examples():
    """Summary.

    Examples:
        >>> xr.Variable("x", [1, 2], attrs={"a": 1})
        <xarray.Variable (x: 2)> Size: 16B
        array([1, 2])
        Attributes:
            a:        1
    """


def doctest_with_blankline_marker_google():
    """Summary.

    Examples:
        >>> print("hello\\n\\nReturns:\\n    1")
        hello
        <BLANKLINE>
        Returns:
            1
    """


def doctest_followed_by_real_section_after_blank_line():
    """Summary.

    Examples:
        >>> f()
        Attributes:
            a: 1

    Notes:
        A real section after a blank line is still recognized.
    """


def doctest_followed_by_dedented_real_section():
    """Summary.

    Examples:
        >>> f()
        output.
    Returns:
        A real section dedented below the doctest prompt is still recognized.
    """
