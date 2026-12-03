# `no-slots-in-str-subclass` (`SLOT000`)

```toml
target-version = "py315"
lint.select = ["SLOT000"]
```

## String subclasses

A subclass of `str` is reported when it does not define `__slots__`.

```py
class Bad(str):  # snapshot: no-slots-in-str-subclass
    pass
```

```snapshot
error[SLOT000]: Subclasses of `str` should define `__slots__`
 --> src/mdtest_snippet.py:1:7
  |
1 | class Bad(str):  # snapshot: no-slots-in-str-subclass
  |       ^^^
```

Defining `__slots__` suppresses the diagnostic.

```py
class Good(str):  # ok
    __slots__ = ["foo"]
```

## Enum subclasses

Enumerations are exempt, including subclasses of a custom enum, with or without an
explicit `__slots__` definition.

```py
from enum import Enum

class Fine(str, Enum):  # ok
    __slots__ = ["foo"]

class SubEnum(Enum):
    pass

class Ok(str, SubEnum):  # ok
    pass
```
