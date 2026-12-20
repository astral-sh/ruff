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

One backslash would escape the first closing quote if we removed every space. Two backslashes
form a pair, so we can trim all the spaces after them.

```py
def single_line_backslashes1():
  """ content\     """
  return


def single_line_backslashes2():
  """ content\\     """
  return
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def single_line_backslashes1():
    """content\ """
    return


def single_line_backslashes2():
    """content\\"""
    return

# --- two-spaces
def single_line_backslashes1():
  """content\ """
  return


def single_line_backslashes2():
  """content\\"""
  return

# --- wide-tabs, tabs
def single_line_backslashes1():
	"""content\ """
	return


def single_line_backslashes2():
	"""content\\"""
	return
```

Three backslashes leave one unpaired, just like the single backslash at the end of the multiline
docstring. We keep one space in both cases.

```py
def single_line_backslashes3():
  """ content\\\     """
  return


def multiline_backslashes1():
  """This is a docstring with
  some lines of text\     """
  return
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def single_line_backslashes3():
    """content\\\ """
    return


def multiline_backslashes1():
    """This is a docstring with
    some lines of text\ """
    return

# --- two-spaces
def single_line_backslashes3():
  """content\\\ """
  return


def multiline_backslashes1():
  """This is a docstring with
  some lines of text\ """
  return

# --- wide-tabs, tabs
def single_line_backslashes3():
	"""content\\\ """
	return


def multiline_backslashes1():
	"""This is a docstring with
	some lines of text\ """
	return
```

Two backslashes on the last line of a multiline docstring escape each other. We can trim all the
spaces after them.

```py
def multiline_backslashes2():
  """This is a docstring with
  some lines of text\\     """
  return
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def multiline_backslashes2():
    """This is a docstring with
    some lines of text\\"""
    return

# --- two-spaces
def multiline_backslashes2():
  """This is a docstring with
  some lines of text\\"""
  return

# --- wide-tabs, tabs
def multiline_backslashes2():
	"""This is a docstring with
	some lines of text\\"""
	return
```

With a third backslash on that line we need the space again.

```py
def multiline_backslashes3():
  """This is a docstring with
  some lines of text\\\     """
  return
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def multiline_backslashes3():
    """This is a docstring with
    some lines of text\\\ """
    return

# --- two-spaces
def multiline_backslashes3():
  """This is a docstring with
  some lines of text\\\ """
  return

# --- wide-tabs, tabs
def multiline_backslashes3():
	"""This is a docstring with
	some lines of text\\\ """
	return
```

## Indentation

We align `b`, the least indented line after the summary, with the opening quotes. Each
subsequent line stays one space further to the right.

```py
def multiple_negatively_indented_docstring_lines():
    """a
 b
  c
   d
    e
    """
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def multiple_negatively_indented_docstring_lines():
    """a
    b
     c
      d
       e
    """

# --- two-spaces
def multiple_negatively_indented_docstring_lines():
  """a
  b
   c
    d
     e
  """

# --- wide-tabs, tabs
def multiple_negatively_indented_docstring_lines():
	"""a
	b
	 c
	  d
	   e
	"""
```

When the only line after the summary is indented too far, we remove its entire extra indent.

```py
def overindented_docstring():
    """a
            over-indented
    """
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def overindented_docstring():
    """a
    over-indented
    """

# --- two-spaces
def overindented_docstring():
  """a
  over-indented
  """

# --- wide-tabs, tabs
def overindented_docstring():
	"""a
	over-indented
	"""
```

## Comments around docstrings

A comment before the string doesn't stop us from treating it as the function's docstring. The
trailing comment stays on the closing line.

```py
def comment_before_docstring():
    # don't lose this function comment ...
    """Does nothing.

    But it has comments
    """  # ... neither lose this function comment
```

```py {data-mdtest="snapshot"}
# --- two-spaces
def comment_before_docstring():
  # don't lose this function comment ...
  """Does nothing.

  But it has comments
  """  # ... neither lose this function comment

# --- wide-tabs, tabs
def comment_before_docstring():
	# don't lose this function comment ...
	"""Does nothing.

	But it has comments
	"""  # ... neither lose this function comment
```

In a class, we also remove the empty base list. The leading comment stays inside the class,
directly above the docstring.

