# Moving imports needed at runtime (`TC004`)

```toml
target-version = "py315"
lint.select = ["TC004"]
```

Ruff reports a guarded import needed at runtime when no separate runtime import supplies the
binding. Its move fix is unsafe.

## Values used at runtime

### Module assignment

Assigning an imported value at module scope requires the import at runtime.

`flake8_type_checking/TC004_1.py`:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    # snapshot: runtime-import-in-type-checking-block
    from datetime import datetime
x = datetime
```

```snapshot
error[TC004]: Move import `datetime.datetime` out of type-checking block. Import is used for more than type hinting.
 --> src/flake8_type_checking/TC004_1.py:5:26
  |
5 |     from datetime import datetime
  |                          ^^^^^^^^
6 | x = datetime
  |     -------- Used at runtime here
help: Move out of type-checking block
  |
1 | from typing import TYPE_CHECKING
2 + from datetime import datetime
3 |
4 | if TYPE_CHECKING:
5 |     # snapshot: runtime-import-in-type-checking-block
  -     from datetime import datetime
6 +     pass
7 | x = datetime
  |
note: This is an unsafe fix and may change runtime behavior
```

### Function call

A function that calls an imported class needs that class available at runtime.

`flake8_type_checking/TC004_2.py`:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    # snapshot: runtime-import-in-type-checking-block
    from datetime import date


def example():
    return date()
```

```snapshot
error[TC004]: Move import `datetime.date` out of type-checking block. Import is used for more than type hinting.
 --> src/flake8_type_checking/TC004_2.py:5:26
  |
5 |     from datetime import date
  |                          ^^^^
  |
 ::: src/flake8_type_checking/TC004_2.py:9:12
  |
9 |     return date()
  |            ---- Used at runtime here
help: Move out of type-checking block
  |
1 | from typing import TYPE_CHECKING
2 + from datetime import date
3 |
4 | if TYPE_CHECKING:
5 |     # snapshot: runtime-import-in-type-checking-block
  -     from datetime import date
6 +     pass
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

### Exported name

An imported name listed in `__all__` is treated as a runtime use.

`flake8_type_checking/TC004_11.py`:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    # snapshot: runtime-import-in-type-checking-block
    from typing import List

__all__ = ("List",)
```

```snapshot
error[TC004]: Move import `typing.List` out of type-checking block. Import is used for more than type hinting.
 --> src/flake8_type_checking/TC004_11.py:5:24
  |
5 |     from typing import List
  |                        ^^^^
6 |
7 | __all__ = ("List",)
  |            ------ Used at runtime here
help: Move out of type-checking block
  |
1 | from typing import TYPE_CHECKING
2 + from typing import List
3 |
4 | if TYPE_CHECKING:
5 |     # snapshot: runtime-import-in-type-checking-block
  -     from typing import List
6 +     pass
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

### Type alias value

A `TypeAlias` assignment evaluates its value at runtime even with postponed annotations.

`flake8_type_checking/TC004_12.py`:

```py
from __future__ import annotations

from typing import Any, TYPE_CHECKING, TypeAlias

if TYPE_CHECKING:
    # snapshot: runtime-import-in-type-checking-block
    from collections.abc import Callable

AnyCallable: TypeAlias = Callable[..., Any]
```

```snapshot
error[TC004]: Move import `collections.abc.Callable` out of type-checking block. Import is used for more than type hinting.
 --> src/flake8_type_checking/TC004_12.py:7:33
  |
7 |     from collections.abc import Callable
  |                                 ^^^^^^^^
8 |
9 | AnyCallable: TypeAlias = Callable[..., Any]
  |                          -------- Used at runtime here
help: Move out of type-checking block
  |
3 | from typing import Any, TYPE_CHECKING, TypeAlias
4 + from collections.abc import Callable
5 |
6 | if TYPE_CHECKING:
7 |     # snapshot: runtime-import-in-type-checking-block
  -     from collections.abc import Callable
8 +     pass
9 |
  |
note: This is an unsafe fix and may change runtime behavior
```

### Type-checking guard from typing_extensions

Ruff recognizes a type-checking guard imported from `typing_extensions` and reports the value used
in the function body.

`flake8_type_checking/TC004_17.py`:

```py
from __future__ import annotations

from typing_extensions import TYPE_CHECKING

if TYPE_CHECKING:
    # snapshot: runtime-import-in-type-checking-block
    from pandas import DataFrame


def example() -> DataFrame:
    x = DataFrame()
```

```snapshot
error[TC004]: Move import `pandas.DataFrame` out of type-checking block. Import is used for more than type hinting.
  --> src/flake8_type_checking/TC004_17.py:7:24
   |
 7 |     from pandas import DataFrame
   |                        ^^^^^^^^^
   |
  ::: src/flake8_type_checking/TC004_17.py:11:9
   |
