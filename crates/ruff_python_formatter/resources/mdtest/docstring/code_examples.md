# Python examples in docstrings

```toml
[[case]]
name = "four-spaces"
docstring-code = "disabled"
indent-style = "space"
indent-width = 4

[[case]]
name = "two-spaces"
docstring-code = "disabled"
indent-style = "space"
indent-width = 2

[[case]]
name = "wide-tabs"
docstring-code = "disabled"
indent-style = "tab"
indent-width = 8

[[case]]
name = "tabs"
docstring-code = "disabled"
indent-style = "tab"
indent-width = 4

[[case]]
name = "format-four-spaces"
docstring-code = "enabled"
indent-style = "space"
indent-width = 4

[[case]]
name = "format-two-spaces"
docstring-code = "enabled"
indent-style = "space"
indent-width = 2

[[case]]
name = "format-wide-tabs"
docstring-code = "enabled"
indent-style = "tab"
indent-width = 8

[[case]]
name = "format-tabs"
docstring-code = "enabled"
indent-style = "tab"
indent-width = 4

[[case]]
name = "width-60"
docstring-code = "enabled"
docstring-code-line-width = 60
indent-style = "space"
indent-width = 4
```

When `docstring-code` is enabled, we format Python examples in doctests, reStructuredText and
Markdown. The same examples with formatting disabled show which changes come from formatting
the surrounding docstring.

## Doctest prompts

We format the Python after the prompt and leave the expected output alone. Another `>>>`
starts a new example.

```py
def doctest_simple():
    """
    Do cool stuff.

    >>> cool_stuff( 1 )
    2
    """
    pass
```

```snapshot
--- two-spaces
def doctest_simple():
  """
  Do cool stuff.

  >>> cool_stuff( 1 )
  2
  """
  pass

--- wide-tabs, tabs
def doctest_simple():
	"""
	Do cool stuff.

	>>> cool_stuff( 1 )
	2
	"""
	pass

--- format-four-spaces, width-60
def doctest_simple():
    """
    Do cool stuff.

    >>> cool_stuff(1)
    2
    """
    pass

--- format-two-spaces
def doctest_simple():
  """
  Do cool stuff.

  >>> cool_stuff(1)
  2
  """
  pass

--- format-wide-tabs, format-tabs
def doctest_simple():
	"""
	Do cool stuff.

	>>> cool_stuff(1)
	2
	"""
	pass
```

```py
def doctest_simple_continued():
    """
    Do cool stuff.

    >>> def cool_stuff( x ):
    ...     print( f"hi {x}" );
    hi 2
    """
    pass
```

```snapshot
--- two-spaces
def doctest_simple_continued():
  """
  Do cool stuff.

  >>> def cool_stuff( x ):
  ...     print( f"hi {x}" );
  hi 2
  """
  pass

--- wide-tabs, tabs
def doctest_simple_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff( x ):
	...     print( f"hi {x}" );
	hi 2
	"""
	pass

--- format-four-spaces, width-60
def doctest_simple_continued():
    """
    Do cool stuff.

    >>> def cool_stuff(x):
    ...     print(f"hi {x}")
    hi 2
    """
    pass

--- format-two-spaces
def doctest_simple_continued():
  """
  Do cool stuff.

  >>> def cool_stuff(x):
  ...   print(f"hi {x}")
  hi 2
  """
  pass

--- format-wide-tabs
def doctest_simple_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...         print(f"hi {x}")
	hi 2
	"""
	pass

--- format-tabs
def doctest_simple_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...     print(f"hi {x}")
	hi 2
	"""
	pass
```

```py
def doctest_adjacent():
    """
    Do cool stuff.

    >>> cool_stuff( x )
    >>> cool_stuff( y )
    2
    """
    pass
```

```snapshot
--- two-spaces
def doctest_adjacent():
  """
  Do cool stuff.

  >>> cool_stuff( x )
  >>> cool_stuff( y )
  2
  """
  pass

--- wide-tabs, tabs
def doctest_adjacent():
	"""
	Do cool stuff.

	>>> cool_stuff( x )
	>>> cool_stuff( y )
	2
	"""
	pass

--- format-four-spaces, width-60
def doctest_adjacent():
    """
    Do cool stuff.

    >>> cool_stuff(x)
    >>> cool_stuff(y)
    2
    """
    pass

--- format-two-spaces
def doctest_adjacent():
  """
  Do cool stuff.

  >>> cool_stuff(x)
  >>> cool_stuff(y)
  2
  """
  pass

--- format-wide-tabs, format-tabs
def doctest_adjacent():
	"""
	Do cool stuff.

	>>> cool_stuff(x)
	>>> cool_stuff(y)
	2
	"""
	pass
```

## The end of a doctest

The last line of the example can share a line with the closing quotes.

```py
def doctest_last_line():
    """
    Do cool stuff.

    >>> cool_stuff( x )
    """
    pass
```

```snapshot
--- two-spaces
def doctest_last_line():
  """
  Do cool stuff.

  >>> cool_stuff( x )
  """
  pass

--- wide-tabs, tabs
def doctest_last_line():
	"""
	Do cool stuff.

	>>> cool_stuff( x )
	"""
	pass

--- format-four-spaces, width-60
def doctest_last_line():
    """
    Do cool stuff.

    >>> cool_stuff(x)
    """
    pass

--- format-two-spaces
def doctest_last_line():
  """
  Do cool stuff.

  >>> cool_stuff(x)
  """
  pass

--- format-wide-tabs, format-tabs
def doctest_last_line():
	"""
	Do cool stuff.

	>>> cool_stuff(x)
	"""
	pass
```

```py
def doctest_last_line_continued():
    """
    Do cool stuff.

    >>> def cool_stuff( x ):
    ...     print( f"hi {x}" );
    """
    pass
```

```snapshot
--- two-spaces
def doctest_last_line_continued():
  """
  Do cool stuff.

  >>> def cool_stuff( x ):
  ...     print( f"hi {x}" );
  """
  pass

--- wide-tabs, tabs
def doctest_last_line_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff( x ):
	...     print( f"hi {x}" );
	"""
	pass

--- format-four-spaces, width-60
def doctest_last_line_continued():
    """
    Do cool stuff.

    >>> def cool_stuff(x):
    ...     print(f"hi {x}")
    """
    pass

--- format-two-spaces
def doctest_last_line_continued():
  """
  Do cool stuff.

  >>> def cool_stuff(x):
  ...   print(f"hi {x}")
  """
  pass

--- format-wide-tabs
def doctest_last_line_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...         print(f"hi {x}")
	"""
	pass

--- format-tabs
def doctest_last_line_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...     print(f"hi {x}")
	"""
	pass
```

```py
def doctest_really_last_line():
    """
    Do cool stuff.

    >>> cool_stuff( x )"""
    pass
```

```snapshot
--- two-spaces
def doctest_really_last_line():
  """
  Do cool stuff.

  >>> cool_stuff( x )"""
  pass

--- wide-tabs, tabs
def doctest_really_last_line():
	"""
	Do cool stuff.

	>>> cool_stuff( x )"""
	pass

--- format-four-spaces, width-60
def doctest_really_last_line():
    """
    Do cool stuff.

    >>> cool_stuff(x)"""
    pass

--- format-two-spaces
def doctest_really_last_line():
  """
  Do cool stuff.

  >>> cool_stuff(x)"""
  pass

--- format-wide-tabs, format-tabs
def doctest_really_last_line():
	"""
	Do cool stuff.

	>>> cool_stuff(x)"""
	pass
```

```py
def doctest_really_last_line_continued():
    """
    Do cool stuff.

    >>> cool_stuff( x )
    ... more( y )"""
    pass
```

```snapshot
--- two-spaces
def doctest_really_last_line_continued():
  """
  Do cool stuff.

  >>> cool_stuff( x )
  ... more( y )"""
  pass

--- wide-tabs, tabs
def doctest_really_last_line_continued():
	"""
	Do cool stuff.

	>>> cool_stuff( x )
	... more( y )"""
	pass

--- format-four-spaces, width-60
def doctest_really_last_line_continued():
    """
    Do cool stuff.

    >>> cool_stuff(x)
    ... more(y)"""
    pass

--- format-two-spaces
def doctest_really_last_line_continued():
  """
  Do cool stuff.

  >>> cool_stuff(x)
  ... more(y)"""
  pass

--- format-wide-tabs, format-tabs
def doctest_really_last_line_continued():
	"""
	Do cool stuff.

	>>> cool_stuff(x)
	... more(y)"""
	pass
```

## Empty continuation lines

A bare `...` represents a blank line in the example.

```py
def doctest_blank_continued():
    """
    Do cool stuff.

    >>> def cool_stuff ( x ):
    ...     print( x )
    ...
    ...     print( x )
    """
    pass
```

```snapshot
--- two-spaces
def doctest_blank_continued():
  """
  Do cool stuff.

  >>> def cool_stuff ( x ):
  ...     print( x )
  ...
  ...     print( x )
  """
  pass

--- wide-tabs, tabs
def doctest_blank_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff ( x ):
	...     print( x )
	...
	...     print( x )
	"""
	pass

--- format-four-spaces, width-60
def doctest_blank_continued():
    """
    Do cool stuff.

    >>> def cool_stuff(x):
    ...     print(x)
    ...
    ...     print(x)
    """
    pass

--- format-two-spaces
def doctest_blank_continued():
  """
  Do cool stuff.

  >>> def cool_stuff(x):
  ...   print(x)
  ...
  ...   print(x)
  """
  pass

--- format-wide-tabs
def doctest_blank_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...         print(x)
	...
	...         print(x)
	"""
	pass

--- format-tabs
def doctest_blank_continued():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...     print(x)
	...
	...     print(x)
	"""
	pass
```

```py
def doctest_blank_end():
    """
    Do cool stuff.

    >>> def cool_stuff ( x ):
    ...     print( x )
    ...     print( x )
    ...
    """
    pass
```

```snapshot
--- two-spaces
def doctest_blank_end():
  """
  Do cool stuff.

  >>> def cool_stuff ( x ):
  ...     print( x )
  ...     print( x )
  ...
  """
  pass

--- wide-tabs, tabs
def doctest_blank_end():
	"""
	Do cool stuff.

	>>> def cool_stuff ( x ):
	...     print( x )
	...     print( x )
	...
	"""
	pass

--- format-four-spaces, width-60
def doctest_blank_end():
    """
    Do cool stuff.

    >>> def cool_stuff(x):
    ...     print(x)
    ...     print(x)
    """
    pass

--- format-two-spaces
def doctest_blank_end():
  """
  Do cool stuff.

  >>> def cool_stuff(x):
  ...   print(x)
  ...   print(x)
  """
  pass

--- format-wide-tabs
def doctest_blank_end():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...         print(x)
	...         print(x)
	"""
	pass

--- format-tabs
def doctest_blank_end():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...     print(x)
	...     print(x)
	"""
	pass
```

