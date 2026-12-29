## What it does

Checks for calls to an overloaded function that do not match any of the overloads.

## Why is this bad?

Passing arguments that do not match any overloads of a function (or callable object) violates the
expectations of the function author. It may cause unexpected runtime errors within the body of the
function.

## Examples

```python
from typing import overload


@overload
def func(x: int): ...
@overload
def func(x: bool): ...
def func(x: int | bool): ...


func("string")  # error: [no-matching-overload]
```
