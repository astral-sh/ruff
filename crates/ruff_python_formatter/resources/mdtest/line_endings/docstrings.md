# Line endings in doctest examples

```toml
docstring-code = "enabled"
indent-style = "space"
indent-width = 4
line-ending = "CarriageReturnLineFeed"
```

Formatting the doctest changes the spacing in `foo( x )` and `print( x )`. With CRLF
configured, the rewritten lines and the empty continuation line must still end in CRLF.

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

```py {data-mdtest="snapshot"}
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