```py
def doctest_blank_end_then_some_text():
    """
    Do cool stuff.

    >>> def cool_stuff ( x ):
    ...     print( x )
    ...     print( x )
    ...

    And say something else.
    """
    pass
```

```snapshot
--- two-spaces
def doctest_blank_end_then_some_text():
  """
  Do cool stuff.

  >>> def cool_stuff ( x ):
  ...     print( x )
  ...     print( x )
  ...

  And say something else.
  """
  pass

--- wide-tabs, tabs
def doctest_blank_end_then_some_text():
	"""
	Do cool stuff.

	>>> def cool_stuff ( x ):
	...     print( x )
	...     print( x )
	...

	And say something else.
	"""
	pass

--- format-four-spaces, width-60
def doctest_blank_end_then_some_text():
    """
    Do cool stuff.

    >>> def cool_stuff(x):
    ...     print(x)
    ...     print(x)

    And say something else.
    """
    pass

--- format-two-spaces
def doctest_blank_end_then_some_text():
  """
  Do cool stuff.

  >>> def cool_stuff(x):
  ...   print(x)
  ...   print(x)

  And say something else.
  """
  pass

--- format-wide-tabs
def doctest_blank_end_then_some_text():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...         print(x)
	...         print(x)

	And say something else.
	"""
	pass

--- format-tabs
def doctest_blank_end_then_some_text():
	"""
	Do cool stuff.

	>>> def cool_stuff(x):
	...     print(x)
	...     print(x)

	And say something else.
	"""
	pass
```

## Triple-quoted strings

Formatting a string inside a doctest must leave the enclosing docstring valid.

```py
def doctest_with_triple_single():
    """
    Do cool stuff.

    >>> x        =      '''tricksy'''
    """
    pass
```

```snapshot
--- two-spaces
def doctest_with_triple_single():
  """
  Do cool stuff.

  >>> x        =      '''tricksy'''
  """
  pass

--- wide-tabs, tabs
def doctest_with_triple_single():
	"""
	Do cool stuff.

	>>> x        =      '''tricksy'''
	"""
	pass

--- format-four-spaces, width-60
def doctest_with_triple_single():
    """
    Do cool stuff.

    >>> x = '''tricksy'''
    """
    pass

--- format-two-spaces
def doctest_with_triple_single():
  """
  Do cool stuff.

  >>> x = '''tricksy'''
  """
  pass

--- format-wide-tabs, format-tabs
def doctest_with_triple_single():
	"""
	Do cool stuff.

	>>> x = '''tricksy'''
	"""
	pass
```

```py
def doctest_with_triple_single():
    """
    Do cool stuff.

    >>> x    = f'''tricksy'''
    """
    pass
```

```snapshot
--- two-spaces
def doctest_with_triple_single():
  """
  Do cool stuff.

  >>> x    = f'''tricksy'''
  """
  pass

--- wide-tabs, tabs
def doctest_with_triple_single():
	"""
	Do cool stuff.

	>>> x    = f'''tricksy'''
	"""
	pass

--- format-four-spaces, width-60
def doctest_with_triple_single():
    """
    Do cool stuff.

    >>> x = f'''tricksy'''
    """
    pass

--- format-two-spaces
def doctest_with_triple_single():
  """
  Do cool stuff.

  >>> x = f'''tricksy'''
  """
  pass

--- format-wide-tabs, format-tabs
def doctest_with_triple_single():
	"""
	Do cool stuff.

	>>> x = f'''tricksy'''
	"""
	pass
```

```py
def doctest_with_triple_escaped_double():
    """
    Do cool stuff.

    >>> x       =       '''\"\"\"'''
    """
    pass
```

```snapshot
--- two-spaces
def doctest_with_triple_escaped_double():
  """
  Do cool stuff.

  >>> x       =       '''\"\"\"'''
  """
  pass

--- wide-tabs, tabs
def doctest_with_triple_escaped_double():
	"""
	Do cool stuff.

	>>> x       =       '''\"\"\"'''
	"""
	pass

--- format-four-spaces, width-60
def doctest_with_triple_escaped_double():
    """
    Do cool stuff.

    >>> x = '''\"\"\"'''
    """
    pass

--- format-two-spaces
def doctest_with_triple_escaped_double():
  """
  Do cool stuff.

  >>> x = '''\"\"\"'''
  """
  pass

--- format-wide-tabs, format-tabs
def doctest_with_triple_escaped_double():
	"""
	Do cool stuff.

	>>> x = '''\"\"\"'''
	"""
	pass
```

```py
def doctest_with_triple_inverted():
    '''
    Do cool stuff.

    >>> x   =   """tricksy"""
    '''
    pass
```

```snapshot
--- two-spaces
def doctest_with_triple_inverted():
  '''
  Do cool stuff.

  >>> x   =   """tricksy"""
  '''
  pass

--- wide-tabs, tabs
def doctest_with_triple_inverted():
	'''
	Do cool stuff.

	>>> x   =   """tricksy"""
	'''
	pass

--- format-four-spaces, width-60
def doctest_with_triple_inverted():
    '''
    Do cool stuff.

    >>> x = """tricksy"""
    '''
    pass

--- format-two-spaces
def doctest_with_triple_inverted():
  '''
  Do cool stuff.

  >>> x = """tricksy"""
  '''
  pass

--- format-wide-tabs, format-tabs
def doctest_with_triple_inverted():
	'''
	Do cool stuff.

	>>> x = """tricksy"""
	'''
	pass
```

```py
def doctest_with_triple_inverted_fstring():
    '''
    Do cool stuff.

    >>> x        = f"""tricksy"""
    '''
    pass
```

```snapshot
--- two-spaces
def doctest_with_triple_inverted_fstring():
  '''
  Do cool stuff.

  >>> x        = f"""tricksy"""
  '''
  pass

--- wide-tabs, tabs
def doctest_with_triple_inverted_fstring():
	'''
	Do cool stuff.

	>>> x        = f"""tricksy"""
	'''
	pass

--- format-four-spaces, width-60
def doctest_with_triple_inverted_fstring():
    '''
    Do cool stuff.

    >>> x = f"""tricksy"""
    '''
    pass

--- format-two-spaces
def doctest_with_triple_inverted_fstring():
  '''
  Do cool stuff.

  >>> x = f"""tricksy"""
  '''
  pass

--- format-wide-tabs, format-tabs
def doctest_with_triple_inverted_fstring():
	'''
	Do cool stuff.

	>>> x = f"""tricksy"""
	'''
	pass
```

## A docstring inside a doctest

We format the function in the example without recursively formatting the doctest inside it.

```py
def doctest_nested_doctest_not_formatted():
    '''
    Do cool stuff.

    >>> def nested( x   ):
    ...     """
    ...     Do nested cool stuff.
    ...     >>> func_call( 5 )
    ...     """
    ...     pass
    '''
    pass
```

```snapshot
--- two-spaces
def doctest_nested_doctest_not_formatted():
  '''
  Do cool stuff.

  >>> def nested( x   ):
  ...     """
  ...     Do nested cool stuff.
  ...     >>> func_call( 5 )
  ...     """
  ...     pass
  '''
  pass

--- wide-tabs, tabs
def doctest_nested_doctest_not_formatted():
	'''
	Do cool stuff.

	>>> def nested( x   ):
	...     """
	...     Do nested cool stuff.
	...     >>> func_call( 5 )
	...     """
	...     pass
	'''
	pass

--- format-four-spaces, width-60
def doctest_nested_doctest_not_formatted():
    '''
    Do cool stuff.

    >>> def nested(x):
    ...     """
    ...     Do nested cool stuff.
    ...     >>> func_call( 5 )
    ...     """
    ...     pass
    '''
    pass

--- format-two-spaces
def doctest_nested_doctest_not_formatted():
  '''
  Do cool stuff.

  >>> def nested(x):
  ...   """
  ...   Do nested cool stuff.
  ...   >>> func_call( 5 )
  ...   """
  ...   pass
  '''
  pass

--- format-wide-tabs
def doctest_nested_doctest_not_formatted():
	'''
	Do cool stuff.

	>>> def nested(x):
	...         """
	...         Do nested cool stuff.
	...         >>> func_call( 5 )
	...         """
	...         pass
	'''
	pass

--- format-tabs
def doctest_nested_doctest_not_formatted():
	'''
	Do cool stuff.

	>>> def nested(x):
	...     """
	...     Do nested cool stuff.
	...     >>> func_call( 5 )
	...     """
	...     pass
	'''
	pass
```

## Indented prompts

The next example can start in a different column.

```py
def doctest_varying_start_column():
    '''
    Do cool stuff.

    >>> assert    ("Easy!")
      >>> import                      math
          >>> math.floor(  1.9  )
          1
    '''
    pass
```

```snapshot
--- four-spaces
def doctest_varying_start_column():
    """
    Do cool stuff.

    >>> assert    ("Easy!")
      >>> import                      math
          >>> math.floor(  1.9  )
          1
    """
    pass

--- two-spaces
def doctest_varying_start_column():
  """
  Do cool stuff.

  >>> assert    ("Easy!")
    >>> import                      math
        >>> math.floor(  1.9  )
        1
  """
  pass

--- wide-tabs, tabs
def doctest_varying_start_column():
	"""
	Do cool stuff.

	>>> assert    ("Easy!")
	  >>> import                      math
	      >>> math.floor(  1.9  )
	      1
	"""
	pass

--- format-four-spaces, width-60
def doctest_varying_start_column():
    """
    Do cool stuff.

    >>> assert "Easy!"
      >>> import math
          >>> math.floor(1.9)
          1
    """
    pass

--- format-two-spaces
def doctest_varying_start_column():
  """
  Do cool stuff.

  >>> assert "Easy!"
    >>> import math
        >>> math.floor(1.9)
        1
  """
  pass

--- format-wide-tabs, format-tabs
def doctest_varying_start_column():
	"""
	Do cool stuff.

	>>> assert "Easy!"
	  >>> import math
	      >>> math.floor(1.9)
	      1
	"""
	pass
```

The text in the docstring describes the old behavior. With a dynamic line width, we count the
indentation and prompt, so both calls wrap.

```py
def doctest_long_lines():
    '''
    Do cool stuff.

    This won't get wrapped even though it exceeds our configured
    line width because it doesn't exceed the line width within this
    docstring. e.g, the `f` in `foo` is treated as the first column.
    >>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey)

    But this one is long enough to get wrapped.
    >>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey, spider, bear, leopard)
    '''
    # This demonstrates a normal line that will get wrapped but won't
    # get wrapped in the docstring above because of how the line-width
    # setting gets reset at the first column in each code snippet.
    foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey)
```

