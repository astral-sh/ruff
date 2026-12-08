## What it does

Checks for type guard functions without a first non-self-like non-keyword-only non-variadic
parameter.

## Why is this bad?

Type narrowing functions must accept at least one positional argument (non-static methods must
accept another in addition to `self`/`cls`).

Extra parameters are allowed. They can affect the narrowed type but are not narrowing targets.

## Examples

```toml
[environment]
python-version = "3.13"
```

```python
from typing import TypeIs


# no parameter
def f() -> TypeIs[int]:  # error
    return True


# no positional arguments allowed
def f(*, v: object) -> TypeIs[int]:  # error
    return True


# expected variadic arguments
def f(*args: object) -> TypeIs[int]:  # error
    return True


class C:
    # only positional argument is `self`
    def f(self) -> TypeIs[int]:  # error
        return True
```

## Rule history

- v0.0.106: The checks for incompatible `TypeIs` narrowings moved to `disjoint-type-is-narrowing`
    and `suspicious-type-is-narrowing`.
