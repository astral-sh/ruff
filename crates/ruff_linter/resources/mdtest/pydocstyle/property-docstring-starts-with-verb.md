# `property-docstring-starts-with-verb` (`D421`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["D421"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Property descriptions

A property docstring describes the attribute rather than starting with a getter or return verb. Ruff highlights the opening verb.

```py
class Foo:
    @property
    def bar(self) -> str:
        # snapshot: property-docstring-starts-with-verb
        """Returns the bar."""
        return self._bar
```

```snapshot
error[D421]: Property docstring should not start with a verb ("Returns")
 --> src/mdtest_snippet.py:5:12
  |
5 |         """Returns the bar."""
  |            ^^^^^^^
```

The same check recognizes imperative and third-person forms of `return`, `get`, `yield`, `fetch`, and `retrieve`.

```py
class Foo:
    @property
    def baz(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Return")"
        """Return the baz."""
        return self._baz

    @property
    def qux(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Gets")"
        """Gets the qux."""
        return self._qux

    @property
    def quux(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Get")"
        """Get the quux."""
        return self._quux

    @property
    def corge(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Yields")"
        """Yields the corge."""
        return self._corge

    @property
    def grault(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Yield")"
        """Yield the grault."""
        return self._grault

    @property
    def garply(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Fetches")"
        """Fetches the garply."""
        return self._garply

    @property
    def waldo(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Fetch")"
        """Fetch the waldo."""
        return self._waldo

    @property
    def fred(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Retrieves")"
        """Retrieves the fred."""
        return self._fred

    @property
    def plugh(self) -> str:
        # error: 12 [property-docstring-starts-with-verb] "Property docstring should not start with a verb ("Retrieve")"
        """Retrieve the plugh."""
        return self._plugh
```

## Multiline descriptions

Only the starting verb is highlighted in a multiline property docstring.

```py
class Foo:
    @property
    def multiline_bad(self) -> str:
        # snapshot: property-docstring-starts-with-verb
        """Returns the value.

        More detail here.
        """
        return self._value
```

```snapshot
error[D421]: Property docstring should not start with a verb ("Returns")
 --> src/mdtest_snippet.py:5:12
  |
5 |         """Returns the value.
  |            ^^^^^^^
```

## Accepted descriptions and methods

Attribute-style descriptions are accepted for properties and cached properties. Module docstrings,
regular methods, and top-level functions may start with a verb.

```py
"""Returns utilities for property examples."""

from functools import cached_property


class Foo:
    @property
    def good_attr_style(self) -> str:
        """The bar value."""
        return self._bar

    @property
    def good_noun(self) -> str:
        """A description of something."""
        return self._something

    @property
    def good_multiline(self) -> str:
        """The current value.

        More detail here.
        """
        return self._value

    @cached_property
    def good_cached(self) -> int:
        """The cached result."""
        return 42


class Bar:
    def regular_method(self) -> str:
        """Returns the bar value."""
        return self._bar

    def another_method(self) -> str:
        """Gets the value."""
        return self._value


def top_level_function() -> str:
    """Returns a value."""
    return "value"
```