```snapshot
--- four-spaces
def doctest_long_lines():
    """
    Do cool stuff.

    This won't get wrapped even though it exceeds our configured
    line width because it doesn't exceed the line width within this
    docstring. e.g, the `f` in `foo` is treated as the first column.
    >>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey)

    But this one is long enough to get wrapped.
    >>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey, spider, bear, leopard)
    """
    # This demonstrates a normal line that will get wrapped but won't
    # get wrapped in the docstring above because of how the line-width
    # setting gets reset at the first column in each code snippet.
    foo, bar, quux = this_is_a_long_line(
        lion, giraffe, hippo, zeba, lemur, penguin, monkey
    )

--- two-spaces
def doctest_long_lines():
  """
  Do cool stuff.

  This won't get wrapped even though it exceeds our configured
  line width because it doesn't exceed the line width within this
  docstring. e.g, the `f` in `foo` is treated as the first column.
  >>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey)

  But this one is long enough to get wrapped.
  >>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey, spider, bear, leopard)
  """
  # This demonstrates a normal line that will get wrapped but won't
  # get wrapped in the docstring above because of how the line-width
  # setting gets reset at the first column in each code snippet.
  foo, bar, quux = this_is_a_long_line(
    lion, giraffe, hippo, zeba, lemur, penguin, monkey
  )

--- wide-tabs, tabs
def doctest_long_lines():
	"""
	Do cool stuff.

	This won't get wrapped even though it exceeds our configured
	line width because it doesn't exceed the line width within this
	docstring. e.g, the `f` in `foo` is treated as the first column.
	>>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey)

	But this one is long enough to get wrapped.
	>>> foo, bar, quux = this_is_a_long_line(lion, giraffe, hippo, zeba, lemur, penguin, monkey, spider, bear, leopard)
	"""
	# This demonstrates a normal line that will get wrapped but won't
	# get wrapped in the docstring above because of how the line-width
	# setting gets reset at the first column in each code snippet.
	foo, bar, quux = this_is_a_long_line(
		lion, giraffe, hippo, zeba, lemur, penguin, monkey
	)

--- format-four-spaces
def doctest_long_lines():
    """
    Do cool stuff.

    This won't get wrapped even though it exceeds our configured
    line width because it doesn't exceed the line width within this
    docstring. e.g, the `f` in `foo` is treated as the first column.
    >>> foo, bar, quux = this_is_a_long_line(
    ...     lion, giraffe, hippo, zeba, lemur, penguin, monkey
    ... )

    But this one is long enough to get wrapped.
    >>> foo, bar, quux = this_is_a_long_line(
    ...     lion, giraffe, hippo, zeba, lemur, penguin, monkey, spider, bear, leopard
    ... )
    """
    # This demonstrates a normal line that will get wrapped but won't
    # get wrapped in the docstring above because of how the line-width
    # setting gets reset at the first column in each code snippet.
    foo, bar, quux = this_is_a_long_line(
        lion, giraffe, hippo, zeba, lemur, penguin, monkey
    )

--- format-two-spaces
def doctest_long_lines():
  """
  Do cool stuff.

  This won't get wrapped even though it exceeds our configured
  line width because it doesn't exceed the line width within this
  docstring. e.g, the `f` in `foo` is treated as the first column.
  >>> foo, bar, quux = this_is_a_long_line(
  ...   lion, giraffe, hippo, zeba, lemur, penguin, monkey
  ... )

  But this one is long enough to get wrapped.
  >>> foo, bar, quux = this_is_a_long_line(
  ...   lion, giraffe, hippo, zeba, lemur, penguin, monkey, spider, bear, leopard
  ... )
  """
  # This demonstrates a normal line that will get wrapped but won't
  # get wrapped in the docstring above because of how the line-width
  # setting gets reset at the first column in each code snippet.
  foo, bar, quux = this_is_a_long_line(
    lion, giraffe, hippo, zeba, lemur, penguin, monkey
  )

--- format-wide-tabs
def doctest_long_lines():
	"""
	Do cool stuff.

	This won't get wrapped even though it exceeds our configured
	line width because it doesn't exceed the line width within this
	docstring. e.g, the `f` in `foo` is treated as the first column.
	>>> foo, bar, quux = this_is_a_long_line(
	...         lion, giraffe, hippo, zeba, lemur, penguin, monkey
	... )

	But this one is long enough to get wrapped.
	>>> foo, bar, quux = this_is_a_long_line(
	...         lion,
	...         giraffe,
	...         hippo,
	...         zeba,
	...         lemur,
	...         penguin,
	...         monkey,
	...         spider,
	...         bear,
	...         leopard,
	... )
	"""
	# This demonstrates a normal line that will get wrapped but won't
	# get wrapped in the docstring above because of how the line-width
	# setting gets reset at the first column in each code snippet.
	foo, bar, quux = this_is_a_long_line(
		lion, giraffe, hippo, zeba, lemur, penguin, monkey
	)

--- format-tabs
def doctest_long_lines():
	"""
	Do cool stuff.

	This won't get wrapped even though it exceeds our configured
	line width because it doesn't exceed the line width within this
	docstring. e.g, the `f` in `foo` is treated as the first column.
	>>> foo, bar, quux = this_is_a_long_line(
	...     lion, giraffe, hippo, zeba, lemur, penguin, monkey
	... )

	But this one is long enough to get wrapped.
	>>> foo, bar, quux = this_is_a_long_line(
	...     lion, giraffe, hippo, zeba, lemur, penguin, monkey, spider, bear, leopard
	... )
	"""
	# This demonstrates a normal line that will get wrapped but won't
	# get wrapped in the docstring above because of how the line-width
	# setting gets reset at the first column in each code snippet.
	foo, bar, quux = this_is_a_long_line(
		lion, giraffe, hippo, zeba, lemur, penguin, monkey
	)

--- width-60
def doctest_long_lines():
    """
    Do cool stuff.

    This won't get wrapped even though it exceeds our configured
    line width because it doesn't exceed the line width within this
    docstring. e.g, the `f` in `foo` is treated as the first column.
    >>> foo, bar, quux = this_is_a_long_line(
    ...     lion, giraffe, hippo, zeba, lemur, penguin, monkey
    ... )

    But this one is long enough to get wrapped.
    >>> foo, bar, quux = this_is_a_long_line(
    ...     lion,
    ...     giraffe,
    ...     hippo,
    ...     zeba,
    ...     lemur,
    ...     penguin,
    ...     monkey,
    ...     spider,
    ...     bear,
    ...     leopard,
    ... )
    """
    # This demonstrates a normal line that will get wrapped but won't
    # get wrapped in the docstring above because of how the line-width
    # setting gets reset at the first column in each code snippet.
    foo, bar, quux = this_is_a_long_line(
        lion, giraffe, hippo, zeba, lemur, penguin, monkey
    )
```

## Invalid Python

If the example doesn’t parse, we leave it alone.

```py
def doctest_skipped_simple():
    """
    Do cool stuff.

    >>> cool-stuff( x ):
    2
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def doctest_skipped_simple():
  """
  Do cool stuff.

  >>> cool-stuff( x ):
  2
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def doctest_skipped_simple():
	"""
	Do cool stuff.

	>>> cool-stuff( x ):
	2
	"""
	pass
```

```py
def doctest_skipped_simple_continued():
    """
    Do cool stuff.

    >>> def cool-stuff( x ):
    ...     print( f"hi {x}" );
    2
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def doctest_skipped_simple_continued():
  """
  Do cool stuff.

  >>> def cool-stuff( x ):
  ...     print( f"hi {x}" );
  2
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def doctest_skipped_simple_continued():
	"""
	Do cool stuff.

	>>> def cool-stuff( x ):
	...     print( f"hi {x}" );
	2
	"""
	pass
```

## Misaligned continuation prompts

A continuation prompt at a different indentation ends the example. We can still format a
complete statement before it.

```py
def doctest_skipped_inconsistent_indent():
    """
    Do cool stuff.

     >>> def cool_stuff( x ):
    ...     print( f"hi {x}" );
    hi 2
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def doctest_skipped_inconsistent_indent():
  """
  Do cool stuff.

   >>> def cool_stuff( x ):
  ...     print( f"hi {x}" );
  hi 2
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def doctest_skipped_inconsistent_indent():
	"""
	Do cool stuff.

	 >>> def cool_stuff( x ):
	...     print( f"hi {x}" );
	hi 2
	"""
	pass
```

```py
def doctest_skipped_partial_inconsistent_indent():
    """
    Do cool stuff.

     >>> def cool_stuff( x ):
     ...     print( x )
    ...     print( f"hi {x}" );
    hi 2
    """
    pass
```

```snapshot
--- two-spaces
def doctest_skipped_partial_inconsistent_indent():
  """
  Do cool stuff.

   >>> def cool_stuff( x ):
   ...     print( x )
  ...     print( f"hi {x}" );
  hi 2
  """
  pass

--- wide-tabs, tabs
def doctest_skipped_partial_inconsistent_indent():
	"""
	Do cool stuff.

	 >>> def cool_stuff( x ):
	 ...     print( x )
	...     print( f"hi {x}" );
	hi 2
	"""
	pass

--- format-four-spaces, width-60
def doctest_skipped_partial_inconsistent_indent():
    """
    Do cool stuff.

     >>> def cool_stuff(x):
     ...     print(x)
    ...     print( f"hi {x}" );
    hi 2
    """
    pass

--- format-two-spaces
def doctest_skipped_partial_inconsistent_indent():
  """
  Do cool stuff.

   >>> def cool_stuff(x):
   ...   print(x)
  ...     print( f"hi {x}" );
  hi 2
  """
  pass

--- format-wide-tabs
def doctest_skipped_partial_inconsistent_indent():
	"""
	Do cool stuff.

	 >>> def cool_stuff(x):
	 ...         print(x)
	...     print( f"hi {x}" );
	hi 2
	"""
	pass

--- format-tabs
def doctest_skipped_partial_inconsistent_indent():
	"""
	Do cool stuff.

	 >>> def cool_stuff(x):
	 ...     print(x)
	...     print( f"hi {x}" );
	hi 2
	"""
	pass
```

## Examples we leave alone

```py
def doctest_skipped_triple_incorrect():
    """
    Do cool stuff.

    >>> foo( x )
    ... '''tri'''cksy'''
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def doctest_skipped_triple_incorrect():
  """
  Do cool stuff.

  >>> foo( x )
  ... '''tri'''cksy'''
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def doctest_skipped_triple_incorrect():
	"""
	Do cool stuff.

	>>> foo( x )
	... '''tri'''cksy'''
	"""
	pass
```

