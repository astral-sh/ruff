# `undocumented-raised-exception` (`DOC501`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC501"]
```

## No convention

### Malformed docstrings

Malformed docstrings do not cause a crash when no convention is configured ([#12428](https://github.com/astral-sh/ruff/issues/12428)).

<!-- fmt:off -->

```py
# https://github.com/astral-sh/ruff/issues/12428
def parse_bool(x, default=_parse_bool_sentinel):
    """Parse a boolean value
    bool or type(default)
    Raises
    `ValueError`
   ê>>> all(parse_bool(x) for x in [True, "yes", "Yes", "true", "True", "on", "ON", "1", 1])
    """
```

<!-- fmt:on -->

### Documented exceptions

A docstring with a documented exception is accepted without a configured convention ([#12647](https://github.com/astral-sh/ruff/issues/12647)).

```py
# https://github.com/astral-sh/ruff/issues/12647
def get_bar(self) -> str:
    """Print and return bar.

    Raises:
        ValueError: bar is not bar.

    Returns:
        str: bar value.
    """
```

## NumPy convention

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC501"]
lint.pydocstyle.convention = "numpy"
```

### Raised exceptions

Each explicitly raised exception must appear in the NumPy `Raises` section. A bare `raise` under
`except TypeError` requires `TypeError` in the `Raises` section. Ruff exempts the re-raise under
`except Exception`.

```py
class FasterThanLightError(Exception): ...
```

```py
# ok
def calculate_speed(distance: float, time: float) -> float:
    """
    Calculate speed as distance divided by time.

    Parameters
    ----------
    distance : float
        Distance traveled.
    time : float
        Time spent traveling.

    Returns
    -------
    float
        Speed as distance divided by time.

    Raises
    ------
    FasterThanLightError
        If speed is greater than the speed of light.
    """
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # snapshot: undocumented-raised-exception
    """
    Calculate speed as distance divided by time.

    Parameters
    ----------
    distance : float
        Distance traveled.
    time : float
        Time spent traveling.

    Returns
    -------
    float
        Speed as distance divided by time.
    """
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc
```

```snapshot
error[DOC501]: Raised exception `FasterThanLightError` missing from docstring
  --> src/mdtest_snippet.py:30:5
   |
30 | /     """
31 | |     Calculate speed as distance divided by time.
32 | |
33 | |     Parameters
34 | |     ----------
35 | |     distance : float
36 | |         Distance traveled.
37 | |     time : float
38 | |         Time spent traveling.
39 | |
40 | |     Returns
41 | |     -------
42 | |     float
43 | |         Speed as distance divided by time.
44 | |     """
   | |_______^
help: Add `FasterThanLightError` to the docstring
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # snapshot: undocumented-raised-exception
    # snapshot: undocumented-raised-exception
    """
    Calculate speed as distance divided by time.

    Parameters
    ----------
    distance : float
        Distance traveled.
    time : float
        Time spent traveling.

    Returns
    -------
    float
        Speed as distance divided by time.
    """
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc
    except:
        raise ValueError
```

```snapshot
error[DOC501]: Raised exception `FasterThanLightError` missing from docstring
  --> src/mdtest_snippet.py:52:5
   |
52 | /     """
53 | |     Calculate speed as distance divided by time.
54 | |
55 | |     Parameters
56 | |     ----------
57 | |     distance : float
58 | |         Distance traveled.
59 | |     time : float
60 | |         Time spent traveling.
61 | |
62 | |     Returns
63 | |     -------
64 | |     float
65 | |         Speed as distance divided by time.
66 | |     """
   | |_______^
help: Add `FasterThanLightError` to the docstring


error[DOC501]: Raised exception `ValueError` missing from docstring
  --> src/mdtest_snippet.py:52:5
   |
52 | /     """
53 | |     Calculate speed as distance divided by time.
54 | |
55 | |     Parameters
56 | |     ----------
57 | |     distance : float
58 | |         Distance traveled.
59 | |     time : float
60 | |         Time spent traveling.
61 | |
62 | |     Returns
63 | |     -------
64 | |     float
65 | |         Speed as distance divided by time.
66 | |     """
   | |_______^
help: Add `ValueError` to the docstring
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # error: 5 [undocumented-raised-exception] "`TypeError`"
    """Calculate speed as distance divided by time.

    ACalculate speed as distance divided by time.

    Parameters
    ----------
    distance : float
        Distance traveled.
    time : float
        Time spent traveling.

    Returns
    -------
    float
        Speed as distance divided by time.

    Raises
    ------
    ZeroDivisionError
        If attempting to divide by zero.
    """
    try:
        return distance / time
    except ZeroDivisionError:
        print("Oh no, why would you divide something by zero?")
        raise
    except TypeError:
        print("Not a number? Shame on you!")
        raise
```

```py
# This is fine
def calculate_speed(distance: float, time: float) -> float:
    """
    Calculate speed as distance divided by time.

    Parameters
    ----------
    distance : float
        Distance traveled.
    time : float
        Time spent traveling.

    Returns
    -------
    float
        Speed as distance divided by time.
    """
    try:
        return distance / time
    except Exception as e:
        print(f"Oh no, we encountered {e}")
        raise
```

### Repeated exception types

The same exception type is reported once even when multiple branches raise it.

```py
def foo():
    # error: 5 [undocumented-raised-exception] "`TypeError`"
    # error: 5 [undocumented-raised-exception] "`ValueError`"
    """Foo.

    Returns
    -------
    int
        42
    """
    if True:
        raise TypeError  # DOC501
    else:
        raise TypeError  # no DOC501 here because we already emitted a diagnostic for the earlier `raise TypeError`
    raise ValueError  # DOC501
    return 42
```
