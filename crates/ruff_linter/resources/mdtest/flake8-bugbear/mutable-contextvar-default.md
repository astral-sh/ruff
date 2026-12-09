# `mutable-contextvar-default` (`B039`)

```toml
target-version = "py315"
lint.select = ["B039"]
```

## Mutable defaults

A `ContextVar` default is shared by contexts that have not set a value. Immutable literals and
recognized immutable constructors are not reported.

```py
from contextvars import ContextVar
from types import MappingProxyType
import re
import collections
import time

ContextVar("cv")
ContextVar("cv", default=())
ContextVar("cv", default=(1, 2, 3))
ContextVar("cv", default="foo")
ContextVar("cv", default=tuple())
ContextVar("cv", default=frozenset())
ContextVar("cv", default=MappingProxyType({}))
ContextVar("cv", default=re.compile("foo"))
ContextVar("cv", default=float(1))
ContextVar("cv", default=frozenset[str]())
ContextVar[frozenset[str]]("cv", default=frozenset[str]())
```

Mutable literals, comprehensions and constructor calls are reported. The range covers the default
expression, including a parameterized constructor.

```py
ContextVar("cv", default=[])  # snapshot: mutable-contextvar-default
ContextVar("cv", default={})  # snapshot: mutable-contextvar-default
ContextVar("cv", default=list())  # snapshot: mutable-contextvar-default
# error: [mutable-contextvar-default] "Do not use mutable data structures for `ContextVar` defaults"
ContextVar("cv", default=set())
# error: [mutable-contextvar-default] "Do not use mutable data structures for `ContextVar` defaults"
ContextVar("cv", default=dict())
# snapshot: mutable-contextvar-default
ContextVar("cv", default=[char for char in "foo"])
# snapshot: mutable-contextvar-default
ContextVar("cv", default={char for char in "foo"})
# snapshot: mutable-contextvar-default
ContextVar("cv", default={char: idx for idx, char in enumerate("foo")})
ContextVar("cv", default=collections.deque())  # snapshot: mutable-contextvar-default
ContextVar("cv", default=set[str]())  # snapshot: mutable-contextvar-default
ContextVar[set[str]]("cv", default=set[str]())  # snapshot: mutable-contextvar-default
```

```snapshot
error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:18:26
   |
18 | ContextVar("cv", default=[])  # snapshot: mutable-contextvar-default
   |                          ^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:19:26
   |
19 | ContextVar("cv", default={})  # snapshot: mutable-contextvar-default
   |                          ^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:20:26
   |
20 | ContextVar("cv", default=list())  # snapshot: mutable-contextvar-default
   |                          ^^^^^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:26:26
   |
26 | ContextVar("cv", default=[char for char in "foo"])
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:28:26
   |
28 | ContextVar("cv", default={char for char in "foo"})
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:30:26
   |
30 | ContextVar("cv", default={char: idx for idx, char in enumerate("foo")})
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:31:26
   |
31 | ContextVar("cv", default=collections.deque())  # snapshot: mutable-contextvar-default
   |                          ^^^^^^^^^^^^^^^^^^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:32:26
   |
32 | ContextVar("cv", default=set[str]())  # snapshot: mutable-contextvar-default
   |                          ^^^^^^^^^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:33:36
   |
33 | ContextVar[set[str]]("cv", default=set[str]())  # snapshot: mutable-contextvar-default
   |                                    ^^^^^^^^^^
help: Replace with `None`; initialize with `.set()``
```

Calls without a recognized immutable result are reported, including user-defined functions and
`time.time`. The known frozen-dictionary constructors are left unchanged.

```py
def bar() -> list[int]:
    return [1, 2, 3]


ContextVar("cv", default=bar())  # snapshot: mutable-contextvar-default
ContextVar("cv", default=time.time())  # snapshot: mutable-contextvar-default


def baz(): ...


# error: [mutable-contextvar-default] "Do not use mutable data structures for `ContextVar` defaults"
ContextVar("cv", default=baz())


ContextVar("cv", default=frozendict())
ContextVar("cv", default=frozendict.fromkeys(""))
```

```snapshot
error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:38:26
   |
38 | ContextVar("cv", default=bar())  # snapshot: mutable-contextvar-default
   |                          ^^^^^
help: Replace with `None`; initialize with `.set()``


error[B039]: Do not use mutable data structures for `ContextVar` defaults
  --> src/mdtest_snippet.py:39:26
   |
39 | ContextVar("cv", default=time.time())  # snapshot: mutable-contextvar-default
   |                          ^^^^^^^^^^^
help: Replace with `None`; initialize with `.set()``
```

## Additional immutable calls

The immutable-call list can be extended. `fastapi.Query` is then exempt, while an unrelated
`Depends` call is still reported.

```toml
target-version = "py315"
lint.select = ["B039"]
lint.flake8-bugbear.extend-immutable-calls = ["fastapi.Query"]
```

```py
from contextvars import ContextVar

from fastapi import Query

ContextVar("cv", default=Query(None))

from something_else import Depends

ContextVar("cv", default=Depends())  # snapshot: mutable-contextvar-default
```

```snapshot
error[B039]: Do not use mutable data structures for `ContextVar` defaults
 --> src/mdtest_snippet.py:9:26
  |
9 | ContextVar("cv", default=Depends())  # snapshot: mutable-contextvar-default
  |                          ^^^^^^^^^
help: Replace with `None`; initialize with `.set()``
```
