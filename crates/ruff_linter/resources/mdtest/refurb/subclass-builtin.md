# `subclass-builtin` (`FURB189`)

```toml
[lint]
preview = true
select = ["FURB189"]
```

## Stub files

Subclassing a builtin in a stub must be allowed so the stub can faithfully represent the runtime
implementation.

```pyi
class D(dict): ...
class L(list): ...
class S(str): ...
class SubscriptDict(dict[str, str]): ...
class SubscriptList(list[str]): ...
```

## Builtin subclasses

Direct subclasses of selected builtin containers and strings can use their `collections` counterparts. Multiple inheritance and unrelated builtins are accepted.

```toml
target-version = "py315"
lint.select = ["FURB189"]
lint.preview = true
```

```py
# setup
from enum import Enum, EnumMeta
from collections import UserList as UL


class SetOnceMappingMixin:
    __slots__ = ()

    def __setitem__(self, key, value):
        if key in self:
            raise KeyError(str(key) + " already set")
        return super().__setitem__(key, value)


class CaseInsensitiveEnumMeta(EnumMeta):
    pass
```

```py
# snapshot: subclass-builtin # positives
class D(dict):
    pass
```

```snapshot
error[FURB189]: Subclassing `dict` can be error prone, use `collections.UserDict` instead
  --> src/mdtest_snippet.py:18:9
   |
18 | class D(dict):
   |         ^^^^
help: Replace with `collections.UserDict`
   |
2  | from enum import Enum, EnumMeta
   - from collections import UserList as UL
3  + from collections import UserList as UL, UserDict
4  |
--------------------------------------------------------------------------------
17 | # snapshot: subclass-builtin # positives
   - class D(dict):
18 + class D(UserDict):
19 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subclass-builtin
class L(list):
    pass
```

```snapshot
error[FURB189]: Subclassing `list` can be error prone, use `collections.UserList` instead
  --> src/mdtest_snippet.py:21:9
   |
21 | class L(list):
   |         ^^^^
help: Replace with `collections.UserList`
   |
20 | # snapshot: subclass-builtin
   - class L(list):
21 + class L(UL):
22 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subclass-builtin
class S(str):
    pass
```

```snapshot
error[FURB189]: Subclassing `str` can be error prone, use `collections.UserString` instead
  --> src/mdtest_snippet.py:24:9
   |
24 | class S(str):
   |         ^^^
help: Replace with `collections.UserString`
   |
2  | from enum import Enum, EnumMeta
   - from collections import UserList as UL
3  + from collections import UserList as UL, UserString
4  |
--------------------------------------------------------------------------------
23 | # snapshot: subclass-builtin
   - class S(str):
24 + class S(UserString):
25 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subclass-builtin
class SubscriptDict(dict[str, str]):
    pass
```

```snapshot
error[FURB189]: Subclassing `dict` can be error prone, use `collections.UserDict` instead
  --> src/mdtest_snippet.py:27:21
   |
27 | class SubscriptDict(dict[str, str]):
   |                     ^^^^
help: Replace with `collections.UserDict`
   |
2  | from enum import Enum, EnumMeta
   - from collections import UserList as UL
3  + from collections import UserList as UL, UserDict
4  |
--------------------------------------------------------------------------------
26 | # snapshot: subclass-builtin
   - class SubscriptDict(dict[str, str]):
27 + class SubscriptDict(UserDict[str, str]):
28 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subclass-builtin
class SubscriptList(list[str]):
    pass
```

```snapshot
error[FURB189]: Subclassing `list` can be error prone, use `collections.UserList` instead
  --> src/mdtest_snippet.py:30:21
   |
30 | class SubscriptList(list[str]):
   |                     ^^^^
help: Replace with `collections.UserList`
   |
29 | # snapshot: subclass-builtin
   - class SubscriptList(list[str]):
30 + class SubscriptList(UL[str]):
31 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# currently not detected
class SetOnceDict(SetOnceMappingMixin, dict):
    pass


# negatives
class C:
    pass


class I(int):
    pass


class ActivityState(str, Enum, metaclass=CaseInsensitiveEnumMeta):
    """Activity state. This is an optional property and if not provided, the state will be Active by
    default.
    """

    ACTIVE = "Active"
    INACTIVE = "Inactive"
```