```py
def doctest_skipped_one_line():
    ">>> foo( x )"
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def doctest_skipped_one_line():
  ">>> foo( x )"
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def doctest_skipped_one_line():
	">>> foo( x )"
	pass
```

```py
def doctest_skipped_fstring():
    f"""
    Do cool stuff.

    >>> cool_stuff( 1 )
    2
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def doctest_skipped_fstring():
  f"""
    Do cool stuff.

    >>> cool_stuff( 1 )
    2
    """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def doctest_skipped_fstring():
	f"""
    Do cool stuff.

    >>> cool_stuff( 1 )
    2
    """
	pass
```

Even when the example parses by itself, the formatted code might close the surrounding
docstring early.

```py
def doctest_invalid_skipped_with_triple_double_in_single_quote_string():
    """
    Do cool stuff.

    >>> x        =      '\"\"\"'
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def doctest_invalid_skipped_with_triple_double_in_single_quote_string():
  """
  Do cool stuff.

  >>> x        =      '\"\"\"'
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def doctest_invalid_skipped_with_triple_double_in_single_quote_string():
	"""
	Do cool stuff.

	>>> x        =      '\"\"\"'
	"""
	pass
```

## Literal blocks in reStructuredText

A line ending in `::` can introduce an indented block of Python. The block can end at the end
of the docstring.

```py
def rst_literal_simple():
    """
    Do cool stuff::

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_simple():
  """
  Do cool stuff::

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_simple():
	"""
	Do cool stuff::

	    cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_simple():
    """
    Do cool stuff::

        cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_simple():
  """
  Do cool stuff::

      cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_simple():
	"""
	Do cool stuff::

	    cool_stuff(1)

	Done.
	"""
	pass
```

```py
def rst_literal_simple_continued():
    """
    Do cool stuff::

        def cool_stuff( x ):
            print( f"hi {x}" );

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_simple_continued():
  """
  Do cool stuff::

      def cool_stuff( x ):
          print( f"hi {x}" );

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_simple_continued():
	"""
	Do cool stuff::

	    def cool_stuff( x ):
	        print( f"hi {x}" );

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_simple_continued():
    """
    Do cool stuff::

        def cool_stuff(x):
            print(f"hi {x}")

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_simple_continued():
  """
  Do cool stuff::

      def cool_stuff(x):
        print(f"hi {x}")

  Done.
  """
  pass

--- format-wide-tabs
def rst_literal_simple_continued():
	"""
	Do cool stuff::

	    def cool_stuff(x):
	            print(f"hi {x}")

	Done.
	"""
	pass

--- format-tabs
def rst_literal_simple_continued():
	"""
	Do cool stuff::

	    def cool_stuff(x):
	        print(f"hi {x}")

	Done.
	"""
	pass
```

```py
def rst_literal_second_to_last():
    """
    Do cool stuff::

        cool_stuff( 1 )
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_second_to_last():
  """
  Do cool stuff::

      cool_stuff( 1 )
  """
  pass

--- wide-tabs, tabs
def rst_literal_second_to_last():
	"""
	Do cool stuff::

	    cool_stuff( 1 )
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_second_to_last():
    """
    Do cool stuff::

        cool_stuff(1)
    """
    pass

--- format-two-spaces
def rst_literal_second_to_last():
  """
  Do cool stuff::

      cool_stuff(1)
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_second_to_last():
	"""
	Do cool stuff::

	    cool_stuff(1)
	"""
	pass
```

```py
def rst_literal_actually_last():
    """
    Do cool stuff::

        cool_stuff( 1 )"""
    pass
```

```snapshot
--- two-spaces
def rst_literal_actually_last():
  """
  Do cool stuff::

      cool_stuff( 1 )"""
  pass

--- wide-tabs, tabs
def rst_literal_actually_last():
	"""
	Do cool stuff::

	    cool_stuff( 1 )"""
	pass

--- format-four-spaces, width-60
def rst_literal_actually_last():
    """
    Do cool stuff::

        cool_stuff(1)"""
    pass

--- format-two-spaces
def rst_literal_actually_last():
  """
  Do cool stuff::

      cool_stuff(1)"""
  pass

--- format-wide-tabs, format-tabs
def rst_literal_actually_last():
	"""
	Do cool stuff::

	    cool_stuff(1)"""
	pass
```

## Blank lines around a literal block

A blank line inside the code doesn’t necessarily end the block.

```py
def rst_literal_with_blank_lines():
    """
    Do cool stuff::

        def cool_stuff( x ):
            print( f"hi {x}" );

        def other_stuff( y ):
            print(    y     )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_with_blank_lines():
  """
  Do cool stuff::

      def cool_stuff( x ):
          print( f"hi {x}" );

      def other_stuff( y ):
          print(    y     )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_with_blank_lines():
	"""
	Do cool stuff::

	    def cool_stuff( x ):
	        print( f"hi {x}" );

	    def other_stuff( y ):
	        print(    y     )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_with_blank_lines():
    """
    Do cool stuff::

        def cool_stuff(x):
            print(f"hi {x}")


        def other_stuff(y):
            print(y)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_with_blank_lines():
  """
  Do cool stuff::

      def cool_stuff(x):
        print(f"hi {x}")


      def other_stuff(y):
        print(y)

  Done.
  """
  pass

--- format-wide-tabs
def rst_literal_with_blank_lines():
	"""
	Do cool stuff::

	    def cool_stuff(x):
	            print(f"hi {x}")


	    def other_stuff(y):
	            print(y)

	Done.
	"""
	pass

--- format-tabs
def rst_literal_with_blank_lines():
	"""
	Do cool stuff::

	    def cool_stuff(x):
	        print(f"hi {x}")


	    def other_stuff(y):
	        print(y)

	Done.
	"""
	pass
```

```py
def rst_literal_extra_blanks():
    """
    Do cool stuff::



        cool_stuff( 1 )



    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_extra_blanks():
  """
  Do cool stuff::



      cool_stuff( 1 )



  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_extra_blanks():
	"""
	Do cool stuff::



	    cool_stuff( 1 )



	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_extra_blanks():
    """
    Do cool stuff::



        cool_stuff(1)



    Done.
    """
    pass

--- format-two-spaces
def rst_literal_extra_blanks():
  """
  Do cool stuff::



      cool_stuff(1)



  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_extra_blanks():
	"""
	Do cool stuff::



	    cool_stuff(1)



	Done.
	"""
	pass
```

```py
def rst_literal_extra_blanks_at_end():
    """
    Do cool stuff::


        cool_stuff( 1 )



    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_extra_blanks_at_end():
  """
  Do cool stuff::


      cool_stuff( 1 )



  """
  pass

--- wide-tabs, tabs
def rst_literal_extra_blanks_at_end():
	"""
	Do cool stuff::


	    cool_stuff( 1 )



	"""
	pass

--- format-four-spaces, width-60
def rst_literal_extra_blanks_at_end():
    """
    Do cool stuff::


        cool_stuff(1)



    """
    pass

--- format-two-spaces
def rst_literal_extra_blanks_at_end():
  """
  Do cool stuff::


      cool_stuff(1)



  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_extra_blanks_at_end():
	"""
	Do cool stuff::


	    cool_stuff(1)



	"""
	pass
```

```py
def rst_literal_extra_blanks_in_snippet():
    """
    Do cool stuff::

        cool_stuff( 1 )


        cool_stuff( 2 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_extra_blanks_in_snippet():
  """
  Do cool stuff::

      cool_stuff( 1 )


      cool_stuff( 2 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_extra_blanks_in_snippet():
	"""
	Do cool stuff::

	    cool_stuff( 1 )


	    cool_stuff( 2 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_extra_blanks_in_snippet():
    """
    Do cool stuff::

        cool_stuff(1)


        cool_stuff(2)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_extra_blanks_in_snippet():
  """
  Do cool stuff::

      cool_stuff(1)


      cool_stuff(2)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_extra_blanks_in_snippet():
	"""
	Do cool stuff::

	    cool_stuff(1)


	    cool_stuff(2)

	Done.
	"""
	pass
```

## Indentation of a literal block

The code has to be indented further than the line with the `::`.

```py
def rst_literal_subsequent_line_not_indented():
    """
    Do cool stuff::

     if True:
        cool_stuff( '''
     hiya''' )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_subsequent_line_not_indented():
  """
  Do cool stuff::

   if True:
      cool_stuff( '''
   hiya''' )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_subsequent_line_not_indented():
	"""
	Do cool stuff::

	 if True:
	    cool_stuff( '''
	 hiya''' )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_subsequent_line_not_indented():
    """
    Do cool stuff::

     if True:
         cool_stuff('''
     hiya''')

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_subsequent_line_not_indented():
  """
  Do cool stuff::

   if True:
     cool_stuff('''
   hiya''')

  Done.
  """
  pass

--- format-wide-tabs
def rst_literal_subsequent_line_not_indented():
	"""
	Do cool stuff::

	 if True:
	         cool_stuff('''
	 hiya''')

	Done.
	"""
	pass

--- format-tabs
def rst_literal_subsequent_line_not_indented():
	"""
	Do cool stuff::

	 if True:
	     cool_stuff('''
	 hiya''')

	Done.
	"""
	pass
```

## Tabs in literal blocks

We use eight-column tab stops to measure the indentation in the docstring, even if we use a
different width to format the function.

```py
def rst_literal_first_line_indent_uses_tabs_4spaces():
    """
    Do cool stuff::

	cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- four-spaces
def rst_literal_first_line_indent_uses_tabs_4spaces():
    """
    Do cool stuff::

        cool_stuff( 1 )

    Done.
    """
    pass

--- two-spaces
def rst_literal_first_line_indent_uses_tabs_4spaces():
  """
  Do cool stuff::

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_first_line_indent_uses_tabs_4spaces():
	"""
	Do cool stuff::

	    cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_first_line_indent_uses_tabs_4spaces():
    """
    Do cool stuff::

        cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_first_line_indent_uses_tabs_4spaces():
  """
  Do cool stuff::

      cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_first_line_indent_uses_tabs_4spaces():
	"""
	Do cool stuff::

	    cool_stuff(1)

	Done.
	"""
	pass
```

```py
def rst_literal_first_line_indent_uses_tabs_4spaces_multiple():
    """
    Do cool stuff::

	cool_stuff( 1 )
	cool_stuff( 2 )

    Done.
    """
    pass
```

