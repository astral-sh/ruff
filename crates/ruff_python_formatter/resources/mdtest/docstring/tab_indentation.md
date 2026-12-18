# Tabs in docstrings

```toml
indent-style = "tab"

[[case]]
name = "four-columns"
indent-width = 4

[[case]]
name = "eight-columns"
indent-width = 8
```

A tab can contribute to the common indentation or align text within the docstring.

## Tabs and alignment spaces

```py
def tab_argument(arg1: str) -> None:
	"""
	Arguments:
		arg1: super duper arg with 2 tabs in front
	"""
```

Spaces before `arg1` can be there for alignment. We keep them even when we use tabs for
indentation.

```py
def space_argument(arg1: str) -> None:
	"""
	Arguments:
	        arg1: super duper arg with a tab and a space in front
	"""
```

## Lines without indentation

```py
def under_indented(arg1: str) -> None:
	"""
	Arguments:
	        arg1: super duper arg with a tab and a space in front
arg2: Not properly indented
	"""
```

```snapshot
def under_indented(arg1: str) -> None:
	"""
		Arguments:
		        arg1: super duper arg with a tab and a space in front
	arg2: Not properly indented
	"""
```

```py
def under_indented_tabs(arg1: str) -> None:
	"""
	Arguments:
		arg1: super duper arg with a tab and a space in front
arg2: Not properly indented
	"""
```

```snapshot
def under_indented_tabs(arg1: str) -> None:
	"""
		Arguments:
			arg1: super duper arg with a tab and a space in front
	arg2: Not properly indented
	"""
```

## Mixing tabs and spaces

```py
def spaces_tabs_over_indent(arg1: str) -> None:
    """
    Arguments:
      	arg1: super duper arg with a tab and a space in front
    """
```

```snapshot
def spaces_tabs_over_indent(arg1: str) -> None:
	"""
	Arguments:
	    arg1: super duper arg with a tab and a space in front
	"""
```

```py
def space_indented_docstring_containing_tabs(arg1: str) -> None:
    """
    Arguments:
    	arg1: super duper arg
    """
```

```snapshot
def space_indented_docstring_containing_tabs(arg1: str) -> None:
	"""
	Arguments:
		arg1: super duper arg
	"""
```

```py
def mixed_indentation(arg1: str) -> None:
	"""
	Arguments:
	        	arg1: super duper arg with a tab and a space in front
	"""
```

```snapshot
def mixed_indentation(arg1: str) -> None:
	"""
	Arguments:
	                arg1: super duper arg with a tab and a space in front
	"""
```

## ASCII art

Replacing alignment spaces with tabs can change the shape of the drawing when we read the
docstring with `inspect.cleandoc`.

```py
def ascii_art():
	r"""
	Look at this beautiful tree.

	    a
	   / \
	  b   c
	 / \
	d   e
	"""


```

```snapshot
def ascii_art():
	r"""
	Look at this beautiful tree.

	    a
	   / \
	  b   c
	 / \
	d   e
	"""
```
