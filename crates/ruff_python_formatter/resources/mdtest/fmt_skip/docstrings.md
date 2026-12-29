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

```py {data-mdtest="snapshot"}
def test():
    # leading comment
    """ This docstring does not
        get formatted
    """  # fmt: skip
    # trailing comment
```

An ordinary trailing comment lets us collapse the docstring onto one line. We also normalize the
spaces around `+` in the next statement.

```py
def test():
    # leading comment
    """   This docstring gets formatted
    """ # trailing comment

    and_this +  gets + formatted + too
```

```py {data-mdtest="snapshot"}
def test():
    # leading comment
    """This docstring gets formatted"""  # trailing comment

    and_this + gets + formatted + too
```
