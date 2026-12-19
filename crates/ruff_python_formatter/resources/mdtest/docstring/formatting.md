# Formatting docstrings

```toml
[[case]]
name = "four-spaces"
indent-style = "space"
indent-width = 4

[[case]]
name = "two-spaces"
indent-style = "space"
indent-width = 2

[[case]]
name = "wide-tabs"
indent-style = "tab"
indent-width = 8

[[case]]
name = "tabs"
indent-style = "tab"
indent-width = 4

[[case]]
name = "single-quotes"
quote-style = "single"
```

We trim whitespace around the text of a docstring, taking care to keep the closing quotes
separate from the contents.

## Backslashes before the closing quotes

```py
def single_line_backslashes1():
  """ content\     """
  return


def single_line_backslashes2():
  """ content\\     """
  return
```

```snapshot
--- four-spaces, single-quotes
def single_line_backslashes1():
    """content\ """
    return


def single_line_backslashes2():
    """content\\"""
    return

--- two-spaces
def single_line_backslashes1():
  """content\ """
  return


def single_line_backslashes2():
  """content\\"""
  return

--- wide-tabs, tabs
def single_line_backslashes1():
	"""content\ """
	return


def single_line_backslashes2():
	"""content\\"""
	return
```

```py
def single_line_backslashes3():
  """ content\\\     """
  return


def multiline_backslashes1():
  """This is a docstring with
  some lines of text\     """
  return
```

```snapshot
--- four-spaces, single-quotes
def single_line_backslashes3():
    """content\\\ """
    return


def multiline_backslashes1():
    """This is a docstring with
    some lines of text\ """
    return

--- two-spaces
def single_line_backslashes3():
  """content\\\ """
  return


def multiline_backslashes1():
  """This is a docstring with
  some lines of text\ """
  return

--- wide-tabs, tabs
def single_line_backslashes3():
	"""content\\\ """
	return


def multiline_backslashes1():
	"""This is a docstring with
	some lines of text\ """
	return
```

```py
def multiline_backslashes2():
  """This is a docstring with
  some lines of text\\     """
  return
```

```snapshot
--- four-spaces, single-quotes
def multiline_backslashes2():
    """This is a docstring with
    some lines of text\\"""
    return

--- two-spaces
def multiline_backslashes2():
  """This is a docstring with
  some lines of text\\"""
  return

--- wide-tabs, tabs
def multiline_backslashes2():
	"""This is a docstring with
	some lines of text\\"""
	return
```

```py
def multiline_backslashes3():
  """This is a docstring with
  some lines of text\\\     """
  return
```

```snapshot
--- four-spaces, single-quotes
def multiline_backslashes3():
    """This is a docstring with
    some lines of text\\\ """
    return

--- two-spaces
def multiline_backslashes3():
  """This is a docstring with
  some lines of text\\\ """
  return

--- wide-tabs, tabs
def multiline_backslashes3():
	"""This is a docstring with
	some lines of text\\\ """
	return
```

## Indentation

```py
def multiple_negatively_indented_docstring_lines():
    """a
 b
  c
   d
    e
    """
```

```snapshot
--- four-spaces, single-quotes
def multiple_negatively_indented_docstring_lines():
    """a
    b
     c
      d
       e
    """

--- two-spaces
def multiple_negatively_indented_docstring_lines():
  """a
  b
   c
    d
     e
  """

--- wide-tabs, tabs
def multiple_negatively_indented_docstring_lines():
	"""a
	b
	 c
	  d
	   e
	"""
```

```py
def overindented_docstring():
    """a
            over-indented
    """
```

```snapshot
--- four-spaces, single-quotes
def overindented_docstring():
    """a
    over-indented
    """

--- two-spaces
def overindented_docstring():
  """a
  over-indented
  """

--- wide-tabs, tabs
def overindented_docstring():
	"""a
	over-indented
	"""
```

## Comments around docstrings

```py
def comment_before_docstring():
    # don't lose this function comment ...
    """Does nothing.

    But it has comments
    """  # ... neither lose this function comment
```

