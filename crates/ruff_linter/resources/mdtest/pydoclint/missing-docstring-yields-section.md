# `missing-docstring-yields-section` (`DOC402`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC402"]
lint.pydocstyle.convention = "numpy"
```

## Yielded values

A function or method that yields a value needs a NumPy `Yields` section.

```py
def foo(num: int) -> str:
    # snapshot: missing-docstring-yields-section
    """
    Do something

    Parameters
    ----------
    num : int
        A number
    """
    yield "test"
```

```snapshot
error[DOC402]: `yield` is not documented in docstring
  --> src/mdtest_snippet.py:3:5
   |
 3 | /     """
 4 | |     Do something
 5 | |
 6 | |     Parameters
 7 | |     ----------
 8 | |     num : int
 9 | |         A number
10 | |     """
   | |_______^
help: Add a "Yields" section to the docstring
```

```py
# ok
def foo(num: int) -> str:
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
    yield "test"
```

```py
class Bar:
    # ok
    def foo(self) -> str:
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
        yield "test"

    def bar(self) -> str:
        # error: 9 [missing-docstring-yields-section]
        """
        Do something

        Parameters
        ----------
        num : int
            A number
        """
        yield "test"
```

## Yield types and `None`

A generator that can yield a non-`None` value needs documentation, including when the annotation permits that value but the body only yields `None`.

```py
import typing
```

```py
# ok
def foo() -> typing.Generator[None, None, None]:
    """
    Do something
    """
    yield None
```

```py
# ok
def foo() -> typing.Generator[None, None, None]:
    """
    Do something
    """
    yield
```

```py
def foo() -> typing.Generator[int | None, None, None]:
    # error: 5 [missing-docstring-yields-section]
    """
    Do something
    """
    yield None
    yield 1
```

```py
def foo() -> typing.Generator[int, None, None]:
    # error: 5 [missing-docstring-yields-section]
    """
    Do something
    """
    yield None
```

```py
# ok
def foo():
    """
    Do something
    """
    yield None
```

```py
# ok
def foo():
    """
    Do something
    """
    yield
```

```py
def foo():
    # error: 5 [missing-docstring-yields-section]
    """
    Do something
    """
    yield None
    yield 1
```

```py
def foo():
    # error: 5 [missing-docstring-yields-section]
    """
    Do something
    """
    yield 1
    yield
```

```py
def bar() -> typing.Iterator[int | None]:
    # error: 5 [missing-docstring-yields-section]
    """
    Do something
    """
    yield
```
