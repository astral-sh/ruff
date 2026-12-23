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

```py {data-mdtest="snapshot"}
class NormalDocstring:
    """This is a docstring."""


class DocstringWithComment0:
    # This is a comment
    """This is a docstring."""
```

A blank line after the comment can separate it from the docstring.

```py
class DocstringWithComment1:
    # This is a comment

    """This is a docstring."""
```

Moving the blank line above the comment puts it immediately after the class header, where we
remove it.

```py
class DocstringWithComment2:

    # This is a comment
    """This is a docstring."""
```

```py {data-mdtest="snapshot"}
class DocstringWithComment2:
    # This is a comment
    """This is a docstring."""
```

With a blank line on each side of the comment, only the one below it survives.

```py
class DocstringWithComment3:

    # This is a comment

    """This is a docstring."""
```

```py {data-mdtest="snapshot"}
class DocstringWithComment3:
    # This is a comment

    """This is a docstring."""
```

Even with extra blank lines on both sides of the comment, we keep just one between the comment
and the docstring. The comment becomes the first line of the class body.

```py
class DocstringWithComment4:


    # This is a comment


    """This is a docstring."""


```

```py {data-mdtest="snapshot"}
class DocstringWithComment4:
    # This is a comment

    """This is a docstring."""
```
