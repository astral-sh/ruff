# Newlines before the closing quotes

A docstring that fits on one line can lose the newline before its closing quotes. A multiline
docstring can keep the quotes on a separate line.

```py
def test():
    """a, b
c"""


def test2():
    """a, b
    c
"""
```

```snapshot
def test():
    """a, b
    c"""


def test2():
    """a, b
    c
    """
```

```py
def test3():
    """a, b

"""


def test4():
    """
    a, b

"""
```

```snapshot
def test3():
    """a, b"""


def test4():
    """
    a, b

    """
```

```py
def test5():
    """
    a, b
a"""
```

```snapshot
def test5():
    """
        a, b
    a"""
```

```py
def test6():
    """
    a, b

    c
"""



def test7():
    """
    a, b




"""
```

```snapshot
def test6():
    """
    a, b

    c
    """


def test7():
    """
    a, b




    """
```

```py
def test7():
    """
    a, b



    """
```
