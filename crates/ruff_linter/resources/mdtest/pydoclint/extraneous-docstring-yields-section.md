# `extraneous-docstring-yields-section` (`DOC403`)

```toml
target-version = "py315"
lint.select = ["DOC403"]
```

## Google convention

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC403"]
lint.pydocstyle.convention = "google"
```

### Yield sections

A `Yields` section is extraneous when the function does not yield.

```py
# ok
def foo(num: int) -> str:
    """
    Do something

    Args:
        num (int): A number
    """
    print("test")
```

```py
def foo(num: int) -> str:
    # snapshot: extraneous-docstring-yields-section
    """
    Do something

    Args:
        num (int): A number

    Yields:
        str: A string
    """
    print("test")
```

```snapshot
error[DOC403]: Docstring has a "Yields" section but the function doesn't yield anything
  --> src/mdtest_snippet.py:12:5
   |
12 | /     """
13 | |     Do something
14 | |
15 | |     Args:
16 | |         num (int): A number
17 | |
18 | |     Yields:
19 | |         str: A string
20 | |     """
   | |_______^
help: Remove the "Yields" section
```

```py
class Bar:
    def foo(self) -> str:
        # error: 9 [extraneous-docstring-yields-section]
        """
        Do something

        Args:
            num (int): A number

        Yields:
            str: A string
        """
        print("test")

    # ok
    def bar(self) -> str:
        """
        Do something

        Args:
            num (int): A number
        """
        print("test")
```

### Yielding `None`

A generator that explicitly yields `None` can document its yields.

```py
import typing
```

```py
# ok
def foo() -> typing.Generator[None, None, None]:
    """
    Do something

    Yields:
        When X.
    """
    yield
```

```py
# ok
def foo() -> typing.Generator[None, None, None]:
    """
    Do something

    Yields:
        When X.
    """
    yield None
```

```py
# ok
def foo():
    """
    Do something

    Yields:
        When X.
    """
    yield
```

```py
# ok
def foo():
    """
    Do something

    Yields:
        When X.
    """
    yield None
```

## NumPy convention

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC403"]
lint.pydocstyle.convention = "numpy"
```

### Yield sections

The check also recognizes NumPy-style `Yields` sections.

```py
# ok
def foo(num: int) -> str:
    """
    Do something

    Parameters
    ----------
    num : int
        A number
    """
    print("test")
```

```py
def foo(num: int) -> str:
    # snapshot: extraneous-docstring-yields-section
    """
    Do something

    Parameters
    ----------
    num : int
        A number

    Yields
    -------
    str
        A string
    """
    print("test")
```

```snapshot
error[DOC403]: Docstring has a "Yields" section but the function doesn't yield anything
  --> src/mdtest_snippet.py:14:5
   |
14 | /     """
15 | |     Do something
16 | |
17 | |     Parameters
18 | |     ----------
19 | |     num : int
20 | |         A number
21 | |
22 | |     Yields
23 | |     -------
24 | |     str
25 | |         A string
26 | |     """
   | |_______^
help: Remove the "Yields" section
```

```py
class Bar:
    def foo(self) -> str:
        # error: 9 [extraneous-docstring-yields-section]
        """
        Do something

        Parameters
        ----------
        num : int
            A number

        Yields
        -------
        str
            A string
        """
        print("test")

    # ok
    def bar(self) -> str:
        """
        Do something

        Parameters
        ----------
        num : int
            A number
        """
        print("test")
```

### Yielding `None`

A generator can document yields even when it yields only `None`.

```py
import typing
```

```py
# ok
def foo() -> typing.Generator[None, None, None]:
    """
    Do something

    Yields
    ------
        When X.
    """
    yield None
```

```py
# ok
def foo() -> typing.Generator[None, None, None]:
    """
    Do something

    Yields
    ------
        When X.
    """
    yield
```

```py
# ok
def foo():
    """
    Do something

    Yields
    ------
        When X.
    """
    yield None
```

```py
# ok
def foo():
    """
    Do something

    Yields
    ------
        When X.
    """
    yield
```
