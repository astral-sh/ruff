# `missing-docstring-returns-section` (`DOC201`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC201"]
lint.pydocstyle.convention = "numpy"
```

## Return values

A function that returns a value needs a NumPy `Returns` section.

```py
def foo(num: int) -> str:
    # snapshot: missing-docstring-returns-section
    """
    Do something

    Parameters
    ----------
    num : int
        A number
    """
    return "test"
```

```snapshot
error[DOC201]: `return` is not documented in docstring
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
help: Add a "Returns" section to the docstring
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

    Returns
    -------
    str
        A string
    """
    return "test"
```

## Methods and properties

The same check applies to methods; properties do not require a returns section.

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

        Returns
        -------
        str
            A string
        """
        return "test"

    def bar(self) -> str:
        # error: 9 [missing-docstring-returns-section]
        """
        Do something

        Parameters
        ----------
        num : int
            A number
        """
        return "test"

    # ok
    @property
    def baz(self) -> str:
        """
        Do something

        Parameters
        ----------
        num : int
            A number
        """
        return "test"
```

## Abstract methods

An abstract method can still return a value.

```py
import abc
```

```py
class A(metaclass=abc.abcmeta):
    @abc.abstractmethod
    def f(self):
        # snapshot: missing-docstring-returns-section
        """Lorem ipsum."""
        return True
```

```snapshot
error[DOC201]: `return` is not documented in docstring
 --> src/mdtest_snippet.py:6:9
  |
6 |         """Lorem ipsum."""
  |         ^^^^^^^^^^^^^^^^^^
help: Add a "Returns" section to the docstring
```

## Early returns of `None`

An early return of `None` does not require a returns section when the function otherwise returns no value.

```py
# ok: implicit None early return
def foo(obj: object) -> None:
    """A very helpful docstring.

    Parameters
    ----------
    obj : object
        An object.
    """
    if obj is None:
        return
    print(obj)
```

```py
# ok: explicit None early return
def foo(obj: object) -> None:
    """A very helpful docstring.

    Parameters
    ----------
    obj : object
        An object.
    """
    if obj is None:
        return None
    print(obj)
```

```py
# ok: explicit None early return w/o useful type annotations
def foo(obj):
    """A very helpful docstring.

    Parameters
    ----------
    obj : object
        An object.
    """
    if obj is None:
        return None
    print(obj)
```

```py
# ok: multiple explicit None early returns
def foo(obj: object) -> None:
    """A very helpful docstring.

    Parameters
    ----------
    obj : object
        An object.
    """
    if obj is None:
        return None
    if obj == "None":
        return
    if obj == 0:
        return None
    print(obj)
```

## Nullable return values

A path that returns `x` requires a `Returns` section even if another path returns `None`. A return annotation that permits a non-`None` value also requires documentation.

```py
# non-early return explicit None
def foo(x: int) -> int | None:
    # error: 5 [missing-docstring-returns-section]
    """A very helpful docstring.

    Parameters
    ----------
    x : int
        An integer.
    """
    if x < 0:
        return None
    else:
        return x
```

```py
# non-early return explicit None w/o useful type annotations
def foo(x):
    # error: 5 [missing-docstring-returns-section]
    """A very helpful docstring.

    Parameters
    ----------
    x : int
        An integer.
    """
    if x < 0:
        return None
    else:
        return x
```

```py
# only returns None, but return annotation is not None
def foo(s: str) -> str | None:
    # error: 5 [missing-docstring-returns-section]
    """A very helpful docstring.

    Parameters
    ----------
    x : str
        A string.
    """
    return None
```

```py
def bar() -> int | None:
    # error: 5 [missing-docstring-returns-section]
    """Bar-y method"""
    return
```

## Generator return values

A generator needs a returns section only when its return value can be non-`None`. An iterator-producing function without a `yield` is checked as an ordinary function.

```py
from collections.abc import Iterator, Generator
```

```py
# This is okay -- returning `None` is implied by `Iterator[str]`;
# no need to document it
def generator_function() -> Iterator[str]:
    """Generate some strings"""
    yield from "abc"
    return
```

```py
# This is okay -- returning `None` is stated by `Generator[str, None, None]`;
# no need to document it
def generator_function_2() -> Generator[str, None, None]:
    """Generate some strings"""
    yield from "abc"
    return
```

```py
# returns None but `Generator[str, None, int | None]`
# indicates it could sometimes return `int`
def generator_function_3() -> Generator[str, None, int | None]:
    # error: 5 [missing-docstring-returns-section]
    """Generate some strings"""
    yield from "abc"
    return
```

```py
# no type annotation and a non-None return
# indicates it could sometimes return `int`
def generator_function_4():
    # error: 5 [missing-docstring-returns-section]
    """Generate some strings"""
    yield from "abc"
    return 42
```

<!-- fmt:off -->

```py
# no `yield` expressions, so not a generator function
def not_a_generator() -> Iterator[int]:
    # snapshot: missing-docstring-returns-section
    """"No returns documented here, oh no"""
    return (x for x in range(42))
```

```snapshot
error[DOC201]: `return` is not documented in docstring
  --> src/mdtest_snippet.py:31:5
   |
31 |     """"No returns documented here, oh no"""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add a "Returns" section to the docstring
```

<!-- fmt:on -->