11 |     x = DataFrame()
   |         --------- Used at runtime here
help: Move out of type-checking block
  |
3 | from typing_extensions import TYPE_CHECKING
4 + from pandas import DataFrame
5 |
6 | if TYPE_CHECKING:
7 |     # snapshot: runtime-import-in-type-checking-block
  -     from pandas import DataFrame
8 +     pass
9 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## References that stay within the type-checking context

### Binding inside the guard

An assignment inside the guarded block does not require the import outside that block.

`flake8_type_checking/TC004_3.py`:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import Any

    CustomType = Any
```

### Import in a nested scope

A separate import inside the function supplies its runtime reference.

`flake8_type_checking/TC004_6.py`:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pandas import DataFrame


def example():
    from pandas import DataFrame

    x = DataFrame
```

### Annotation with postponed evaluation

Names used only in postponed annotations can remain guarded.

`flake8_type_checking/TC004_7.py`:

```py
from __future__ import annotations
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import AsyncIterator, List


class Example:
    async def example(self) -> AsyncIterator[List[str]]:
        yield 0
```

### Annotation through typing_extensions

A name used only in a postponed annotation remains guarded when the guard comes from
`typing_extensions`.

`flake8_type_checking/TC004_16.py`:

```py
from __future__ import annotations

from typing_extensions import TYPE_CHECKING

if TYPE_CHECKING:
    from pandas import DataFrame


def example() -> DataFrame:
    pass
```

### Alias inside the guard

A type alias defined inside the guard and used only in a postponed annotation does not require
its imports at runtime.

`flake8_type_checking/TC004_13.py`:

```py
from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import Final, Literal, TypeAlias

    RatingKey: TypeAlias = Literal["good", "fair", "poor"]

RATING_KEYS: Final[tuple[RatingKey, ...]] = ("good", "fair", "poor")
```

## Annotation contexts

### Variadic and module annotations

Variadic parameter and module annotations do not require these guarded names at runtime on Python
3.15.

`flake8_type_checking/TC004_4.py`:

```py
from typing import TYPE_CHECKING, Type

if TYPE_CHECKING:
    from typing import Any


def example(*args: Any, **kwargs: Any):
    return


my_type: Type[Any] | Any
```

### Parameter kinds

Positional-only, ordinary, and keyword-only parameter annotations are all deferred.

`flake8_type_checking/TC004_5.py`:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import List, Sequence, Set


def example(a: List[int], /, b: Sequence[int], *, c: Set[int]):
    return
```

### Quoted type arguments

Quoted type arguments do not require the guarded import at runtime.

`flake8_type_checking/TC004_8.py`:

```py
from typing import TYPE_CHECKING
from weakref import WeakKeyDictionary

if TYPE_CHECKING:
    from typing import Any

d = WeakKeyDictionary["Any", "Any"]()
```

### Annotations at different scopes

Module, class, and function-local annotations do not require the imported types at runtime.

`flake8_type_checking/TC004_9.py`:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import Tuple, List, Dict

x: Tuple


class C:
    x: List


def f():
    x: Dict
```

### Explicit future annotations

The same annotations remain type-only with an explicit future import.

`flake8_type_checking/TC004_10.py`:

```py
from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import Tuple, List, Dict

x: Tuple


class C:
    x: List


def f():
    x: Dict
```

### PEP 695 aliases and bounds

Deferred type aliases and type-parameter bounds do not by themselves create a runtime use of the
guarded import.

`flake8_type_checking/TC004_15.py`:

```py
from __future__ import annotations

from collections.abc import Callable
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .foo import Record

type RecordOrThings = Record | int | str
type RecordCallback[R: Record] = Callable[[R], None]


def process_record[R: Record](record: R) -> None: ...


class RecordContainer[R: Record]:
    def add_record(self, record: R) -> None: ...
```

## Stub source

### Unconditional stub import

A normal import in a stub does not originate inside a type-checking block.

`flake8_type_checking/TC004_14.pyi`:

```pyi
from typing import Tuple

x: Tuple
```

## Runtime-evaluated base classes

```toml
target-version = "py315"
lint.select = ["TC004"]
[lint.flake8-type-checking.runtime-evaluated-base-classes]
"pydantic.BaseModel" = "required"
"sqlalchemy.orm.DeclarativeBase" = "ambiguous"
```

### Required model annotations

Annotations on classes derived from a configured required base need their imports at runtime;
unrelated base classes do not make their annotations runtime-required.

`flake8_type_checking/runtime_evaluated_base_classes_1.py`:

