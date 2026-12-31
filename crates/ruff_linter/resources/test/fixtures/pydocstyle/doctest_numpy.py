"""Tests for ignoring section-like headers inside doctest output (NumPy convention)."""


def issue_29512_mwe():
    """Summary.

    Examples
    --------
    >>> xr.Variable("x", [1, 2], attrs={"a": 1})
    <xarray.Variable (x: 2)> Size: 16B
    array([1, 2])
    Attributes:
        a:        1
    """


def doctest_underlined_section_in_output():
    """Summary.

    Examples
    --------
    >>> print_report()
    Attributes
    ----------
    a: 1
    """


def doctest_with_blankline_marker():
    """Summary.

    Examples
    --------
    >>> print("hello\\n\\nAttributes:\\n    a: 1")
    hello
    <BLANKLINE>
    Attributes:
        a: 1
    """


def doctest_with_continuation_lines():
    """Summary.

    Examples
    --------
    >>> def helper():
    ...     return "Returns:\\n    value"
    >>> helper()
    Returns:
        value
    """


def doctest_empty_prompt_line():
    """Summary.

    Examples
    --------
    >>>
    Attributes:
        a: 1
    """


def doctest_followed_by_real_section():
    """Summary.

    Examples
    --------
    >>> f()
    Attributes:
        a: 1

    Notes
    -----
    A real section after a blank line is still recognized.
    """


def doctest_followed_by_malformed_real_section():
    """Summary.

    Examples
    --------
    >>> f()
    Attributes:
        a: 1

    returns:
    A malformed real section after a blank line is still flagged.
    """


def non_doctest_triple_chevron():
    """Summary.

    Examples
    --------
    >>>not_a_doctest.
    Returns
    -------
    Still detected because `>>>not_a_doctest` lacks whitespace after `>>>`.
    """