```snapshot
--- two-spaces
def comment_before_docstring():
  # don't lose this function comment ...
  """Does nothing.

  But it has comments
  """  # ... neither lose this function comment

--- wide-tabs, tabs
def comment_before_docstring():
	# don't lose this function comment ...
	"""Does nothing.

	But it has comments
	"""  # ... neither lose this function comment
```

```py
class CommentBeforeDocstring():
    # don't lose this class comment ...
    """Empty class.

    But it has comments
    """  # ... neither lose this class comment
```

```snapshot
--- four-spaces, single-quotes
class CommentBeforeDocstring:
    # don't lose this class comment ...
    """Empty class.

    But it has comments
    """  # ... neither lose this class comment

--- two-spaces
class CommentBeforeDocstring:
  # don't lose this class comment ...
  """Empty class.

  But it has comments
  """  # ... neither lose this class comment

--- wide-tabs, tabs
class CommentBeforeDocstring:
	# don't lose this class comment ...
	"""Empty class.

	But it has comments
	"""  # ... neither lose this class comment
```

## Docstrings on the header line

```py
class IndentMeSome:
    def doc_string_without_linebreak_after_colon(self): """ This is somewhat strange
         a
      b
         We format this a is the docstring had started properly indented on the next
         line if the target indentation. This may we incorrect since source and target
         indentation can be incorrect, but this is also an edge case.
         """
```

```snapshot
--- four-spaces, single-quotes
class IndentMeSome:
    def doc_string_without_linebreak_after_colon(self):
        """This is somewhat strange
           a
        b
           We format this a is the docstring had started properly indented on the next
           line if the target indentation. This may we incorrect since source and target
           indentation can be incorrect, but this is also an edge case.
        """

--- two-spaces
class IndentMeSome:
  def doc_string_without_linebreak_after_colon(self):
    """This is somewhat strange
       a
    b
       We format this a is the docstring had started properly indented on the next
       line if the target indentation. This may we incorrect since source and target
       indentation can be incorrect, but this is also an edge case.
    """

--- wide-tabs, tabs
class IndentMeSome:
	def doc_string_without_linebreak_after_colon(self):
		"""This is somewhat strange
		   a
		b
		   We format this a is the docstring had started properly indented on the next
		   line if the target indentation. This may we incorrect since source and target
		   indentation can be incorrect, but this is also an edge case.
		"""
```

## Implicit concatenation

```py
class IgnoreImplicitlyConcatenatedStrings:
    """""" ""
```

```snapshot
--- two-spaces
class IgnoreImplicitlyConcatenatedStrings:
  """""" ""

--- wide-tabs, tabs
class IgnoreImplicitlyConcatenatedStrings:
	"""""" ""

--- single-quotes
class IgnoreImplicitlyConcatenatedStrings:
    """""" ''
```

## A quote at the end of the text

```py
def docstring_that_ends_with_quote_and_a_line_break1():
    """
    he said "the news of my death have been greatly exaggerated"
    """
```

```snapshot
--- two-spaces
def docstring_that_ends_with_quote_and_a_line_break1():
  """
  he said "the news of my death have been greatly exaggerated"
  """

--- wide-tabs, tabs
def docstring_that_ends_with_quote_and_a_line_break1():
	"""
	he said "the news of my death have been greatly exaggerated"
	"""
```

```py
def docstring_that_ends_with_quote_and_a_line_break2():
    """he said "the news of my death have been greatly exaggerated"
    """


def docstring_that_ends_with_quote_and_a_line_break3():
    """he said "the news of my death have been greatly exaggerated"

    """
```

```snapshot
--- four-spaces, single-quotes
def docstring_that_ends_with_quote_and_a_line_break2():
    """he said "the news of my death have been greatly exaggerated" """


def docstring_that_ends_with_quote_and_a_line_break3():
    """he said "the news of my death have been greatly exaggerated" """

--- two-spaces
def docstring_that_ends_with_quote_and_a_line_break2():
  """he said "the news of my death have been greatly exaggerated" """


def docstring_that_ends_with_quote_and_a_line_break3():
  """he said "the news of my death have been greatly exaggerated" """

--- wide-tabs, tabs
def docstring_that_ends_with_quote_and_a_line_break2():
	"""he said "the news of my death have been greatly exaggerated" """


def docstring_that_ends_with_quote_and_a_line_break3():
	"""he said "the news of my death have been greatly exaggerated" """
```

