## What it does

Detects overrides of certain dunder methods on subclasses of `tuple` that can cause type inference
to draw incorrect conclusions.

## Why is this bad?

`tuple` is special-cased in Python's type system and in ty's inference engine. For example, ty
assumes that indexing or slicing a `tuple` subclass follows tuple element types, that comparing
tuples uses element-wise comparison, that `len()` and truthiness match fixed-length or mixed tuple
shapes, and that membership checks with `in` follow tuple element types.

Overriding `__eq__`, `__ne__`, `__lt__`, `__le__`, `__gt__`, `__ge__`, `__contains__`, or
`__getitem__` on a `tuple` subclass—or overriding `__bool__` or `__len__` in a way that
contradicts the inherited `tuple` specialization—breaks those assumptions and can lead to unsound
narrowing or type inference.

## Default level

This rule is a warning by default because such overrides may work as intended at runtime when custom
behavior is desired.

## Examples

```python
from typing import Literal


class CustomEqTuple(tuple[int, ...]):
    def __eq__(self, other: object) -> bool:  # error
        return False


class FalsyNonEmptyTuple(tuple[int, int]):
    def __bool__(self) -> Literal[False]:  # error
        return False


class BadLenMixedTuple(tuple[int, *tuple[str, ...]]):
    def __len__(self) -> int:  # error
        return 0
```
