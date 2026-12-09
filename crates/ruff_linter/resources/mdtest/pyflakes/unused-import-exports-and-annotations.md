# Imports in exports and annotations (`F401`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Exports

A module-level `__all__` entry or an expression used to construct it can use an import.

### List of export names

```py
import foo

__all__ = ["foo"]
```

### Tuple of export names

```py
import foo

__all__ = ("foo",)
```

### Exported attribute

```py
from foo import bar

__all__ = [bar.__name__]
```

### Exported name expression

```py
from foo import bar

__all__ = [bar]
```

### Concatenated export attributes

```py
from foo import bar
from bar import baz

__all__ = [bar.__name__] + [baz.__name__]
```

### Mixed string and attribute exports

```py
from foo import bar
from foo import baz

__all__ = ["bar", baz.__name__]
```

## Type alias annotations

Imports referenced by a type alias or its annotation are treated as used.

### Direct type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar

bar: TypeAlias = Bar
```

### Quoted type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar

bar: TypeAlias = "Bar"
```

### Class type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar


class A:
    bar: TypeAlias = Bar
```

### Quoted class type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar


class A:
    bar: TypeAlias = "Bar"
```

### TypeAlias annotation only

```py
from typing_extensions import TypeAlias

bar: TypeAlias
```

## Annotations on imports

Annotating an imported binding can use another imported name as its annotation.

### Annotated imported binding

```py
from a import b, c

b: c
print(b)
```

## Uses under postponed annotations

Names in annotations count as uses under `from __future__ import annotations`, including quoted
annotations and class self-references. Ruff still reports an unused imported alias and an undefined
annotation name.

```toml
target-version = "py315"
lint.select = ["F401", "F821"]
```

```py
from __future__ import annotations

from dataclasses import dataclass
from typing import Callable, List, Tuple, Optional, Sequence

from models import (
    Fruit,
    # snapshot: unused-import
    Nut,
)


@dataclass
class Foo:
    x: int
    y: int

    @classmethod
    def a(cls) -> Foo:
        return cls(x=0, y=0)

    @classmethod
    def b(cls) -> "Foo":
        return cls(x=0, y=0)

    @classmethod
    # snapshot: undefined-name
    def c(cls) -> Bar:
        return cls(x=0, y=0)

    @classmethod
    def d(cls) -> Fruit:
        return cls(x=0, y=0)


def f(x: int) -> List[int]:
    y = List[int]()
    y.append(x)
    return y


x: Tuple[int, ...] = (1, 2)


def f(param: "Optional[Callable]" = None) -> "None":
    pass


def f(param: Optional["Sequence"] = None) -> "None":
    pass
```

```snapshot
error[F401]: `models.Nut` imported but unused
 --> src/mdtest_snippet.py:9:5
  |
9 |     Nut,
  |     ^^^
help: Remove unused import: `models.Nut`
  |
7 |     Fruit,
  -     # snapshot: unused-import
  -     Nut,
8 | )
  |


error[F821]: Undefined name `Bar`
  --> src/mdtest_snippet.py:28:19
   |
28 |     def c(cls) -> Bar:
   |                   ^^^
```
