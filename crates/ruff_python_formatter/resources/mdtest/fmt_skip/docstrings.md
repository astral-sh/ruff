# Skipping docstrings

A skip comment after the closing quotes applies to the whole docstring.

```py
def test():
        # leading comment
    """ This docstring does not
        get formatted
    """ # fmt: skip
        # trailing comment
```

```snapshot
def test():
    # leading comment
    """ This docstring does not
        get formatted
    """  # fmt: skip
    # trailing comment
```

```py
def test():
    # leading comment
    """   This docstring gets formatted
    """ # trailing comment

    and_this +  gets + formatted + too
```

```snapshot
def test():
    # leading comment
    """This docstring gets formatted"""  # trailing comment

    and_this + gets + formatted + too
```
