# Line endings in doctest examples

```toml
docstring-code = "enabled"
indent-style = "space"
indent-width = 4
line-ending = "CarriageReturnLineFeed"
```

The source uses CRLF. We also request CRLF for the formatted code, including the example
inside the docstring.

```py
def doctest_line_ending():
    """
    Do cool stuff.
    >>> def foo( x ):
    ...     print( x )
    ...
    ...     print( x )
    """
    pass
```

```snapshot
def doctest_line_ending():
    """
    Do cool stuff.
    >>> def foo(x):
    ...     print(x)
    ...
    ...     print(x)
    """
    pass
```
