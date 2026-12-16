# `unnecessary-placeholder` (`PIE790`)

```toml
target-version = "py315"
lint.select = ["PIE790"]
```

## Placeholder after a docstring

A class docstring already provides a statement, so a following `pass` can be removed safely.

```py
class Foo:
    """buzz"""

    # snapshot: unnecessary-placeholder
    pass

```

```snapshot
error[PIE790]: Unnecessary `pass` statement
 --> src/mdtest_snippet.py:5:5
  |
5 |     pass
  |     ^^^^
help: Remove unnecessary `pass`
  |
4 |     # snapshot: unnecessary-placeholder
  -     pass
  |
```

## Potential docstrings

Removing a leading placeholder can turn the following string into the class docstring.
These fixes are unsafe ([#12616](https://github.com/astral-sh/ruff/issues/12616)).

```py
class PotentialDocstring1:
    # snapshot: unnecessary-placeholder
    pass
    """
    Lorem ipsum dolor sit amet.
    """
```

```snapshot
error[PIE790]: Unnecessary `pass` statement
 --> src/mdtest_snippet.py:3:5
  |
3 |     pass
  |     ^^^^
help: Remove unnecessary `pass`
  |
2 |     # snapshot: unnecessary-placeholder
  -     pass
3 |     """
  |
note: This is an unsafe fix and may change runtime behavior
```

The same risk applies to an ellipsis placeholder.

```py
class PotentialDocstring2:
    # snapshot: unnecessary-placeholder
    ...
    'Lorem ipsum dolor sit amet.'

```

```snapshot
error[PIE790]: Unnecessary `...` literal
 --> src/mdtest_snippet.py:9:5
  |
9 |     ...
  |     ^^^
help: Remove unnecessary `...`
  |
8 |     # snapshot: unnecessary-placeholder
  -     ...
9 |     'Lorem ipsum dolor sit amet.'
  |
note: This is an unsafe fix and may change runtime behavior
```
