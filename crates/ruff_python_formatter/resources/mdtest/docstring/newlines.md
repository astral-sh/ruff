# Newlines before the closing quotes

When the text continues onto a second line, we preserve whether the closing quotes are on their
own line. They stay next to `c` in `test` and on their own line in `test2`.

```py
def test():
    """a, b
c"""


def test2():
    """a, b
    c
"""
```

```py {data-mdtest="snapshot"}
def test():
    """a, b
    c"""


def test2():
    """a, b
    c
    """
```

In `test3`, only whitespace follows the first line, so we bring the closing quotes up to it. In
`test4`, the text starts on the second line and the blank line before the closing quotes stays
in place.

```py
def test3():
    """a, b

"""


def test4():
    """
    a, b

"""
```

```py {data-mdtest="snapshot"}
def test3():
    """a, b"""


def test4():
    """
    a, b

    """
```

The final `a` starts at column zero. Indenting it to match the opening quotes also moves `a, b`
four spaces to the right.

```py
def test5():
    """
    a, b
a"""
```

```py {data-mdtest="snapshot"}
def test5():
    """
        a, b
    a"""
```

We preserve blank lines within the text and at the end when the opening quotes are on their own
line. Indenting the closing quotes leaves those lines empty.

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

```py {data-mdtest="snapshot"}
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

When the closing quotes are already indented, the blank lines above them stay in place too.

```py
def test7():
    """
    a, b



    """
```
