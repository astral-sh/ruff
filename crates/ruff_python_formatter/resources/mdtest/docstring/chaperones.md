# Spaces next to the closing quotes

A space can keep a quote at the end of the text from becoming part of the closing delimiter.
It can also keep a backslash from escaping the first closing quote.

## When we need a space

```py
def a1():
    """Needs chaperone\\" """

def a2():
    """Needs chaperone\\\ """
```

```py {data-mdtest="snapshot"}
def a1():
    """Needs chaperone\\" """


def a2():
    """Needs chaperone\\\ """
```

A single unescaped quote would run into the closing quotes. A lone backslash would escape the
first one. Both need a space.

```py
def a3():
    """Needs chaperone" """

def a4():
    """Needs chaperone\ """
```

```py {data-mdtest="snapshot"}
def a3():
    """Needs chaperone" """


def a4():
    """Needs chaperone\ """
```

In `a5` the fifth backslash is unpaired. In `a6` the backslash escapes the first quote, leaving
the second one next to the delimiter.

```py
def a5():
    """Needs chaperone\\\\\ """

def a6():
    """Needs chaperone\"" """
```

```py {data-mdtest="snapshot"}
def a5():
    """Needs chaperone\\\\\ """


def a6():
    """Needs chaperone\"" """
```

## Escaped quotes and backslashes

In `a1` the two backslashes escape each other, leaving a double quote that needs a space. In
`a7` the backslash escapes the quote itself. Adding a space here would change the value of the
docstring.

```py
def a7():
    """Doesn't need chaperone\""""

def a8():
    """Doesn't need chaperone\'"""
```

```py {data-mdtest="snapshot"}
def a7():
    """Doesn't need chaperone\""""


def a8():
    """Doesn't need chaperone\'"""
```

With three backslashes the first two form a pair and the third escapes the quote. We don't need
a space before the closing delimiter.

```py
def a9():
    """Doesn't need chaperone\\\""""

def a10():
    """Doesn't need chaperone\\\'"""
```

```py {data-mdtest="snapshot"}
def a9():
    """Doesn't need chaperone\\\""""


def a10():
    """Doesn't need chaperone\\\'"""
```

An even number of backslashes at the end leaves the closing quotes unescaped.

```py
def a11():
    """Doesn't need chaperone; all slashes escaped\\\\"""

def a12():
    """Doesn't need chaperone\\"""
```

```py {data-mdtest="snapshot"}
def a11():
    """Doesn't need chaperone; all slashes escaped\\\\"""


def a12():
    """Doesn't need chaperone\\"""
```

Quotes in the middle of the text are harmless. Even three quotes at the end can touch the
delimiter if each is escaped.

```py
def a12():
    """Doesn't need "chaperone" with contained quotes"""

def a13():
    """Doesn't need chaperone\\\"\"\""""
```

```py {data-mdtest="snapshot"}
def a12():
    """Doesn't need "chaperone" with contained quotes"""


def a13():
    """Doesn't need chaperone\\\"\"\""""
```

## Multiline docstrings

A newline already separates the last character from the closing quotes, even if that character
is a backslash.

```py
def a14():
    """Multiline docstring
    doesn't need chaperone
    """

def a15():
    """Multiline docstring
    doesn't need chaperone\
    """
```

```py {data-mdtest="snapshot"}
def a14():
    """Multiline docstring
    doesn't need chaperone
    """


def a15():
    """Multiline docstring
    doesn't need chaperone\
    """
```

When the closing quotes are on their own line, the number of backslashes on the preceding line
doesn't matter.

```py
def a16():
    """Multiline docstring with
    odd number of backslashes don't need chaperone\\\
    """

def a17():
    """Multiline docstring with
    even number of backslashes don't need chaperone\\\\
    """
```

```py {data-mdtest="snapshot"}
def a16():
    """Multiline docstring with
    odd number of backslashes don't need chaperone\\\
    """


def a17():
    """Multiline docstring with
    even number of backslashes don't need chaperone\\\\
    """
```

The closing quotes are also on a separate line in this raw docstring.

```py
def a18():
    r"""Raw multiline docstring
    doesn't need chaperone\
    """
```
