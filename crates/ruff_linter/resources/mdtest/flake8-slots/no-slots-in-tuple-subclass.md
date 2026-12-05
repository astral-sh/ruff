# `no-slots-in-tuple-subclass` (`SLOT001`)

```toml
target-version = "py315"
lint.select = ["SLOT001"]
```

## Built-in tuple

A subclass of `tuple` is reported unless it defines `__slots__`.

```py
class Bad(tuple):  # snapshot: no-slots-in-tuple-subclass
    pass
```

```snapshot
error[SLOT001]: Subclasses of `tuple` should define `__slots__`
 --> src/mdtest_snippet.py:1:7
  |
1 | class Bad(tuple):  # snapshot: no-slots-in-tuple-subclass
  |       ^^^
```

```py
class Good(tuple):  # ok
    __slots__ = ("foo",)
```

## `typing.Tuple`

The check also recognizes `typing.Tuple`, including a parameterized base.

```py
from typing import Tuple

class Bad(Tuple):  # error: 7 [no-slots-in-tuple-subclass] "Subclasses of `tuple` should define `__slots__`"
    pass

class Bad(Tuple[str, int, float]):  # error: 7 [no-slots-in-tuple-subclass] "Subclasses of `tuple` should define `__slots__`"
    pass

class Good(Tuple[str, int, float]):  # ok
    __slots__ = ("foo",)
```

## Qualified tuple

A parameterized `builtins.tuple` base is recognized as well. The diagnostic highlights
the complete class name.

```py
import builtins

class AlsoBad(builtins.tuple[int, int]):  # snapshot: no-slots-in-tuple-subclass
    pass
```

```snapshot
error[SLOT001]: Subclasses of `tuple` should define `__slots__`
 --> src/mdtest_snippet.py:3:7
  |
3 | class AlsoBad(builtins.tuple[int, int]):  # snapshot: no-slots-in-tuple-subclass
  |       ^^^^^^^
```
