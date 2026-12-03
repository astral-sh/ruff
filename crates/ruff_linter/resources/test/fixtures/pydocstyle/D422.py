def numpy_duplicate(x):
    """Summary.

    Parameters
    ----------
    x : int
        The x.

    Notes
    -----
    First notes.

    Notes
    -----
    Second notes.
    """


def numpy_duplicate_different_case(x):
    """Summary.

    Returns
    -------
    int

    RETURNS
    -------
    int
    """


def numpy_three_times():
    """Summary.

    Examples
    --------
    >>> 1

    Examples
    --------
    >>> 2

    Examples
    --------
    >>> 3
    """


def google_duplicate(x):
    """Summary.

    Args:
        x: The x.

    Returns:
        int

    Args:
        y: The y.
    """


# OK: aliases are different section names.
def google_aliases(x, y):
    """Summary.

    Args:
        x: The x.

    Arguments:
        y: The y.
    """


# OK: `Note` and `Notes` are different sections.
def note_and_notes():
    """Summary.

    Note:
        A note.

    Notes:
        More notes.
    """


# OK: no duplicates.
def numpy_ok(x):
    """Summary.

    Parameters
    ----------
    x : int
        The x.

    Returns
    -------
    int
    """


def numpy_duplicate_see_also():
    """Summary.

    See Also
    --------
    other : Another function.

    Examples
    --------
    >>> 1

    See Also
    --------
    third : A third function.
    """


# OK: Google-style callouts may repeat next to the text they relate to.
def google_callouts():
    """Summary.

    Example:
        >>> save(path, data)

    Warning:
        Saving replaces any existing file.

    Example:
        >>> save(path, data, append=True)

    Warning:
        Appending the same data twice creates duplicate records.
    """


# OK: headings inside example code aren't sections of this docstring.
def nested_in_example():
    """Summary.

    Args:
        x: The x.

    Examples:
        Write a tool:

            def foo(bar: str) -> str:
                '''The foo.

                Args:
                    bar: The bar.
                '''
    """
