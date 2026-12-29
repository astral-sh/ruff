# `docstring-in-stub` (`PYI021`) fix whitespace

```toml
target-version = "py315"
lint.select = ["PYI021"]
```

## Removing a multiline class docstring

Removing a stub’s multiline docstring leaves the class indentation on the resulting blank line.
The following method stays in the class.

`PYI021.pyi`:

```pyi
class Baz:
    # snapshot: docstring-in-stub
    """Multiline docstring

    Lorem ipsum dolor sit amet
    """

    def __init__(self) -> None: ...
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/PYI021.pyi:3:5
  |
3 | /     """Multiline docstring
4 | |
5 | |     Lorem ipsum dolor sit amet
6 | |     """
  | |_______^
help: Remove docstring
  |
2 |     # snapshot: docstring-in-stub
  -     """Multiline docstring
  -
  -     Lorem ipsum dolor sit amet
  -     """
3 +     
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```
