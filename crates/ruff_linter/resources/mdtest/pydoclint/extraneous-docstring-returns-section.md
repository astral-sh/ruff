# `extraneous-docstring-returns-section` (`DOC202`)

```toml
target-version = "py315"
lint.select = ["DOC202"]
```

## Google convention

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC202"]
lint.pydocstyle.convention = "google"
```

### Return sections

A `Returns` section is extraneous when the function does not return a value.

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
    # snapshot: extraneous-docstring-returns-section
    """
    Do something

    Args:
        num (int): A number

    Returns:
        str: A string
    """
    print("test")
```

```snapshot
error[DOC202]: Docstring should not have a returns section because the function doesn't return anything
  --> src/mdtest_snippet.py:12:5
   |
12 | /     """
13 | |     Do something
14 | |
15 | |     Args:
16 | |         num (int): A number
17 | |
18 | |     Returns:
19 | |         str: A string
20 | |     """
   | |_______^
help: Remove the "Returns" section
```

```py
class Bar:
    def foo(self) -> str:
        # error: 9 [extraneous-docstring-returns-section]
        """
        Do something

        Args:
            num (int): A number

        Returns:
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

### Unimplemented and abstract methods

Unimplemented and abstract methods can document a return value without returning it in their body.

```py
# See: https://github.com/astral-sh/ruff/issues/12650
class C:
    def foo(self) -> int:
        """Calculate x.

        Returns:
            x
        """
        raise NotImplementedError
```

```py
import abc
```

```py
class A(metaclass=abc.abcmeta):
    @abc.abstractmethod
    def f(self):
        """Lorem ipsum

        Returns:
            dict: The values
        """
        return
```

### Short-circuiting returns

A bare early return does not make a returns section necessary.

```py
# never explicitly returns anything, just short-circuits
def foo(s: str, condition: bool):
    # error: 5 [extraneous-docstring-returns-section]
    """Fooey things.

    Returns:
        None
    """
    if not condition:
        return
    print(s)
```

## NumPy convention

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC202"]
lint.pydocstyle.convention = "numpy"
```

### Return sections

The check recognizes NumPy-style section headings in functions and methods.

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
    # snapshot: extraneous-docstring-returns-section
    """
    Do something

    Parameters
    ----------
    num : int
        A number

    Returns
    -------
    str
        A string
    """
    print("test")
```

```snapshot
error[DOC202]: Docstring should not have a returns section because the function doesn't return anything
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
22 | |     Returns
23 | |     -------
24 | |     str
25 | |         A string
26 | |     """
   | |_______^
help: Remove the "Returns" section
```

```py
class Bar:
    def foo(self) -> str:
        # error: 9 [extraneous-docstring-returns-section]
        """
        Do something

        Parameters
        ----------
        num : int
            A number

        Returns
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

### Abstract methods

An abstract method can document the value its implementation will return.

```py
import abc
```

```py
class A(metaclass=abc.abcmeta):
    @abc.abstractmethod
    def f(self):
        """Lorem ipsum

        Returns
        -------
        dict:
            The values
        """
        return
```