## Byte strings

A bytes literal in the first statement of a class is an ordinary expression.

```py
class ByteDocstring:
    b"""   has leading whitespace"""
    first_statement = 1
```

```snapshot
--- two-spaces
class ByteDocstring:
  b"""   has leading whitespace"""
  first_statement = 1

--- wide-tabs, tabs
class ByteDocstring:
	b"""   has leading whitespace"""
	first_statement = 1
```

## Comments after a docstring

```py
class CommentAfterDocstring1:
    """Browse module classes and functions in IDLE."""
    # This class is also the base class for pathbrowser.PathBrowser.

    def __init__(self):
        pass
```

```snapshot
--- four-spaces, single-quotes
class CommentAfterDocstring1:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.

    def __init__(self):
        pass

--- two-spaces
class CommentAfterDocstring1:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.

  def __init__(self):
    pass

--- wide-tabs, tabs
class CommentAfterDocstring1:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.

	def __init__(self):
		pass
```

```py
class CommentAfterDocstring2:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.

    def __init__(self):
        pass
```

```snapshot
--- two-spaces
class CommentAfterDocstring2:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.

  def __init__(self):
    pass

--- wide-tabs, tabs
class CommentAfterDocstring2:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.

	def __init__(self):
		pass
```

```py
class CommentAfterDocstring3:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.
    def __init__(self):
        pass
```

```snapshot
--- two-spaces
class CommentAfterDocstring3:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.
  def __init__(self):
    pass

--- wide-tabs, tabs
class CommentAfterDocstring3:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.
	def __init__(self):
		pass
```

```py
class CommentAfterDocstring4:
    """Browse module classes and functions in IDLE."""


    # This class is also the base class for pathbrowser.PathBrowser.
    def __init__(self):
        pass
```

```snapshot
--- four-spaces, single-quotes
class CommentAfterDocstring4:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.
    def __init__(self):
        pass

--- two-spaces
class CommentAfterDocstring4:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.
  def __init__(self):
    pass

--- wide-tabs, tabs
class CommentAfterDocstring4:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.
	def __init__(self):
		pass
```

```py
class CommentAfterDocstring5:
    """Browse module classes and functions in IDLE."""
    # This class is also the base class for pathbrowser.PathBrowser.


def f():
    """Browse module classes and functions in IDLE."""
    # ^ Do not insert a newline above here

    pass
```

```snapshot
--- four-spaces, single-quotes
class CommentAfterDocstring5:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.


def f():
    """Browse module classes and functions in IDLE."""
    # ^ Do not insert a newline above here

    pass

--- two-spaces
class CommentAfterDocstring5:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.


def f():
  """Browse module classes and functions in IDLE."""
  # ^ Do not insert a newline above here

  pass

--- wide-tabs, tabs
class CommentAfterDocstring5:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.


def f():
	"""Browse module classes and functions in IDLE."""
	# ^ Do not insert a newline above here

	pass
```

## Indentation with tabs

```py
class TabbedIndent:
	def tabbed_indent(self):
		"""check for correct tabbed formatting
		                            ^^^^^^^^^^
		Normal indented line
		  	- author
		"""
```

```snapshot
--- four-spaces, single-quotes
class TabbedIndent:
    def tabbed_indent(self):
        """check for correct tabbed formatting
                                    ^^^^^^^^^^
        Normal indented line
                - author
        """

--- two-spaces
class TabbedIndent:
  def tabbed_indent(self):
    """check for correct tabbed formatting
                                ^^^^^^^^^^
    Normal indented line
            - author
    """

--- wide-tabs, tabs
class TabbedIndent:
	def tabbed_indent(self):
		"""check for correct tabbed formatting
		                            ^^^^^^^^^^
		Normal indented line
		        - author
		"""
```

## A backslash before trailing spaces

```py
def single_quoted():
    ' content\     '
    return
```

```snapshot
--- four-spaces, single-quotes
def single_quoted():
    "content\ "
    return

--- two-spaces
def single_quoted():
  "content\ "
  return

--- wide-tabs, tabs
def single_quoted():
	"content\ "
	return
```
