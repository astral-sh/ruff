## What it does

Checks for cases where failing to provide a type argument for a generic type leads to the type being
implicitly specialized with `Unknown` by ty.

## Why is this bad?

`Unknown` is assignable to any type, so an omitted type argument can hide type errors elsewhere in
your code. For example, if a function is annotated as returning `list`, ty treats its return type as
`list[Unknown]`. ty therefore accepts the result as an argument to `str.join`, which expects an
iterable of strings, even if the function returns a list of integers at runtime:

```python
def user_ids() -> list:  # error: [missing-type-argument]
    return [1, 2, 3]


", ".join(user_ids())  # TypeError at runtime; not detected by ty
```

Specifying the element type lets ty catch the error at the call to `join`.

```python
def user_ids() -> list[int]:
    return [1, 2, 3]


", ".join(user_ids())  # error: [no-matching-overload]
```

Type arguments can be omitted for types that provide defaults for their type parameters:

```toml
[environment]
python-version = "3.13"
```

```python
from typing import reveal_type


class Box[T = int]:
    value: T


# no error: the default specialization of `Box` is `Box[int]`, not `Box[Unknown]`
def unbox(box: Box) -> int:
    reveal_type(box)  # revealed: Box[int]
    return box.value
```