```py
from __future__ import annotations

import pathlib
from typing import TYPE_CHECKING

import pydantic
from pydantic import BaseModel

if TYPE_CHECKING:
    import datetime  # snapshot: runtime-import-in-type-checking-block
    from array import array  # snapshot: runtime-import-in-type-checking-block

    import pandas  # snapshot: runtime-import-in-type-checking-block
    import pyproj


class A(pydantic.BaseModel):
    x: datetime.datetime


class B(BaseModel):
    x: pandas.DataFrame


class C(BaseModel):
    x: pathlib.Path


class E:
    pass


class F(E):
    x: pyproj.Transformer


class G(BaseModel):
    x: array
```

```snapshot
error[TC004]: Move import `datetime` out of type-checking block. Import is used for more than type hinting.
  --> src/flake8_type_checking/runtime_evaluated_base_classes_1.py:10:12
   |
10 |     import datetime  # snapshot: runtime-import-in-type-checking-block
   |            ^^^^^^^^
   |
  ::: src/flake8_type_checking/runtime_evaluated_base_classes_1.py:18:8
   |
18 |     x: datetime.datetime
   |        -------- Used at runtime here
help: Move out of type-checking block
   |
7  | from pydantic import BaseModel
8  + import datetime
9  |
10 | if TYPE_CHECKING:
   -     import datetime  # snapshot: runtime-import-in-type-checking-block
11 |     from array import array  # snapshot: runtime-import-in-type-checking-block
   |
note: This is an unsafe fix and may change runtime behavior

error[TC004]: Move import `array.array` out of type-checking block. Import is used for more than type hinting.
  --> src/flake8_type_checking/runtime_evaluated_base_classes_1.py:11:23
   |
11 |     from array import array  # snapshot: runtime-import-in-type-checking-block
   |                       ^^^^^
   |
  ::: src/flake8_type_checking/runtime_evaluated_base_classes_1.py:38:8
   |
38 |     x: array
   |        ----- Used at runtime here
help: Move out of type-checking block
   |
7  | from pydantic import BaseModel
8  + from array import array
9  |
10 | if TYPE_CHECKING:
11 |     import datetime  # snapshot: runtime-import-in-type-checking-block
   -     from array import array  # snapshot: runtime-import-in-type-checking-block
12 |
   |
note: This is an unsafe fix and may change runtime behavior

error[TC004]: Move import `pandas` out of type-checking block. Import is used for more than type hinting.
  --> src/flake8_type_checking/runtime_evaluated_base_classes_1.py:13:12
   |
13 |     import pandas  # snapshot: runtime-import-in-type-checking-block
   |            ^^^^^^
   |
  ::: src/flake8_type_checking/runtime_evaluated_base_classes_1.py:22:8
   |
22 |     x: pandas.DataFrame
   |        ------ Used at runtime here
help: Move out of type-checking block
   |
7  | from pydantic import BaseModel
8  + import pandas
9  |
--------------------------------------------------------------------------------
13 |
   -     import pandas  # snapshot: runtime-import-in-type-checking-block
14 |     import pyproj
   |
note: This is an unsafe fix and may change runtime behavior
```

## Runtime-evaluated decorators

```toml
target-version = "py315"
lint.select = ["TC004"]
[lint.flake8-type-checking.runtime-evaluated-decorators]
"attrs.define" = "required"
"attrs.frozen" = "required"
"pydantic.validate_call" = "required"
"sqlalchemy.orm.declared_attr" = "ambiguous"
```

### Required decorated classes

Configured decorators make the decorated class annotations runtime-required, including when the
decorator is called. An unconfigured decorator does not.

`flake8_type_checking/runtime_evaluated_decorators_1.py`:

```py
from __future__ import annotations

import pathlib
from typing import TYPE_CHECKING

import attrs
from attrs import frozen

import numpy

if TYPE_CHECKING:
    import datetime  # snapshot: runtime-import-in-type-checking-block
    from array import array  # snapshot: runtime-import-in-type-checking-block

    import pandas  # snapshot: runtime-import-in-type-checking-block
    import pyproj


@attrs.define(auto_attribs=True)
class A:
    x: datetime.datetime


@attrs.define
class B:
    x: pandas.DataFrame


@frozen(auto_attribs=True)
class C:
    x: pathlib.Path


@frozen
class D:
    x: array


@dataclass
class E:
    x: pyproj.Transformer


@attrs.define
class F:
    x: numpy.ndarray
```