```snapshot
--- four-spaces
def rst_literal_first_line_indent_uses_tabs_4spaces_multiple():
    """
    Do cool stuff::

        cool_stuff( 1 )
        cool_stuff( 2 )

    Done.
    """
    pass

--- two-spaces
def rst_literal_first_line_indent_uses_tabs_4spaces_multiple():
  """
  Do cool stuff::

      cool_stuff( 1 )
      cool_stuff( 2 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_first_line_indent_uses_tabs_4spaces_multiple():
	"""
	Do cool stuff::

	    cool_stuff( 1 )
	    cool_stuff( 2 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_first_line_indent_uses_tabs_4spaces_multiple():
    """
    Do cool stuff::

        cool_stuff(1)
        cool_stuff(2)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_first_line_indent_uses_tabs_4spaces_multiple():
  """
  Do cool stuff::

      cool_stuff(1)
      cool_stuff(2)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_first_line_indent_uses_tabs_4spaces_multiple():
	"""
	Do cool stuff::

	    cool_stuff(1)
	    cool_stuff(2)

	Done.
	"""
	pass
```

```py
def rst_literal_first_line_indent_uses_tabs_8spaces():
        """
        Do cool stuff::

	 cool_stuff( 1 )

        Done.
        """
        pass
```

```snapshot
--- four-spaces
def rst_literal_first_line_indent_uses_tabs_8spaces():
    """
    Do cool stuff::

     cool_stuff( 1 )

    Done.
    """
    pass

--- two-spaces
def rst_literal_first_line_indent_uses_tabs_8spaces():
  """
  Do cool stuff::

   cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_first_line_indent_uses_tabs_8spaces():
	"""
	Do cool stuff::

	 cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_first_line_indent_uses_tabs_8spaces():
    """
    Do cool stuff::

     cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_first_line_indent_uses_tabs_8spaces():
  """
  Do cool stuff::

   cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_first_line_indent_uses_tabs_8spaces():
	"""
	Do cool stuff::

	 cool_stuff(1)

	Done.
	"""
	pass
```

```py
def rst_literal_first_line_indent_uses_tabs_8spaces_multiple():
        """
        Do cool stuff::

	 cool_stuff( 1 )
	 cool_stuff( 2 )

        Done.
        """
        pass
```

```snapshot
--- four-spaces
def rst_literal_first_line_indent_uses_tabs_8spaces_multiple():
    """
    Do cool stuff::

     cool_stuff( 1 )
     cool_stuff( 2 )

    Done.
    """
    pass

--- two-spaces
def rst_literal_first_line_indent_uses_tabs_8spaces_multiple():
  """
  Do cool stuff::

   cool_stuff( 1 )
   cool_stuff( 2 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_first_line_indent_uses_tabs_8spaces_multiple():
	"""
	Do cool stuff::

	 cool_stuff( 1 )
	 cool_stuff( 2 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_first_line_indent_uses_tabs_8spaces_multiple():
    """
    Do cool stuff::

     cool_stuff(1)
     cool_stuff(2)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_first_line_indent_uses_tabs_8spaces_multiple():
  """
  Do cool stuff::

   cool_stuff(1)
   cool_stuff(2)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_first_line_indent_uses_tabs_8spaces_multiple():
	"""
	Do cool stuff::

	 cool_stuff(1)
	 cool_stuff(2)

	Done.
	"""
	pass
```

```py
def rst_literal_first_line_tab_second_line_spaces():
    """
    Do cool stuff::

	cool_stuff( 1 )
        cool_stuff( 2 )

    Done.
    """
    pass
```

```snapshot
--- four-spaces
def rst_literal_first_line_tab_second_line_spaces():
    """
    Do cool stuff::

        cool_stuff( 1 )
        cool_stuff( 2 )

    Done.
    """
    pass

--- two-spaces
def rst_literal_first_line_tab_second_line_spaces():
  """
  Do cool stuff::

      cool_stuff( 1 )
      cool_stuff( 2 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_first_line_tab_second_line_spaces():
	"""
	Do cool stuff::

	    cool_stuff( 1 )
	    cool_stuff( 2 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_first_line_tab_second_line_spaces():
    """
    Do cool stuff::

        cool_stuff(1)
        cool_stuff(2)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_first_line_tab_second_line_spaces():
  """
  Do cool stuff::

      cool_stuff(1)
      cool_stuff(2)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_first_line_tab_second_line_spaces():
	"""
	Do cool stuff::

	    cool_stuff(1)
	    cool_stuff(2)

	Done.
	"""
	pass
```

```py
def rst_literal_odd_indentation():
    """
    Do cool stuff::

	cool_stuff( 1 )
     cool_stuff( 2 )

    Done.
    """
    pass
```

```snapshot
--- four-spaces
def rst_literal_odd_indentation():
    """
    Do cool stuff::

        cool_stuff( 1 )
     cool_stuff( 2 )

    Done.
    """
    pass

--- two-spaces
def rst_literal_odd_indentation():
  """
  Do cool stuff::

      cool_stuff( 1 )
   cool_stuff( 2 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_odd_indentation():
	"""
	Do cool stuff::

	    cool_stuff( 1 )
	 cool_stuff( 2 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_odd_indentation():
    """
    Do cool stuff::

     cool_stuff(1)
     cool_stuff(2)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_odd_indentation():
  """
  Do cool stuff::

   cool_stuff(1)
   cool_stuff(2)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_odd_indentation():
	"""
	Do cool stuff::

	 cool_stuff(1)
	 cool_stuff(2)

	Done.
	"""
	pass
```

## A standalone `::`

```py
def rst_literal_lone_colon():
    """
    Do cool stuff.

    ::

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_literal_lone_colon():
  """
  Do cool stuff.

  ::

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_literal_lone_colon():
	"""
	Do cool stuff.

	::

	    cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_literal_lone_colon():
    """
    Do cool stuff.

    ::

        cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_literal_lone_colon():
  """
  Do cool stuff.

  ::

      cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_literal_lone_colon():
	"""
	Do cool stuff.

	::

	    cool_stuff(1)

	Done.
	"""
	pass
```

## Code directives

Both `code-block` and `sourcecode` can introduce a Python example. Directive options are
separate from the code.

```py
def rst_directive_simple():
    """
    .. code-block:: python

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_directive_simple():
  """
  .. code-block:: python

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_directive_simple():
	"""
	.. code-block:: python

	    cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_directive_simple():
    """
    .. code-block:: python

        cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_directive_simple():
  """
  .. code-block:: python

      cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_directive_simple():
	"""
	.. code-block:: python

	    cool_stuff(1)

	Done.
	"""
	pass
```

```py
def rst_directive_case_insensitive():
    """
    .. cOdE-bLoCk:: python

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_directive_case_insensitive():
  """
  .. cOdE-bLoCk:: python

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_directive_case_insensitive():
	"""
	.. cOdE-bLoCk:: python

	    cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_directive_case_insensitive():
    """
    .. cOdE-bLoCk:: python

        cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_directive_case_insensitive():
  """
  .. cOdE-bLoCk:: python

      cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_directive_case_insensitive():
	"""
	.. cOdE-bLoCk:: python

	    cool_stuff(1)

	Done.
	"""
	pass
```

```py
def rst_directive_sourcecode():
    """
    .. sourcecode:: python

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_directive_sourcecode():
  """
  .. sourcecode:: python

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_directive_sourcecode():
	"""
	.. sourcecode:: python

	    cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_directive_sourcecode():
    """
    .. sourcecode:: python

        cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_directive_sourcecode():
  """
  .. sourcecode:: python

      cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_directive_sourcecode():
	"""
	.. sourcecode:: python

	    cool_stuff(1)

	Done.
	"""
	pass
```

```py
def rst_directive_options():
    """
    .. code-block:: python
        :linenos:
        :emphasize-lines: 2,3
        :name: blah blah

        cool_stuff( 1 )
        cool_stuff( 2 )
        cool_stuff( 3 )
        cool_stuff( 4 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_directive_options():
  """
  .. code-block:: python
      :linenos:
      :emphasize-lines: 2,3
      :name: blah blah

      cool_stuff( 1 )
      cool_stuff( 2 )
      cool_stuff( 3 )
      cool_stuff( 4 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_directive_options():
	"""
	.. code-block:: python
	    :linenos:
	    :emphasize-lines: 2,3
	    :name: blah blah

	    cool_stuff( 1 )
	    cool_stuff( 2 )
	    cool_stuff( 3 )
	    cool_stuff( 4 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_directive_options():
    """
    .. code-block:: python
        :linenos:
        :emphasize-lines: 2,3
        :name: blah blah

        cool_stuff(1)
        cool_stuff(2)
        cool_stuff(3)
        cool_stuff(4)

    Done.
    """
    pass

--- format-two-spaces
def rst_directive_options():
  """
  .. code-block:: python
      :linenos:
      :emphasize-lines: 2,3
      :name: blah blah

      cool_stuff(1)
      cool_stuff(2)
      cool_stuff(3)
      cool_stuff(4)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_directive_options():
	"""
	.. code-block:: python
	    :linenos:
	    :emphasize-lines: 2,3
	    :name: blah blah

	    cool_stuff(1)
	    cool_stuff(2)
	    cool_stuff(3)
	    cool_stuff(4)

	Done.
	"""
	pass
```

## Console examples

We don’t treat `pycon` as a block of Python source. We can still recognize the doctest inside
it.

```py
def rst_directive_doctest():
    """
    .. code-block:: pycon

        >>> cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def rst_directive_doctest():
  """
  .. code-block:: pycon

      >>> cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs
def rst_directive_doctest():
	"""
	.. code-block:: pycon

	    >>> cool_stuff( 1 )

	Done.
	"""
	pass

--- format-four-spaces, width-60
def rst_directive_doctest():
    """
    .. code-block:: pycon

        >>> cool_stuff(1)

    Done.
    """
    pass

--- format-two-spaces
def rst_directive_doctest():
  """
  .. code-block:: pycon

      >>> cool_stuff(1)

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def rst_directive_doctest():
	"""
	.. code-block:: pycon

	    >>> cool_stuff(1)

	Done.
	"""
	pass
```

## Insufficient indentation

An unindented first line prevents a literal block from starting. A later line that dedents
without a preceding blank line can invalidate the block too.

```py
def rst_literal_skipped_first_line_not_indented():
    """
    Do cool stuff::

    cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_literal_skipped_first_line_not_indented():
  """
  Do cool stuff::

  cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_first_line_not_indented():
	"""
	Do cool stuff::

	cool_stuff( 1 )

	Done.
	"""
	pass
```

```py
def rst_literal_skipped_first_line_not_indented_then_indented():
    """
    Do cool stuff::

    cool_stuff( 1 )
      cool_stuff( 2 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_literal_skipped_first_line_not_indented_then_indented():
  """
  Do cool stuff::

  cool_stuff( 1 )
    cool_stuff( 2 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_first_line_not_indented_then_indented():
	"""
	Do cool stuff::

	cool_stuff( 1 )
	  cool_stuff( 2 )

	Done.
	"""
	pass
```

```py
def rst_literal_skipped_first_line_not_indented_tab():
        """
        Do cool stuff::

	cool_stuff( 1 )

        Done.
        """
        pass
```

