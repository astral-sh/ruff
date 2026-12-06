# `singledispatchmethod-function` (`PLE1520`)

```toml
target-version = "py315"
lint.select = ["PLE1520"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Functions versus methods

`@singledispatchmethod` belongs on methods, not a module-level function. Ruff offers an unsafe fix that imports and uses `singledispatch`.

```py
from functools import singledispatchmethod


# snapshot: singledispatchmethod-function
@singledispatchmethod  # [singledispatchmethod-function]
def convert_position(position):
    pass
```

```snapshot
error[PLE1520]: `@singledispatchmethod` decorator should not be used on non-method functions
 --> src/mdtest_snippet.py:5:1
  |
5 | @singledispatchmethod  # [singledispatchmethod-function]
  | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `@singledispatch`
  |
  - from functools import singledispatchmethod
1 + from functools import singledispatchmethod, singledispatch
2 |
3 |
4 | # snapshot: singledispatchmethod-function
  - @singledispatchmethod  # [singledispatchmethod-function]
5 + @singledispatch  # [singledispatchmethod-function]
6 | def convert_position(position):
  |
note: This is an unsafe fix and may change runtime behavior
```

Instance, class, and static methods can use `@singledispatchmethod`.

```py
class Board:
    @singledispatchmethod  # Ok
    @classmethod
    def convert_position(cls, position):
        pass

    @singledispatchmethod  # Ok
    def move(self, position):
        pass

    @singledispatchmethod  # Ok
    @staticmethod
    def do(position):
        pass
```
