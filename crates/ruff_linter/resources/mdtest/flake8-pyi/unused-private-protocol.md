# `unused-private-protocol` (`PYI046`)

```toml
target-version = "py315"
lint.select = ["PYI046"]
```

## Private protocols

Unused private protocols are reported, including qualified and generic protocol bases.

```pyi
import typing
from typing import Protocol, TypeVar

class _Foo(object, Protocol):  # snapshot: unused-private-protocol
    bar: int
```

```snapshot
error[PYI046]: Private protocol `_Foo` is never used
 --> src/mdtest_snippet.pyi:4:7
  |
4 | class _Foo(object, Protocol):  # snapshot: unused-private-protocol
  |       ^^^^
```

```pyi
# error: [unused-private-protocol] "Private protocol `_Bar` is never used"
class _Bar(typing.Protocol):
    bar: int

_T = TypeVar("_T")

class _Baz(Protocol[_T]):  # snapshot: unused-private-protocol
    x: _T
```

```snapshot
error[PYI046]: Private protocol `_Baz` is never used
  --> src/mdtest_snippet.pyi:12:7
   |
12 | class _Baz(Protocol[_T]):  # snapshot: unused-private-protocol
   |       ^^^^
```

Protocols referenced by annotations are accepted.

```pyi
class _UsedPrivateProtocol(Protocol):
    bar: int

class _UsedGenericPrivateProtocol(Protocol[_T]):
    x: _T

def uses_some_private_protocols(
    arg: _UsedPrivateProtocol, arg2: _UsedGenericPrivateProtocol[int]
) -> None: ...
```