```snapshot
--- four-spaces, format-four-spaces, width-60
def rst_literal_skipped_first_line_not_indented_tab():
    """
    Do cool stuff::

    cool_stuff( 1 )

    Done.
    """
    pass

--- two-spaces, format-two-spaces
def rst_literal_skipped_first_line_not_indented_tab():
  """
  Do cool stuff::

  cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_first_line_not_indented_tab():
	"""
	Do cool stuff::

	cool_stuff( 1 )

	Done.
	"""
	pass
```

```py
def rst_literal_skipped_first_line_not_indented_tab_multiple():
        """
        Do cool stuff::

	cool_stuff( 1 )
	cool_stuff( 2 )

        Done.
        """
        pass
```

```snapshot
--- four-spaces, format-four-spaces, width-60
def rst_literal_skipped_first_line_not_indented_tab_multiple():
    """
    Do cool stuff::

    cool_stuff( 1 )
    cool_stuff( 2 )

    Done.
    """
    pass

--- two-spaces, format-two-spaces
def rst_literal_skipped_first_line_not_indented_tab_multiple():
  """
  Do cool stuff::

  cool_stuff( 1 )
  cool_stuff( 2 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_first_line_not_indented_tab_multiple():
	"""
	Do cool stuff::

	cool_stuff( 1 )
	cool_stuff( 2 )

	Done.
	"""
	pass
```

```py
def rst_literal_skipped_subsequent_line_not_indented():
    """
    Do cool stuff::

     if True:
        cool_stuff( '''
    hiya''' )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_literal_skipped_subsequent_line_not_indented():
  """
  Do cool stuff::

   if True:
      cool_stuff( '''
  hiya''' )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_subsequent_line_not_indented():
	"""
	Do cool stuff::

	 if True:
	    cool_stuff( '''
	hiya''' )

	Done.
	"""
	pass
```

## Directives without a language

We exclude lines starting with `.. ` from the literal block rule. A `code-block` directive
needs a Python language tag.

```py
def rst_literal_skipped_not_directive():
    """
    .. code-block::

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_literal_skipped_not_directive():
  """
  .. code-block::

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_not_directive():
	"""
	.. code-block::

	    cool_stuff( 1 )

	Done.
	"""
	pass
```

```py
def rst_literal_skipped_possible_false_negative():
    """
    This is a test.
    .. This is a test::

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_literal_skipped_possible_false_negative():
  """
  This is a test.
  .. This is a test::

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_possible_false_negative():
	"""
	This is a test.
	.. This is a test::

	    cool_stuff( 1 )

	Done.
	"""
	pass
```

## Markup inside a literal block

A doctest prompt or a Markdown fence inside a literal block makes the example invalid Python.

```py
def rst_literal_skipped_doctest():
    """
    Do cool stuff::

        >>> cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_literal_skipped_doctest():
  """
  Do cool stuff::

      >>> cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_doctest():
	"""
	Do cool stuff::

	    >>> cool_stuff( 1 )

	Done.
	"""
	pass
```

````py
def rst_literal_skipped_markdown():
    """
    Do cool stuff::

        ```py
        cool_stuff( 1 )
        ```

    Done.
    """
    pass
````

```snapshot
--- two-spaces, format-two-spaces
def rst_literal_skipped_markdown():
  """
  Do cool stuff::

      ```py
      cool_stuff( 1 )
      ```

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_literal_skipped_markdown():
	"""
	Do cool stuff::

	    ```py
	    cool_stuff( 1 )
	    ```

	Done.
	"""
	pass
```

## Directives we skip

```py
def rst_directive_skipped_not_indented():
    """
    .. code-block:: python

    cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_directive_skipped_not_indented():
  """
  .. code-block:: python

  cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_directive_skipped_not_indented():
	"""
	.. code-block:: python

	cool_stuff( 1 )

	Done.
	"""
	pass
```

```py
def rst_directive_skipped_wrong_language():
    """
    .. code-block:: rust

        cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_directive_skipped_wrong_language():
  """
  .. code-block:: rust

      cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_directive_skipped_wrong_language():
	"""
	.. code-block:: rust

	    cool_stuff( 1 )

	Done.
	"""
	pass
```

```py
def rst_directive_skipped_doctest():
    """
    .. code-block:: python

        >>> cool_stuff( 1 )

    Done.
    """
    pass
```

```snapshot
--- two-spaces, format-two-spaces
def rst_directive_skipped_doctest():
  """
  .. code-block:: python

      >>> cool_stuff( 1 )

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def rst_directive_skipped_doctest():
	"""
	.. code-block:: python

	    >>> cool_stuff( 1 )

	Done.
	"""
	pass
```

## Fenced code blocks in Markdown

We recognize both backticks and tildes. If the fence has no language tag, we try parsing the
example as Python.

````py
def markdown_simple():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_simple():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_simple():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_simple():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_simple():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_simple():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	```

	Done.
	"""
	pass
````

````py
def markdown_simple_continued():
    """
    Do cool stuff.

    ```python
    def cool_stuff( x ):
        print( f"hi {x}" );
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_simple_continued():
  """
  Do cool stuff.

  ```python
  def cool_stuff( x ):
      print( f"hi {x}" );
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_simple_continued():
	"""
	Do cool stuff.

	```python
	def cool_stuff( x ):
	    print( f"hi {x}" );
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_simple_continued():
    """
    Do cool stuff.

    ```python
    def cool_stuff(x):
        print(f"hi {x}")
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_simple_continued():
  """
  Do cool stuff.

  ```python
  def cool_stuff(x):
    print(f"hi {x}")
  ```

  Done.
  """
  pass

--- format-wide-tabs
def markdown_simple_continued():
	"""
	Do cool stuff.

	```python
	def cool_stuff(x):
	        print(f"hi {x}")
	```

	Done.
	"""
	pass

--- format-tabs
def markdown_simple_continued():
	"""
	Do cool stuff.

	```python
	def cool_stuff(x):
	    print(f"hi {x}")
	```

	Done.
	"""
	pass
````

````py
def markdown_unlabeled():
    """
    Do cool stuff.

    ```
    cool_stuff( 1 )
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_unlabeled():
  """
  Do cool stuff.

  ```
  cool_stuff( 1 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_unlabeled():
	"""
	Do cool stuff.

	```
	cool_stuff( 1 )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_unlabeled():
    """
    Do cool stuff.

    ```
    cool_stuff(1)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_unlabeled():
  """
  Do cool stuff.

  ```
  cool_stuff(1)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_unlabeled():
	"""
	Do cool stuff.

	```
	cool_stuff(1)
	```

	Done.
	"""
	pass
````

```py
def markdown_tildes():
    """
    Do cool stuff.

    ~~~py
    cool_stuff( 1 )
    ~~~

    Done.
    """
    pass
```

```snapshot
--- two-spaces
def markdown_tildes():
  """
  Do cool stuff.

  ~~~py
  cool_stuff( 1 )
  ~~~

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_tildes():
	"""
	Do cool stuff.

	~~~py
	cool_stuff( 1 )
	~~~

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_tildes():
    """
    Do cool stuff.

    ~~~py
    cool_stuff(1)
    ~~~

    Done.
    """
    pass

--- format-two-spaces
def markdown_tildes():
  """
  Do cool stuff.

  ~~~py
  cool_stuff(1)
  ~~~

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_tildes():
	"""
	Do cool stuff.

	~~~py
	cool_stuff(1)
	~~~

	Done.
	"""
	pass
```

## Closing a fenced block

The closing fence must use the same character at least as many times as the opening fence.
Text after the fence can prevent it from closing the block.

```````py
def markdown_longer_closing_fence():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )
    ``````

    Done.
    """
    pass
```````

```````snapshot
--- two-spaces
def markdown_longer_closing_fence():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )
  ``````

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_longer_closing_fence():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )
	``````

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_longer_closing_fence():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    ``````

    Done.
    """
    pass

--- format-two-spaces
def markdown_longer_closing_fence():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  ``````

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_longer_closing_fence():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	``````

	Done.
	"""
	pass
```````

````py
def markdown_longer_closing_fence():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )
    '''
    ```invalid
    '''
    cool_stuff( 2 )
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_longer_closing_fence():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )
  '''
  ```invalid
  '''
  cool_stuff( 2 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_longer_closing_fence():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )
	'''
	```invalid
	'''
	cool_stuff( 2 )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_longer_closing_fence():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    '''
    ```invalid
    '''
    cool_stuff(2)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_longer_closing_fence():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  '''
  ```invalid
  '''
  cool_stuff(2)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_longer_closing_fence():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	'''
	```invalid
	'''
	cool_stuff(2)
	```

	Done.
	"""
	pass
````

```````py
def markdown_nested_fences():
    """
    Do cool stuff.

    ``````
    do_something( '''
    ```
    did i trick you?
    ```
    ''' )
    ``````

    Done.
    """
    pass
```````

```````snapshot
--- two-spaces
def markdown_nested_fences():
  """
  Do cool stuff.

  ``````
  do_something( '''
  ```
  did i trick you?
  ```
  ''' )
  ``````

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_nested_fences():
	"""
	Do cool stuff.

	``````
	do_something( '''
	```
	did i trick you?
	```
	''' )
	``````

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_nested_fences():
    """
    Do cool stuff.

    ``````
    do_something('''
    ```
    did i trick you?
    ```
    ''')
    ``````

    Done.
    """
    pass

--- format-two-spaces
def markdown_nested_fences():
  """
  Do cool stuff.

  ``````
  do_something('''
  ```
  did i trick you?
  ```
  ''')
  ``````

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_nested_fences():
	"""
	Do cool stuff.

	``````
	do_something('''
	```
	did i trick you?
	```
	''')
	``````

	Done.
	"""
	pass
```````

## Fences at the end of a docstring

````py
def markdown_unclosed_empty_lines():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )



    """
    pass
````

```snapshot
--- two-spaces
def markdown_unclosed_empty_lines():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )



  """
  pass

--- wide-tabs, tabs
def markdown_unclosed_empty_lines():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )



	"""
	pass

--- format-four-spaces, width-60
def markdown_unclosed_empty_lines():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)"""
    pass

--- format-two-spaces
def markdown_unclosed_empty_lines():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)"""
  pass

--- format-wide-tabs, format-tabs
def markdown_unclosed_empty_lines():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)"""
	pass
```

````py
def markdown_second_to_last():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )
    ```
    """
    pass
````

````snapshot
--- two-spaces
def markdown_second_to_last():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )
  ```
  """
  pass

--- wide-tabs, tabs
def markdown_second_to_last():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )
	```
	"""
	pass

--- format-four-spaces, width-60
def markdown_second_to_last():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    ```
    """
    pass

