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

```snapshot
def a1():
    """Needs chaperone\\" """


def a2():
    """Needs chaperone\\\ """
```

```py
def a3():
    """Needs chaperone" """

def a4():
    """Needs chaperone\ """
```

```snapshot
def a3():
    """Needs chaperone" """


def a4():
    """Needs chaperone\ """
```

```py
def a5():
    """Needs chaperone\\\\\ """

def a6():
    """Needs chaperone\"" """
```

```snapshot
def a5():
    """Needs chaperone\\\\\ """


def a6():
    """Needs chaperone\"" """
```

## Escaped quotes and backslashes

```py
def a7():
    """Doesn't need chaperone\""""

def a8():
    """Doesn't need chaperone\'"""
```

```snapshot
def a7():
    """Doesn't need chaperone\""""


def a8():
    """Doesn't need chaperone\'"""
```

```py
def a9():
    """Doesn't need chaperone\\\""""

def a10():
    """Doesn't need chaperone\\\'"""
```

```snapshot
def a9():
    """Doesn't need chaperone\\\""""


def a10():
    """Doesn't need chaperone\\\'"""
```

```py
def a11():
    """Doesn't need chaperone; all slashes escaped\\\\"""

def a12():
    """Doesn't need chaperone\\"""
```

```snapshot
def a11():
    """Doesn't need chaperone; all slashes escaped\\\\"""


def a12():
    """Doesn't need chaperone\\"""
```

```py
def a12():
    """Doesn't need "chaperone" with contained quotes"""

def a13():
    """Doesn't need chaperone\\\"\"\""""
```

```snapshot
def a12():
    """Doesn't need "chaperone" with contained quotes"""


def a13():
    """Doesn't need chaperone\\\"\"\""""
```

## Multiline docstrings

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

```snapshot
def a14():
    """Multiline docstring
    doesn't need chaperone
    """


def a15():
    """Multiline docstring
    doesn't need chaperone\
    """
```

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

```snapshot
def a16():
    """Multiline docstring with
    odd number of backslashes don't need chaperone\\\
    """


def a17():
    """Multiline docstring with
    even number of backslashes don't need chaperone\\\\
    """
```

```py
def a18():
    r"""Raw multiline docstring
    doesn't need chaperone\
    """
```
