# Blank lines before a class docstring

We remove blank lines immediately after the class header. If a comment comes first, we keep up
to one blank line between it and the docstring.

```py
class NormalDocstring:

    """This is a docstring."""


class DocstringWithComment0:
    # This is a comment
    """This is a docstring."""
```

```snapshot
class NormalDocstring:
    """This is a docstring."""


class DocstringWithComment0:
    # This is a comment
    """This is a docstring."""
```

```py
class DocstringWithComment1:
    # This is a comment

    """This is a docstring."""
```

```py
class DocstringWithComment2:

    # This is a comment
    """This is a docstring."""
```

```snapshot
class DocstringWithComment2:
    # This is a comment
    """This is a docstring."""
```

```py
class DocstringWithComment3:

    # This is a comment

    """This is a docstring."""
```

```snapshot
class DocstringWithComment3:
    # This is a comment

    """This is a docstring."""
```

```py
class DocstringWithComment4:


    # This is a comment


    """This is a docstring."""


```

```snapshot
class DocstringWithComment4:
    # This is a comment

    """This is a docstring."""
```