```py
class CommentBeforeDocstring():
    # don't lose this class comment ...
    """Empty class.

    But it has comments
    """  # ... neither lose this class comment
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
class CommentBeforeDocstring:
    # don't lose this class comment ...
    """Empty class.

    But it has comments
    """  # ... neither lose this class comment

# --- two-spaces
class CommentBeforeDocstring:
  # don't lose this class comment ...
  """Empty class.

  But it has comments
  """  # ... neither lose this class comment

# --- wide-tabs, tabs
class CommentBeforeDocstring:
	# don't lose this class comment ...
	"""Empty class.

	But it has comments
	"""  # ... neither lose this class comment
```

## Docstrings on the header line

Moving the docstring off the method header changes the indentation of the opening quotes. We
align `b` with them and keep `a` three spaces further in.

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

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
class IndentMeSome:
    def doc_string_without_linebreak_after_colon(self):
        """This is somewhat strange
           a
        b
           We format this a is the docstring had started properly indented on the next
           line if the target indentation. This may we incorrect since source and target
           indentation can be incorrect, but this is also an edge case.
        """

# --- two-spaces
class IndentMeSome:
  def doc_string_without_linebreak_after_colon(self):
    """This is somewhat strange
       a
    b
       We format this a is the docstring had started properly indented on the next
       line if the target indentation. This may we incorrect since source and target
       indentation can be incorrect, but this is also an edge case.
    """

# --- wide-tabs, tabs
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

We don't join triple-quoted strings to adjacent literals, even when both are empty. With single
quotes configured, only the second literal changes its delimiter.

```py
class IgnoreImplicitlyConcatenatedStrings:
    """""" ""
```

```py {data-mdtest="snapshot"}
# --- two-spaces
class IgnoreImplicitlyConcatenatedStrings:
  """""" ""

# --- wide-tabs, tabs
class IgnoreImplicitlyConcatenatedStrings:
	"""""" ""

# --- single-quotes
class IgnoreImplicitlyConcatenatedStrings:
    """""" ''
```

## A quote at the end of the text

The closing quotes stay on their own line when the text starts below the opening quotes. The
quote after `exaggerated` needs no extra space.

```py
def docstring_that_ends_with_quote_and_a_line_break1():
    """
    he said "the news of my death have been greatly exaggerated"
    """
```

```py {data-mdtest="snapshot"}
# --- two-spaces
def docstring_that_ends_with_quote_and_a_line_break1():
  """
  he said "the news of my death have been greatly exaggerated"
  """

# --- wide-tabs, tabs
def docstring_that_ends_with_quote_and_a_line_break1():
	"""
	he said "the news of my death have been greatly exaggerated"
	"""
```

When the first line contains all the text, we bring the closing quotes up to it, even across a
blank line. We now need a space after the final quote in the text.

```py
def docstring_that_ends_with_quote_and_a_line_break2():
    """he said "the news of my death have been greatly exaggerated"
    """


def docstring_that_ends_with_quote_and_a_line_break3():
    """he said "the news of my death have been greatly exaggerated"

    """
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def docstring_that_ends_with_quote_and_a_line_break2():
    """he said "the news of my death have been greatly exaggerated" """


def docstring_that_ends_with_quote_and_a_line_break3():
    """he said "the news of my death have been greatly exaggerated" """

# --- two-spaces
def docstring_that_ends_with_quote_and_a_line_break2():
  """he said "the news of my death have been greatly exaggerated" """


def docstring_that_ends_with_quote_and_a_line_break3():
  """he said "the news of my death have been greatly exaggerated" """

# --- wide-tabs, tabs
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

```py {data-mdtest="snapshot"}
# --- two-spaces
class ByteDocstring:
  b"""   has leading whitespace"""
  first_statement = 1

# --- wide-tabs, tabs
class ByteDocstring:
	b"""   has leading whitespace"""
	first_statement = 1
```

## Comments after a docstring

We insert the missing blank line after the class docstring. The existing blank line between the
comment and `__init__` stays in place.

```py
class CommentAfterDocstring1:
    """Browse module classes and functions in IDLE."""
    # This class is also the base class for pathbrowser.PathBrowser.

    def __init__(self):
        pass
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
class CommentAfterDocstring1:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.

    def __init__(self):
        pass

