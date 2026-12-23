# Formatting around docstrings

We leave a blank line between a module docstring and the first statement that follows it.
Inside a function or class, the docstring goes directly below the header.

## The statement after a module docstring

```py
"""
Black's `Preview.module_docstring_newlines`
"""
first_stmt_after_module_level_docstring = 1
```

```py {data-mdtest="snapshot"}
"""
Black's `Preview.module_docstring_newlines`
"""

first_stmt_after_module_level_docstring = 1
```

## Raw and regular docstrings

The raw prefix leaves the indentation rules unchanged. We remove the blank line after the header
and shift `a` and `b` left by the same amount in both docstrings.

```py
def raw_docstring():

    r"""Black's `Preview.accept_raw_docstrings`
        a
            b
    """
    pass


def reference_docstring_newlines():

    """A regular docstring for comparison
        a
            b
    """
    pass
```

```py {data-mdtest="snapshot"}
def raw_docstring():
    r"""Black's `Preview.accept_raw_docstrings`
    a
        b
    """
    pass


def reference_docstring_newlines():
    """A regular docstring for comparison
    a
        b
    """
    pass
```

## A class docstring

```py
class RemoveNewlineBeforeClassDocstring:

    """Black's `Preview.no_blank_line_before_class_docstring`"""
```

```py {data-mdtest="snapshot"}
class RemoveNewlineBeforeClassDocstring:
    """Black's `Preview.no_blank_line_before_class_docstring`"""
```