```snapshot
error[TC004]: Move import `datetime` out of type-checking block. Import is used for more than type hinting.
  --> src/flake8_type_checking/runtime_evaluated_decorators_1.py:12:12
   |
12 |     import datetime  # snapshot: runtime-import-in-type-checking-block
   |            ^^^^^^^^
   |
  ::: src/flake8_type_checking/runtime_evaluated_decorators_1.py:21:8
   |
21 |     x: datetime.datetime
   |        -------- Used at runtime here
help: Move out of type-checking block
   |
9  | import numpy
10 + import datetime
11 |
12 | if TYPE_CHECKING:
   -     import datetime  # snapshot: runtime-import-in-type-checking-block
13 |     from array import array  # snapshot: runtime-import-in-type-checking-block
   |
note: This is an unsafe fix and may change runtime behavior

error[TC004]: Move import `array.array` out of type-checking block. Import is used for more than type hinting.
  --> src/flake8_type_checking/runtime_evaluated_decorators_1.py:13:23
   |
13 |     from array import array  # snapshot: runtime-import-in-type-checking-block
   |                       ^^^^^
   |
  ::: src/flake8_type_checking/runtime_evaluated_decorators_1.py:36:8
   |
36 |     x: array
   |        ----- Used at runtime here
help: Move out of type-checking block
   |
9  | import numpy
10 + from array import array
11 |
12 | if TYPE_CHECKING:
13 |     import datetime  # snapshot: runtime-import-in-type-checking-block
   -     from array import array  # snapshot: runtime-import-in-type-checking-block
14 |
   |
note: This is an unsafe fix and may change runtime behavior

error[TC004]: Move import `pandas` out of type-checking block. Import is used for more than type hinting.
  --> src/flake8_type_checking/runtime_evaluated_decorators_1.py:15:12
   |
15 |     import pandas  # snapshot: runtime-import-in-type-checking-block
   |            ^^^^^^
   |
  ::: src/flake8_type_checking/runtime_evaluated_decorators_1.py:26:8
   |
26 |     x: pandas.DataFrame
   |        ------ Used at runtime here
help: Move out of type-checking block
   |
9  | import numpy
10 + import pandas
11 |
--------------------------------------------------------------------------------
15 |
   -     import pandas  # snapshot: runtime-import-in-type-checking-block
16 |     import pyproj
   |
note: This is an unsafe fix and may change runtime behavior
```

### Function-local annotation

A function-local variable annotation remains unevaluated even when the function has a configured
runtime-evaluated decorator.

`flake8_type_checking/runtime_evaluated_decorators_5.py`:

```py
from pydantic import validate_call

TYPE_CHECKING = False
if TYPE_CHECKING:
    from .foo import Foo


@validate_call
def baz() -> None:
    x: Foo = ...
```

## Imports in an `elif TYPE_CHECKING:` clause

```toml
target-version = "py315"
lint.select = ["TC004"]
```

An import in an `elif TYPE_CHECKING:` clause is a type-checking import, so it is
reported when the imported name is used at runtime.

```py
from typing import TYPE_CHECKING

if False:
    pass
elif TYPE_CHECKING:
    # error: [runtime-import-in-type-checking-block] "Move import `os` out of type-checking block. Import is used for more than type hinting."
    import os

print(os.getcwd())
```

## Preview guarded exports with module `__getattr__`

```toml
target-version = "py315"
lint.select = ["TC"]
lint.preview = true
```

Guarded names listed in `__all__` are accepted when the other branch defines module `__getattr__`.

```py
from __future__ import annotations

TYPE_CHECKING = False
if TYPE_CHECKING:
    from typing import Any, Literal, Never, Self
else:

    def __getattr__(name: str):
        pass


__all__ = ["TYPE_CHECKING", "Any", "Literal", "Never", "Self"]
```

## Quoted references that need an escape sequence

```toml
target-version = "py313"
lint.select = ["TC004"]

[lint.flake8-type-checking]
quote-annotations = true
```

With `lint.flake8-type-checking.quote-annotations` enabled, an import inside an `if TYPE_CHECKING:`
block that is used at runtime can be kept in place by quoting its runtime references instead of
moving the import out of the block. Quoting `Type[Literal["\n"]]` leaves an escape sequence in the
forward reference, which tools like ty can't analyze. A single fix quotes every runtime reference,
so the whole fix is display-only.

```py
from typing import TYPE_CHECKING, Literal

if TYPE_CHECKING:
    from third_party import Type  # snapshot: runtime-import-in-type-checking-block

def f(x: Type[int]): ...
def g(x: Type[Literal["\n"]]): ...
```

```snapshot
error[TC004]: Quote references to `third_party.Type`. Import is in a type-checking block.
 --> src/mdtest_snippet.py:4:29
  |
4 |     from third_party import Type  # snapshot: runtime-import-in-type-checking-block
  |                             ^^^^
5 |
6 | def f(x: Type[int]): ...
  |          ---- Used at runtime here
help: Quote references
  |
5 |
  - def f(x: Type[int]): ...
  - def g(x: Type[Literal["\n"]]): ...
6 + def f(x: "Type[int]"): ...
7 + def g(x: "Type[Literal['\\n']]"): ...
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```