# --- two-spaces
class CommentAfterDocstring1:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.

  def __init__(self):
    pass

# --- wide-tabs, tabs
class CommentAfterDocstring1:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.

	def __init__(self):
		pass
```

If the comment already has a blank line on each side, we keep both.

```py
class CommentAfterDocstring2:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.

    def __init__(self):
        pass
```

```py {data-mdtest="snapshot"}
# --- two-spaces
class CommentAfterDocstring2:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.

  def __init__(self):
    pass

# --- wide-tabs, tabs
class CommentAfterDocstring2:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.

	def __init__(self):
		pass
```

Without a blank line before `__init__`, the comment stays directly above the method.

```py
class CommentAfterDocstring3:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.
    def __init__(self):
        pass
```

```py {data-mdtest="snapshot"}
# --- two-spaces
class CommentAfterDocstring3:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.
  def __init__(self):
    pass

# --- wide-tabs, tabs
class CommentAfterDocstring3:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.
	def __init__(self):
		pass
```

Two blank lines before the comment collapse to one. We still keep the comment with the method.

```py
class CommentAfterDocstring4:
    """Browse module classes and functions in IDLE."""


    # This class is also the base class for pathbrowser.PathBrowser.
    def __init__(self):
        pass
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
class CommentAfterDocstring4:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.
    def __init__(self):
        pass

# --- two-spaces
class CommentAfterDocstring4:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.
  def __init__(self):
    pass

# --- wide-tabs, tabs
class CommentAfterDocstring4:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.
	def __init__(self):
		pass
```

A class docstring gets a blank line even before a final comment. In a function the comment can
stay directly below the docstring.

```py
class CommentAfterDocstring5:
    """Browse module classes and functions in IDLE."""
    # This class is also the base class for pathbrowser.PathBrowser.


def f():
    """Browse module classes and functions in IDLE."""
    # ^ Do not insert a newline above here

    pass
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
class CommentAfterDocstring5:
    """Browse module classes and functions in IDLE."""

    # This class is also the base class for pathbrowser.PathBrowser.


def f():
    """Browse module classes and functions in IDLE."""
    # ^ Do not insert a newline above here

    pass

# --- two-spaces
class CommentAfterDocstring5:
  """Browse module classes and functions in IDLE."""

  # This class is also the base class for pathbrowser.PathBrowser.


def f():
  """Browse module classes and functions in IDLE."""
  # ^ Do not insert a newline above here

  pass

# --- wide-tabs, tabs
class CommentAfterDocstring5:
	"""Browse module classes and functions in IDLE."""

	# This class is also the base class for pathbrowser.PathBrowser.


def f():
	"""Browse module classes and functions in IDLE."""
	# ^ Do not insert a newline above here

	pass
```

## Indentation with tabs

Two tabs indent the whole docstring. We preserve the 28 spaces before the carets and expand the
two spaces and a tab before `- author` to eight spaces, even when we use tabs for indentation.

```py
class TabbedIndent:
	def tabbed_indent(self):
		"""check for correct tabbed formatting
		                            ^^^^^^^^^^
		Normal indented line
		  	- author
		"""
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
class TabbedIndent:
    def tabbed_indent(self):
        """check for correct tabbed formatting
                                    ^^^^^^^^^^
        Normal indented line
                - author
        """

# --- two-spaces
class TabbedIndent:
  def tabbed_indent(self):
    """check for correct tabbed formatting
                                ^^^^^^^^^^
    Normal indented line
            - author
    """

# --- wide-tabs, tabs
class TabbedIndent:
	def tabbed_indent(self):
		"""check for correct tabbed formatting
		                            ^^^^^^^^^^
		Normal indented line
		        - author
		"""
```

## A backslash before trailing spaces

Even with a single closing quote, trimming the last space would let the backslash escape it.

```py
def single_quoted():
    ' content\     '
    return
```

```py {data-mdtest="snapshot"}
# --- four-spaces, single-quotes
def single_quoted():
    "content\ "
    return

# --- two-spaces
def single_quoted():
  "content\ "
  return

# --- wide-tabs, tabs
def single_quoted():
	"content\ "
	return
```
