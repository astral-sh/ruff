# `extraneous-docstring-exception` (`DOC502`)

```toml
target-version = "py315"
lint.select = ["DOC502"]
```

## Google convention

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC502"]
lint.pydocstyle.convention = "google"
```

### Documented exceptions

A Google-style `Raises` section must name exceptions that the function explicitly raises.

```py
class FasterThanLightError(Exception): ...
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # snapshot: extraneous-docstring-exception
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.

    Raises:
        FasterThanLightError: If speed is greater than the speed of light.
    """
    return distance / time
```

```snapshot
error[DOC502]: Raised exception is not explicitly raised: `FasterThanLightError`
  --> src/mdtest_snippet.py:4:5
   |
 4 | /     """Calculate speed as distance divided by time.
 5 | |
 6 | |     Args:
 7 | |         distance: Distance traveled.
 8 | |         time: Time spent traveling.
 9 | |
10 | |     Returns:
11 | |         Speed as distance divided by time.
12 | |
13 | |     Raises:
14 | |         FasterThanLightError: If speed is greater than the speed of light.
15 | |     """
   | |_______^
help: Remove `FasterThanLightError` from the docstring
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # snapshot: extraneous-docstring-exception
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.

    Raises:
        FasterThanLightError: If speed is greater than the speed of light.
        DivisionByZero: Divide by zero.
    """
    return distance / time
```

```snapshot
error[DOC502]: Raised exceptions are not explicitly raised: `FasterThanLightError`, `DivisionByZero`
  --> src/mdtest_snippet.py:19:5
   |
19 | /     """Calculate speed as distance divided by time.
20 | |
21 | |     Args:
22 | |         distance: Distance traveled.
23 | |         time: Time spent traveling.
24 | |
25 | |     Returns:
26 | |         Speed as distance divided by time.
27 | |
28 | |     Raises:
29 | |         FasterThanLightError: If speed is greater than the speed of light.
30 | |         DivisionByZero: Divide by zero.
31 | |     """
   | |_______^
help: Remove `FasterThanLightError`, `DivisionByZero` from the docstring
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # error: 5 [extraneous-docstring-exception] "`DivisionByZero`"
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.

    Raises:
        FasterThanLightError: If speed is greater than the speed of light.
        DivisionByZero: Divide by zero.
    """
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc
```

```py
# This is fine
def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.

    Raises:
        ZeroDivisionError: If you pass `0` for the time
        TypeError: if you didn't pass a number for both parameters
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

### Following sections and directives

A Sphinx directive or a later heading does not extend the `Raises` section.

```py
# DOC502 regression for Sphinx directive after Raises (issue #18959)
def foo():
    """First line.

    Raises:
        ValueError:
            some text

    .. versionadded:: 0.7.0
        The ``init_kwargs`` argument.
    """
    raise ValueError
```

```py
# DOC502 regression for following section with colons
def example_with_following_section():
    """Summary.

    Returns:
        str: The resulting expression.

    Raises:
        ValueError: If the unit is not valid.

    Relation to `time_range_lookup`:
        - Handles the "start of" modifier.
        - Example: "start of month" → `DATETRUNC()`.
    """
    raise ValueError
```

### Explicit re-raises

Re-raising a caught exception counts as an explicit raise, including exceptions caught through a tuple.

```py
# This should NOT trigger DOC502 because OSError is explicitly re-raised
def f():
    """Do nothing.

    Raises:
        OSError: If the OS errors.
    """
    try:
        pass
    except OSError as e:
        raise e
```

```py
# This should NOT trigger DOC502 because OSError is explicitly re-raised with from None
def g():
    """Do nothing.

    Raises:
        OSError: If the OS errors.
    """
    try:
        pass
    except OSError as e:
        raise e from None
```

```py
# This should NOT trigger DOC502 because ValueError is explicitly re-raised from tuple exception
def h():
    """Do nothing.

    Raises:
        ValueError: If something goes wrong.
    """
    try:
        pass
    except (ValueError, TypeError) as e:
        raise e
```

```py
# This should NOT trigger DOC502 because TypeError is explicitly re-raised from tuple exception
def i():
    """Do nothing.

    Raises:
        TypeError: If something goes wrong.
    """
    try:
        pass
    except (ValueError, TypeError) as e:
        raise e
```

## NumPy convention

```toml
lint.preview = false
target-version = "py315"
lint.select = ["DOC502"]
lint.pydocstyle.convention = "numpy"
```

### Documented exceptions

The check also recognizes NumPy-style `Raises` sections.

```py
class FasterThanLightError(Exception): ...
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # snapshot: extraneous-docstring-exception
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
    return distance / time
```

```snapshot
error[DOC502]: Raised exception is not explicitly raised: `FasterThanLightError`
  --> src/mdtest_snippet.py:4:5
   |
 4 | /     """
 5 | |     Calculate speed as distance divided by time.
 6 | |
 7 | |     Parameters
 8 | |     ----------
 9 | |     distance : float
10 | |         Distance traveled.
11 | |     time : float
12 | |         Time spent traveling.
13 | |
14 | |     Returns
15 | |     -------
16 | |     float
17 | |         Speed as distance divided by time.
18 | |
19 | |     Raises
20 | |     ------
21 | |     FasterThanLightError
22 | |         If speed is greater than the speed of light.
23 | |     """
   | |_______^
help: Remove `FasterThanLightError` from the docstring
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # error: 5 [extraneous-docstring-exception] "`FasterThanLightError`, `DivisionByZero`"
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
    DivisionByZero
        If attempting to divide by zero.
    """
    return distance / time
```

```py
def calculate_speed(distance: float, time: float) -> float:
    # error: 5 [extraneous-docstring-exception] "`DivisionByZero`"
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
    DivisionByZero
        If attempting to divide by zero.
    """
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc
```

```py
# This is fine
def calculate_speed(distance: float, time: float) -> float:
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
    TypeError
        If one or both of the parameters is not a number.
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

### Sphinx directives

A directive after the section ends it; a directive within one exception description does not hide later exception entries.

```py
# DOC502 regression for Sphinx directive after Raises (issue #18959)
def foo():
    """First line.

    Raises
    ------
    ValueError
        some text

    .. versionadded:: 0.7.0
        The ``init_kwargs`` argument.
    """
    raise ValueError
```

```py
# Make sure we don't bail out on a Sphinx directive in the description of one
# of the exceptions
def foo():
    # snapshot: extraneous-docstring-exception
    """First line.

    Raises
    ------
    ValueError
        some text
        .. math:: e^{xception}
    ZeroDivisionError
        Will not be raised, DOC502
    """
    raise ValueError
```

```snapshot
error[DOC502]: Raised exception is not explicitly raised: `ZeroDivisionError`
  --> src/mdtest_snippet.py:18:5
   |
18 | /     """First line.
19 | |
20 | |     Raises
21 | |     ------
22 | |     ValueError
23 | |         some text
24 | |         .. math:: e^{xception}
25 | |     ZeroDivisionError
26 | |         Will not be raised, DOC502
27 | |     """
   | |_______^
help: Remove `ZeroDivisionError` from the docstring
```
