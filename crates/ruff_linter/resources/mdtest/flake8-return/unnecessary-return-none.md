# `unnecessary-return-none` (`RET501`)

```toml
target-version = "py315"
lint.select = ["RET501"]
```

## Return paths

A function whose only return value is `None` can use a bare `return`.

```py
def x(y):
    if not y:
        return
    return None  # snapshot: unnecessary-return-none
```

```snapshot
error[RET501]: Do not explicitly `return None` in function if it is the only possible return value
 --> src/mdtest_snippet.py:4:5
  |
4 |     return None  # snapshot: unnecessary-return-none
  |     ^^^^^^^^^^^
help: Remove explicit `return None`
  |
3 |         return
  -     return None  # snapshot: unnecessary-return-none
4 +     return  # snapshot: unnecessary-return-none
5 | class BaseCache:
  |
```

The check accepts an annotation that also admits other values, reports a `-> None` method, and exempts properties.

```py
class BaseCache:
    def get(self, key: str) -> str | None:
        print(f"{key} not found")
        return None

    def get(self, key: str) -> None:
        print(f"{key} not found")
        # snapshot: unnecessary-return-none
        return None

    @property
    def prop(self) -> None:
        print("Property not found")
        return None
```

```snapshot
error[RET501]: Do not explicitly `return None` in function if it is the only possible return value
  --> src/mdtest_snippet.py:13:9
   |
13 |         return None
   |         ^^^^^^^^^^^
help: Remove explicit `return None`
   |
12 |         # snapshot: unnecessary-return-none
   -         return None
13 +         return
14 |
   |
```

Cached properties are exempt too.

```py
from functools import cached_property

class BaseCache2:
    @cached_property
    def prop(self) -> None:
        print("Property not found")
        return None
```

The other recognized property decorators are exempt.

```py
import abc
import enum
import types

class Baz:
    @abc.abstractproperty
    def prop2(self) -> None:
        print("Override me")
        return None

    @types.DynamicClassAttribute
    def prop3(self) -> None:
        print("Gotta make this a multiline function for it to be a meaningful test")
        return None

    @enum.property
    def prop4(self) -> None:
        print("I've run out of things to say")
        return None
```

When the expression contains a comment, removing it is unsafe ([#18774](https://github.com/astral-sh/ruff/issues/18774)).

<!-- fmt:off -->

```py
class _:
    def foo(bar):
        if not bar:
            return
        # snapshot: unnecessary-return-none
        return (
            None # comment
        )

```

<!-- fmt:on -->

```snapshot
error[RET501]: Do not explicitly `return None` in function if it is the only possible return value
  --> src/mdtest_snippet.py:50:9
   |
50 | /         return (
51 | |             None # comment
52 | |         )
   | |_________^
help: Remove explicit `return None`
   |
49 |         # snapshot: unnecessary-return-none
   -         return (
   -             None # comment
   -         )
50 +         return
   |
note: This is an unsafe fix and may change runtime behavior
```
