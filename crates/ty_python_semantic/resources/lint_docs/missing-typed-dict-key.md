## What it does

Detects missing required keys when constructing `TypedDict` instances.

## Why is this bad?

`TypedDict` requires all non-optional keys to be provided during construction. Missing items can
lead to a `KeyError` at runtime.

## Example

```python
from typing import TypedDict


class Person(TypedDict):
    name: str
    age: int


# missing required key 'age'
alice: Person = {"name": "Alice"}  # error

# missing required key 'name'
graham = Person(age=42)  # error

alice["age"]  # KeyError
```
