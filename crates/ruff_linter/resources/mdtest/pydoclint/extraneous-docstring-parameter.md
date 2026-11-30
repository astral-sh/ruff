# `extraneous-docstring-parameter` (`DOC102`)

```toml
lint.preview = true
lint.select = ["DOC102"]
```

## Inferring the parameter style

An underlined `Parameters` heading selects NumPy parsing even when only some parameters have types.

```py
def numpy_parameters(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters
    ----------
    value : int
        The input value.
    extra
        An extra parameter.
    """
    return value
```

A `Parameters:` heading without an underline accepts Google-style entries.

```py
def google_parameters(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters:
        extra: An extra parameter.
        value: The input value.
    """
    return value
```

An underline under `Args:` still allows Google-style entries with parenthesized types.

```py
def google_args(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Args:
        -----
        value (int): The input value.
        extra (str): An extra parameter.
    """
    return value
```

## Explicit NumPy convention

```toml
lint.preview = true
lint.select = ["DOC102"]
lint.pydocstyle.convention = "numpy"
```

### Unknown section headings

An underlined section ends the parameter list even when its name is not a recognized NumPy section.
Neither the heading nor its contents are parameter declarations.

```py
def unknown_section(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.

    Note
    ----
    explanation
    """
    return value


def multiword_section(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.

    Custom Details
    --------------
    metadata
    """
    return value


def extra_before_unknown_section(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.
    extra : int
        An extra parameter.

    Note
    ----
    explanation
    """
    return value
```

### Equals underlines

Equals underlines mark section boundaries just like dashed underlines.

```py
def equals_underline(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        A value.

    metadata
    ========
    explanation
    """
    return value
```

### Untyped parameters

Parameters without type annotations remain part of the parameter list.

```py
def untyped_parameters(value):
    """Describe a value.

    Parameters
    ----------
    value
    """
    return value


def untyped_parameters_with_blank_line(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters
    ----------
    value

    extra
        An extra parameter.
    """
    return value
```

### Indented headings in descriptions

An underlined heading inside a parameter description does not end the parameter list.

```py
def indented_heading(value):
    """Describe a value.

    Parameters
    ----------
    value : int
        Note
        ----
        More information about the value.
    """
    return value


def extra_after_indented_heading(value):
    # error: [extraneous-docstring-parameter] "parameter `extra`"
    """Describe a value.

    Parameters
    ----------
    value : int
        Note
        ----
        More information about the value.
    extra : int
        An extra parameter.
    """
    return value
```