--- format-two-spaces
def markdown_second_to_last():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  ```
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_second_to_last():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	```
	"""
	pass
````

````py
def markdown_second_to_last():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )
    """
    pass
````

```snapshot
--- two-spaces
def markdown_second_to_last():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )
  """
  pass

--- wide-tabs, tabs
def markdown_second_to_last():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )
	"""
	pass

--- format-four-spaces, width-60
def markdown_second_to_last():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)"""
    pass

--- format-two-spaces
def markdown_second_to_last():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)"""
  pass

--- format-wide-tabs, format-tabs
def markdown_second_to_last():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)"""
	pass
```

````py
def markdown_actually_last():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )
    ```"""
    pass
````

```snapshot
--- two-spaces
def markdown_actually_last():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )
  ```"""
  pass

--- wide-tabs, tabs
def markdown_actually_last():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )
	```"""
	pass

--- format-four-spaces, width-60
def markdown_actually_last():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    ```"""
    pass

--- format-two-spaces
def markdown_actually_last():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  ```"""
  pass

--- format-wide-tabs, format-tabs
def markdown_actually_last():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	```"""
	pass
```

````py
def markdown_unclosed_actually_last():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )"""
    pass
````

```snapshot
--- two-spaces
def markdown_unclosed_actually_last():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )"""
  pass

--- wide-tabs, tabs
def markdown_unclosed_actually_last():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )"""
	pass

--- format-four-spaces, width-60
def markdown_unclosed_actually_last():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)"""
    pass

--- format-two-spaces
def markdown_unclosed_actually_last():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)"""
  pass

--- format-wide-tabs, format-tabs
def markdown_unclosed_actually_last():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)"""
	pass
```

## Multiple definitions in one block

````py
def markdown_with_blank_lines():
    """
    Do cool stuff.

    ```py
    def cool_stuff( x ):
        print( f"hi {x}" );

    def other_stuff( y ):
        print(    y     )
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_with_blank_lines():
  """
  Do cool stuff.

  ```py
  def cool_stuff( x ):
      print( f"hi {x}" );

  def other_stuff( y ):
      print(    y     )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_with_blank_lines():
	"""
	Do cool stuff.

	```py
	def cool_stuff( x ):
	    print( f"hi {x}" );

	def other_stuff( y ):
	    print(    y     )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_with_blank_lines():
    """
    Do cool stuff.

    ```py
    def cool_stuff(x):
        print(f"hi {x}")


    def other_stuff(y):
        print(y)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_with_blank_lines():
  """
  Do cool stuff.

  ```py
  def cool_stuff(x):
    print(f"hi {x}")


  def other_stuff(y):
    print(y)
  ```

  Done.
  """
  pass

--- format-wide-tabs
def markdown_with_blank_lines():
	"""
	Do cool stuff.

	```py
	def cool_stuff(x):
	        print(f"hi {x}")


	def other_stuff(y):
	        print(y)
	```

	Done.
	"""
	pass

--- format-tabs
def markdown_with_blank_lines():
	"""
	Do cool stuff.

	```py
	def cool_stuff(x):
	    print(f"hi {x}")


	def other_stuff(y):
	    print(y)
	```

	Done.
	"""
	pass
````

## Indentation of fenced code

The indentation of the code inside the fence can differ from the indentation of the
surrounding docstring.

````py
def markdown_first_line_indent_uses_tabs_4spaces():
    """
    Do cool stuff.

    ```py
	cool_stuff( 1 )
    ```

    Done.
    """
    pass
````

````snapshot
--- four-spaces
def markdown_first_line_indent_uses_tabs_4spaces():
    """
    Do cool stuff.

    ```py
        cool_stuff( 1 )
    ```

    Done.
    """
    pass

--- two-spaces
def markdown_first_line_indent_uses_tabs_4spaces():
  """
  Do cool stuff.

  ```py
      cool_stuff( 1 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_first_line_indent_uses_tabs_4spaces():
	"""
	Do cool stuff.

	```py
	    cool_stuff( 1 )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_first_line_indent_uses_tabs_4spaces():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_first_line_indent_uses_tabs_4spaces():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_first_line_indent_uses_tabs_4spaces():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	```

	Done.
	"""
	pass
````

````py
def markdown_first_line_indent_uses_tabs_4spaces_multiple():
    """
    Do cool stuff.

    ```py
	cool_stuff( 1 )
	cool_stuff( 2 )
    ```

    Done.
    """
    pass
````

````snapshot
--- four-spaces
def markdown_first_line_indent_uses_tabs_4spaces_multiple():
    """
    Do cool stuff.

    ```py
        cool_stuff( 1 )
        cool_stuff( 2 )
    ```

    Done.
    """
    pass

--- two-spaces
def markdown_first_line_indent_uses_tabs_4spaces_multiple():
  """
  Do cool stuff.

  ```py
      cool_stuff( 1 )
      cool_stuff( 2 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_first_line_indent_uses_tabs_4spaces_multiple():
	"""
	Do cool stuff.

	```py
	    cool_stuff( 1 )
	    cool_stuff( 2 )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_first_line_indent_uses_tabs_4spaces_multiple():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    cool_stuff(2)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_first_line_indent_uses_tabs_4spaces_multiple():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  cool_stuff(2)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_first_line_indent_uses_tabs_4spaces_multiple():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	cool_stuff(2)
	```

	Done.
	"""
	pass
````

````py
def markdown_first_line_indent_uses_tabs_8spaces():
        """
        Do cool stuff.

	 ```py
	 cool_stuff( 1 )
	 ```

        Done.
        """
        pass
````

````snapshot
--- four-spaces
def markdown_first_line_indent_uses_tabs_8spaces():
    """
    Do cool stuff.

     ```py
     cool_stuff( 1 )
     ```

    Done.
    """
    pass

--- two-spaces
def markdown_first_line_indent_uses_tabs_8spaces():
  """
  Do cool stuff.

   ```py
   cool_stuff( 1 )
   ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_first_line_indent_uses_tabs_8spaces():
	"""
	Do cool stuff.

	 ```py
	 cool_stuff( 1 )
	 ```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_first_line_indent_uses_tabs_8spaces():
    """
    Do cool stuff.

     ```py
     cool_stuff(1)
     ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_first_line_indent_uses_tabs_8spaces():
  """
  Do cool stuff.

   ```py
   cool_stuff(1)
   ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_first_line_indent_uses_tabs_8spaces():
	"""
	Do cool stuff.

	 ```py
	 cool_stuff(1)
	 ```

	Done.
	"""
	pass
````

````py
def markdown_first_line_indent_uses_tabs_8spaces_multiple():
        """
        Do cool stuff.

	 ```py
	 cool_stuff( 1 )
	 cool_stuff( 2 )
	 ```

        Done.
        """
        pass
````

````snapshot
--- four-spaces
def markdown_first_line_indent_uses_tabs_8spaces_multiple():
    """
    Do cool stuff.

     ```py
     cool_stuff( 1 )
     cool_stuff( 2 )
     ```

    Done.
    """
    pass

--- two-spaces
def markdown_first_line_indent_uses_tabs_8spaces_multiple():
  """
  Do cool stuff.

   ```py
   cool_stuff( 1 )
   cool_stuff( 2 )
   ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_first_line_indent_uses_tabs_8spaces_multiple():
	"""
	Do cool stuff.

	 ```py
	 cool_stuff( 1 )
	 cool_stuff( 2 )
	 ```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_first_line_indent_uses_tabs_8spaces_multiple():
    """
    Do cool stuff.

     ```py
     cool_stuff(1)
     cool_stuff(2)
     ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_first_line_indent_uses_tabs_8spaces_multiple():
  """
  Do cool stuff.

   ```py
   cool_stuff(1)
   cool_stuff(2)
   ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_first_line_indent_uses_tabs_8spaces_multiple():
	"""
	Do cool stuff.

	 ```py
	 cool_stuff(1)
	 cool_stuff(2)
	 ```

	Done.
	"""
	pass
````

````py
def markdown_first_line_tab_second_line_spaces():
    """
    Do cool stuff.

	```py
	cool_stuff( 1 )
        cool_stuff( 2 )
	```

    Done.
    """
    pass
````

```snapshot
--- four-spaces
def markdown_first_line_tab_second_line_spaces():
    """
    Do cool stuff.

        ```py
        cool_stuff( 1 )
        cool_stuff( 2 )
        ```

    Done.
    """
    pass

--- two-spaces
def markdown_first_line_tab_second_line_spaces():
  """
  Do cool stuff.

      ```py
      cool_stuff( 1 )
      cool_stuff( 2 )
      ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_first_line_tab_second_line_spaces():
	"""
	Do cool stuff.

	    ```py
	    cool_stuff( 1 )
	    cool_stuff( 2 )
	    ```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_first_line_tab_second_line_spaces():
    """
    Do cool stuff.

        ```py
        cool_stuff(1)
        cool_stuff(2)
        ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_first_line_tab_second_line_spaces():
  """
  Do cool stuff.

      ```py
      cool_stuff(1)
      cool_stuff(2)
      ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_first_line_tab_second_line_spaces():
	"""
	Do cool stuff.

	    ```py
	    cool_stuff(1)
	    cool_stuff(2)
	    ```

	Done.
	"""
	pass
```

````py
def markdown_odd_indentation():
    """
    Do cool stuff.

	```py
	cool_stuff( 1 )
        cool_stuff( 2 )
	```

    Done.
    """
    pass
````

```snapshot
--- four-spaces
def markdown_odd_indentation():
    """
    Do cool stuff.

        ```py
        cool_stuff( 1 )
        cool_stuff( 2 )
        ```

    Done.
    """
    pass

--- two-spaces
def markdown_odd_indentation():
  """
  Do cool stuff.

      ```py
      cool_stuff( 1 )
      cool_stuff( 2 )
      ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_odd_indentation():
	"""
	Do cool stuff.

	    ```py
	    cool_stuff( 1 )
	    cool_stuff( 2 )
	    ```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_odd_indentation():
    """
    Do cool stuff.

        ```py
        cool_stuff(1)
        cool_stuff(2)
        ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_odd_indentation():
  """
  Do cool stuff.

      ```py
      cool_stuff(1)
      cool_stuff(2)
      ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_odd_indentation():
	"""
	Do cool stuff.

	    ```py
	    cool_stuff(1)
	    cool_stuff(2)
	    ```

	Done.
	"""
	pass
```

## Blank lines inside a fence

Formatting the example can remove leading and trailing blank lines.

````py
def markdown_extra_blanks():
    """
    Do cool stuff.

    ```py


    cool_stuff( 1 )


    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_extra_blanks():
  """
  Do cool stuff.

  ```py


  cool_stuff( 1 )


  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_extra_blanks():
	"""
	Do cool stuff.

	```py


	cool_stuff( 1 )


	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_extra_blanks():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_extra_blanks():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_extra_blanks():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)
	```

	Done.
	"""
	pass
````

````py
def markdown_extra_blanks_in_snippet():
    """
    Do cool stuff.

    ```py

    cool_stuff( 1 )


    cool_stuff( 2 )
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_extra_blanks_in_snippet():
  """
  Do cool stuff.

  ```py

  cool_stuff( 1 )


  cool_stuff( 2 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_extra_blanks_in_snippet():
	"""
	Do cool stuff.

	```py

	cool_stuff( 1 )


	cool_stuff( 2 )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_extra_blanks_in_snippet():
    """
    Do cool stuff.

    ```py
    cool_stuff(1)


    cool_stuff(2)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_extra_blanks_in_snippet():
  """
  Do cool stuff.

  ```py
  cool_stuff(1)


  cool_stuff(2)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_extra_blanks_in_snippet():
	"""
	Do cool stuff.

	```py
	cool_stuff(1)


	cool_stuff(2)
	```

	Done.
	"""
	pass
````

## Indented closing fences

The closing fence can be indented further than the opening fence.

````py
def markdown_weird_closing():
    """
  Code block with weirdly placed closing fences.

    ```python
    cool_stuff( 1 )

         ```
      # The above fences look like it shouldn't close the block, but we
      # allow it to. The fences below re-open a block (until the end of
      # the docstring), but it's invalid Python and thus doesn't get
      # reformatted.
        a = 10
    ```

    Now the code block is closed
    """
    pass
````

```snapshot
--- four-spaces
def markdown_weird_closing():
    """
    Code block with weirdly placed closing fences.

      ```python
      cool_stuff( 1 )

           ```
        # The above fences look like it shouldn't close the block, but we
        # allow it to. The fences below re-open a block (until the end of
        # the docstring), but it's invalid Python and thus doesn't get
        # reformatted.
          a = 10
      ```

      Now the code block is closed
    """
    pass

