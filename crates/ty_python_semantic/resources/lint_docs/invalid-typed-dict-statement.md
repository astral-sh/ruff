## What it does

Detects unsupported statements in `TypedDict` class bodies.

Supported statements must be one of the following:

- An annotated declaration (`x: int`, etc.)
- A `pass` statement
- A `...` expression
- A class or field docstring
- Or an `if` statement in which every statement in every branch is a supported `TypedDict` statement

## Why is this bad?

A `TypedDict` class declaration exists primarily for type-checking purposes. At runtime,
"instantiating" a `TypedDict` simply creates an instance of `dict`. Any methods defined on the
class, or any values assigned to fields in the class body, will not be available on "instances" of
the `TypedDict`, and therefore likely indicate a mistake on the part of the author of the code.

## Example

```python
from typing import TypedDict


class Foo(TypedDict):
    def bar(self):  # error: [invalid-typed-dict-statement]
        pass
```
