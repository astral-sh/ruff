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

The first tab aligns `Arguments:` with the opening quotes. The second tab indents `arg1`
relative to `Arguments:`.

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

`arg2` starts at the left margin, so the lines of text have no indentation in common. We add one
tab to all three lines and keep the eight spaces that align `arg1`.

```py
def under_indented(arg1: str) -> None:
	"""
	Arguments:
	        arg1: super duper arg with a tab and a space in front
arg2: Not properly indented
	"""
```

```py {data-mdtest="snapshot"}
def under_indented(arg1: str) -> None:
	"""
		Arguments:
		        arg1: super duper arg with a tab and a space in front
	arg2: Not properly indented
	"""
```

Here `arg1` uses a second tab for indentation. Shifting the text to the right by one tab keeps
`arg1` one level deeper than `Arguments:`.

```py
def under_indented_tabs(arg1: str) -> None:
	"""
	Arguments:
		arg1: super duper arg with a tab and a space in front
arg2: Not properly indented
	"""
```

```py {data-mdtest="snapshot"}
def under_indented_tabs(arg1: str) -> None:
	"""
		Arguments:
			arg1: super duper arg with a tab and a space in front
	arg2: Not properly indented
	"""
```

## Mixing tabs and spaces

The tab after six spaces brings `arg1` to column eight. Relative to `Arguments:`, that leaves
four spaces to preserve.

```py
def spaces_tabs_over_indent(arg1: str) -> None:
    """
    Arguments:
      	arg1: super duper arg with a tab and a space in front
    """
```

```py {data-mdtest="snapshot"}
def spaces_tabs_over_indent(arg1: str) -> None:
	"""
	Arguments:
	    arg1: super duper arg with a tab and a space in front
	"""
```

The docstring is indented with spaces, but `arg1` has an extra tab. We can convert the common
indentation to tabs and keep the tab that belongs to the argument.

```py
def space_indented_docstring_containing_tabs(arg1: str) -> None:
    """
    Arguments:
    	arg1: super duper arg
    """
```

```py {data-mdtest="snapshot"}
def space_indented_docstring_containing_tabs(arg1: str) -> None:
	"""
	Arguments:
		arg1: super duper arg
	"""
```

Removing the common indentation would leave spaces followed by a tab. We expand that part to
spaces so it keeps the same width on the next formatting pass.

```py
def mixed_indentation(arg1: str) -> None:
	"""
	Arguments:
	        	arg1: super duper arg with a tab and a space in front
	"""
```

```py {data-mdtest="snapshot"}
def mixed_indentation(arg1: str) -> None:
	"""
	Arguments:
	                arg1: super duper arg with a tab and a space in front
	"""
```

## ASCII art

`inspect.cleandoc` expands tabs at eight-column stops. Even with a tab width of four, replacing
the four spaces before `a` with a tab would move the top of the tree four columns to the right
when we read the docstring.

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