--- two-spaces
def markdown_weird_closing():
  """
  Code block with weirdly placed closing fences.

    ```python
    cool_stuff( 1 )

         ```
      # The above fences look like it shouldn't close the block, but we
      # allow it to. The fences below re-open a block (until the end of
      # the docstring), but it's invalid Python and thus doesn't get
      # reformatted.
        a = 10
    ```

    Now the code block is closed
  """
  pass

--- wide-tabs, tabs
def markdown_weird_closing():
	"""
	Code block with weirdly placed closing fences.

	  ```python
	  cool_stuff( 1 )

	       ```
	    # The above fences look like it shouldn't close the block, but we
	    # allow it to. The fences below re-open a block (until the end of
	    # the docstring), but it's invalid Python and thus doesn't get
	    # reformatted.
	      a = 10
	  ```

	  Now the code block is closed
	"""
	pass

--- format-four-spaces, width-60
def markdown_weird_closing():
    """
    Code block with weirdly placed closing fences.

      ```python
      cool_stuff(1)
           ```
        # The above fences look like it shouldn't close the block, but we
        # allow it to. The fences below re-open a block (until the end of
        # the docstring), but it's invalid Python and thus doesn't get
        # reformatted.
          a = 10
      ```

      Now the code block is closed
    """
    pass

--- format-two-spaces
def markdown_weird_closing():
  """
  Code block with weirdly placed closing fences.

    ```python
    cool_stuff(1)
         ```
      # The above fences look like it shouldn't close the block, but we
      # allow it to. The fences below re-open a block (until the end of
      # the docstring), but it's invalid Python and thus doesn't get
      # reformatted.
        a = 10
    ```

    Now the code block is closed
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_weird_closing():
	"""
	Code block with weirdly placed closing fences.

	  ```python
	  cool_stuff(1)
	       ```
	    # The above fences look like it shouldn't close the block, but we
	    # allow it to. The fences below re-open a block (until the end of
	    # the docstring), but it's invalid Python and thus doesn't get
	    # reformatted.
	      a = 10
	  ```

	  Now the code block is closed
	"""
	pass
```

````py
def markdown_over_indented():
    """
    A docstring
        over intended
        ```python
        print( 5 )
        ```
    """
    pass
````

```snapshot
--- two-spaces
def markdown_over_indented():
  """
  A docstring
      over intended
      ```python
      print( 5 )
      ```
  """
  pass

--- wide-tabs, tabs
def markdown_over_indented():
	"""
	A docstring
	    over intended
	    ```python
	    print( 5 )
	    ```
	"""
	pass

--- format-four-spaces, width-60
def markdown_over_indented():
    """
    A docstring
        over intended
        ```python
        print(5)
        ```
    """
    pass

--- format-two-spaces
def markdown_over_indented():
  """
  A docstring
      over intended
      ```python
      print(5)
      ```
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_over_indented():
	"""
	A docstring
	    over intended
	    ```python
	    print(5)
	    ```
	"""
	pass
```

## Fence metadata

Additional information can follow the language tag.

````py
def markdown_additional_info_string():
    """
    Do cool stuff.

    ```python tab="plugin.py"
    cool_stuff( 1 )
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces
def markdown_additional_info_string():
  """
  Do cool stuff.

  ```python tab="plugin.py"
  cool_stuff( 1 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs
def markdown_additional_info_string():
	"""
	Do cool stuff.

	```python tab="plugin.py"
	cool_stuff( 1 )
	```

	Done.
	"""
	pass

--- format-four-spaces, width-60
def markdown_additional_info_string():
    """
    Do cool stuff.

    ```python tab="plugin.py"
    cool_stuff(1)
    ```

    Done.
    """
    pass

--- format-two-spaces
def markdown_additional_info_string():
  """
  Do cool stuff.

  ```python tab="plugin.py"
  cool_stuff(1)
  ```

  Done.
  """
  pass

--- format-wide-tabs, format-tabs
def markdown_additional_info_string():
	"""
	Do cool stuff.

	```python tab="plugin.py"
	cool_stuff(1)
	```

	Done.
	"""
	pass
````

## Unexpected ends of fenced blocks

An example can include prose or end in the middle of a string if the fence is misplaced.

````py
def markdown_skipped_unclosed_non_python():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )

    I forgot to close the code block, and this is definitely not
    Python. So nothing here gets formatted.
    """
    pass
````

```snapshot
--- two-spaces, format-two-spaces
def markdown_skipped_unclosed_non_python():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )

  I forgot to close the code block, and this is definitely not
  Python. So nothing here gets formatted.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_unclosed_non_python():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )

	I forgot to close the code block, and this is definitely not
	Python. So nothing here gets formatted.
	"""
	pass
```

````py
def markdown_skipped_accidental_closure():
    """
    Do cool stuff.

    ```py
    cool_stuff( 1 )
    '''
    ```
    '''
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces, format-two-spaces
def markdown_skipped_accidental_closure():
  """
  Do cool stuff.

  ```py
  cool_stuff( 1 )
  '''
  ```
  '''
  ```

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_accidental_closure():
	"""
	Do cool stuff.

	```py
	cool_stuff( 1 )
	'''
	```
	'''
	```

	Done.
	"""
	pass
````

## Underindented lines

We skip a block when a nonempty line is indented less than the opening fence.

````py
def markdown_skipped_unindented_completely():
    """
    Do cool stuff.

        ```py
cool_stuff( 1 )
        ```

    Done.
    """
    pass
````

```snapshot
--- four-spaces, format-four-spaces, width-60
def markdown_skipped_unindented_completely():
    """
        Do cool stuff.

            ```py
    cool_stuff( 1 )
            ```

        Done.
    """
    pass

--- two-spaces, format-two-spaces
def markdown_skipped_unindented_completely():
  """
      Do cool stuff.

          ```py
  cool_stuff( 1 )
          ```

      Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_unindented_completely():
	"""
	    Do cool stuff.

	        ```py
	cool_stuff( 1 )
	        ```

	    Done.
	"""
	pass
```

````py
def markdown_skipped_unindented_somewhat():
    """
    Do cool stuff.

        ```py
    cool_stuff( 1 )
        ```

    Done.
    """
    pass
````

```snapshot
--- two-spaces, format-two-spaces
def markdown_skipped_unindented_somewhat():
  """
  Do cool stuff.

      ```py
  cool_stuff( 1 )
      ```

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_unindented_somewhat():
	"""
	Do cool stuff.

	    ```py
	cool_stuff( 1 )
	    ```

	Done.
	"""
	pass
```

````py
def markdown_skipped_unindented_with_inconsistent_indentation():
    """
    Do cool stuff.

        ```py
    cool_stuff( 1 )
        cool_stuff( 2 )
        ```

    Done.
    """
    pass
````

```snapshot
--- two-spaces, format-two-spaces
def markdown_skipped_unindented_with_inconsistent_indentation():
  """
  Do cool stuff.

      ```py
  cool_stuff( 1 )
      cool_stuff( 2 )
      ```

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_unindented_with_inconsistent_indentation():
	"""
	Do cool stuff.

	    ```py
	cool_stuff( 1 )
	    cool_stuff( 2 )
	    ```

	Done.
	"""
	pass
```

## Markup inside a Python fence

We parse the contents as Python, so nested markup can prevent us from formatting the example.

````py
def markdown_skipped_doctest():
    """
    Do cool stuff.

    ```py
    >>> cool_stuff( 1 )
    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces, format-two-spaces
def markdown_skipped_doctest():
  """
  Do cool stuff.

  ```py
  >>> cool_stuff( 1 )
  ```

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_doctest():
	"""
	Do cool stuff.

	```py
	>>> cool_stuff( 1 )
	```

	Done.
	"""
	pass
````

````py
def markdown_skipped_rst_literal():
    """
    Do cool stuff.

    ```py
    And do this::

        cool_stuff( 1 )

    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces, format-two-spaces
def markdown_skipped_rst_literal():
  """
  Do cool stuff.

  ```py
  And do this::

      cool_stuff( 1 )

  ```

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_rst_literal():
	"""
	Do cool stuff.

	```py
	And do this::

	    cool_stuff( 1 )

	```

	Done.
	"""
	pass
````

````py
def markdown_skipped_rst_directive():
    """
    Do cool stuff.

    ```py
    .. code-block:: python

        cool_stuff( 1 )

    ```

    Done.
    """
    pass
````

````snapshot
--- two-spaces, format-two-spaces
def markdown_skipped_rst_directive():
  """
  Do cool stuff.

  ```py
  .. code-block:: python

      cool_stuff( 1 )

  ```

  Done.
  """
  pass

--- wide-tabs, tabs, format-wide-tabs, format-tabs
def markdown_skipped_rst_directive():
	"""
	Do cool stuff.

	```py
	.. code-block:: python

	    cool_stuff( 1 )

	```

	Done.
	"""
	pass
````
