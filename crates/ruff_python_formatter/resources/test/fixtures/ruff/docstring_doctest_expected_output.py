"""Module docstring with doctest expected output.

>>> print("  X  ")
  X  

Trailing whitespace above is significant.
"""


def indented_doctest_expected_output():
    """Doctest expected output keeps leading and trailing whitespace.

    >>> print("Barry")
     Barry 
    >>> print("  value  ")
      value  
    """
    pass


def multiline_and_blankline_expected_output():
    """Multi-line expected output is preserved line by line.

    >>> print("first  \nsecond\n\nthird")
    first  
    second
    <BLANKLINE>
    third
    """
    pass


def misindented_docstring_is_reindented():
  """Docstring at the wrong indentation.

  >>> print("  value  ")
    value  
  """
  pass


def code_lines_are_still_trimmed():
    """Code lines keep getting formatted.

    >>> print( "value" )   
    value   
    """
    pass


def expected_output_ends_at_blank_line():
    """Prose after a blank line is not expected output.

    >>> print("value")
    value

    Some trailing whitespace here   
    is ordinary docstring whitespace.
    """
    pass
