# `singledispatch-method` (`PLE1519`)

```toml
target-version = "py315"
lint.select = ["PLE1519"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Dispatch decorators on methods

`@singledispatch` is valid on a module-level function.

```py
from functools import singledispatch, singledispatchmethod


@singledispatch
def convert_position(position):
    pass
```

On a class method, Ruff offers an unsafe replacement with `@singledispatchmethod`. The methods registered against that class method are accepted.

```py
class Board:
    # snapshot: singledispatch-method
    @singledispatch  # [singledispatch-method]
    @classmethod
    def convert_position(cls, position):
        pass

    @convert_position.register
    @classmethod
    def _(cls, position: str) -> tuple:
        position_a, position_b = position.split(",")
        return (int(position_a), int(position_b))

    @convert_position.register
    @classmethod
    def _(cls, position: tuple) -> str:
        return f"{position[0]},{position[1]}"
```

```snapshot
error[PLE1519]: `@singledispatch` decorator should not be used on methods
 --> src/mdtest_snippet.py:9:5
  |
9 |     @singledispatch  # [singledispatch-method]
  |     ^^^^^^^^^^^^^^^
help: Replace with `@singledispatchmethod`
   |
8  |     # snapshot: singledispatch-method
   -     @singledispatch  # [singledispatch-method]
9  +     @singledispatchmethod  # [singledispatch-method]
10 |     @classmethod
   |
note: This is an unsafe fix and may change runtime behavior
```

The same unsafe replacement is offered for an instance method.

```py
class Board:
    # snapshot: singledispatch-method
    @singledispatch  # [singledispatch-method]
    def move(self, position):
        pass
```

```snapshot
error[PLE1519]: `@singledispatch` decorator should not be used on methods
  --> src/mdtest_snippet.py:26:5
   |
26 |     @singledispatch  # [singledispatch-method]
   |     ^^^^^^^^^^^^^^^
help: Replace with `@singledispatchmethod`
   |
25 |     # snapshot: singledispatch-method
   -     @singledispatch  # [singledispatch-method]
26 +     @singledispatchmethod  # [singledispatch-method]
27 |     def move(self, position):
   |
note: This is an unsafe fix and may change runtime behavior
```

A method already using `@singledispatchmethod` is accepted.

```py
class Board:
    @singledispatchmethod
    def place(self, position):
        pass
```

A static method using `@singledispatch` is also reported.

```py
class Board:
    # snapshot: singledispatch-method
    @singledispatch  # [singledispatch-method]
    @staticmethod
    def do(position):
        pass
```

```snapshot
error[PLE1519]: `@singledispatch` decorator should not be used on methods
  --> src/mdtest_snippet.py:35:5
   |
35 |     @singledispatch  # [singledispatch-method]
   |     ^^^^^^^^^^^^^^^
help: Replace with `@singledispatchmethod`
   |
34 |     # snapshot: singledispatch-method
   -     @singledispatch  # [singledispatch-method]
35 +     @singledispatchmethod  # [singledispatch-method]
36 |     @staticmethod
   |
note: This is an unsafe fix and may change runtime behavior
```
