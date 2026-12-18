# `unused-private-typed-dict` (`PYI049`)

```toml
target-version = "py315"
lint.select = ["PYI049"]
```

## TypedDict classes and assignments

A private `TypedDict` definition is reported when unused, for both class syntax and functional
syntax. Inheritance and annotation references count as uses.

```pyi
import sys
import typing
from typing import TypedDict

class _UnusedTypedDict(TypedDict):  # snapshot: unused-private-typed-dict
    foo: str
```

```snapshot
error[PYI049]: Private TypedDict `_UnusedTypedDict` is never used
 --> src/mdtest_snippet.pyi:5:7
  |
5 | class _UnusedTypedDict(TypedDict):  # snapshot: unused-private-typed-dict
  |       ^^^^^^^^^^^^^^^^
```

```pyi
# error: [unused-private-typed-dict] "Private TypedDict `_UnusedTypedDict2` is never used"
class _UnusedTypedDict2(typing.TypedDict):
    bar: int

class _UsedTypedDict(TypedDict):
    foo: bytes

class _CustomClass(_UsedTypedDict):
    bar: list[int]

if sys.version_info >= (3, 10):
    class _UsedTypedDict2(TypedDict):
        foo: int

else:
    class _UsedTypedDict2(TypedDict):
        foo: float

class _CustomClass2(_UsedTypedDict2):
    bar: list[int]

# snapshot: unused-private-typed-dict
_UnusedTypedDict3 = TypedDict("_UnusedTypedDict3", {"foo": int})
```

```snapshot
error[PYI049]: Private TypedDict `_UnusedTypedDict3` is never used
  --> src/mdtest_snippet.pyi:29:1
   |
29 | _UnusedTypedDict3 = TypedDict("_UnusedTypedDict3", {"foo": int})
   | ^^^^^^^^^^^^^^^^^
```

```pyi
_UsedTypedDict3 = TypedDict("_UsedTypedDict3", {"bar": bytes})

def uses_UsedTypedDict3(arg: _UsedTypedDict3) -> None: ...
```

## Class scope in stubs

In a stub, a private `TypedDict` nested in class scope is reported even when a method accesses it
through the containing class.

```pyi
from typing import TypedDict

class _CustomClass3:
    class _UnusedTypeDict4(TypedDict):  # snapshot: unused-private-typed-dict
        pass

    def method(self) -> None:
        _CustomClass3._UnusedTypeDict4()
```

```snapshot
error[PYI049]: Private TypedDict `_UnusedTypeDict4` is never used
 --> src/mdtest_snippet.pyi:4:11
  |
4 |     class _UnusedTypeDict4(TypedDict):  # snapshot: unused-private-typed-dict
  |           ^^^^^^^^^^^^^^^^
```
