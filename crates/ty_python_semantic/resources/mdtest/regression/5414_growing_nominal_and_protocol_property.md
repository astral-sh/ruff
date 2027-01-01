# Growing nominal class and protocol properties

Checking a nominal class whose property type grows recursively against a protocol whose property
type also grows recursively must terminate instead of overflowing the stack.

This is a regression test for <https://github.com/astral-sh/ty/issues/5414>.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Protocol

class P[T](Protocol):
    @property
    def y(self) -> "P[P[T]]": ...

class C[T]:
    @property
    def y(self) -> "C[C[T]]":
        raise NotImplementedError

def f(c: C[int]) -> P[int]:
    return c  # error: [invalid-explicit-return]
```
