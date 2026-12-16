# `no-slots-in-namedtuple-subclass` (`SLOT002`)

```toml
target-version = "py315"
lint.select = ["SLOT002"]
```

## Named tuple bases

A subclass of a tuple created by `collections.namedtuple()` is reported if it lacks
`__slots__`.

```py
from collections import namedtuple
from enum import Enum
from typing import NamedTuple

class Bad(namedtuple("foo", ["str", "int"])):  # snapshot: no-slots-in-namedtuple-subclass
    pass
```

```snapshot
error[SLOT002]: Subclasses of `collections.namedtuple()` should define `__slots__`
 --> src/mdtest_snippet.py:5:7
  |
5 | class Bad(namedtuple("foo", ["str", "int"])):  # snapshot: no-slots-in-namedtuple-subclass
  |       ^^^
```

The call-based `typing.NamedTuple()` form produces a distinct diagnostic message.

```py
class UnusualButStillBad(NamedTuple("foo", [("x", int, "y", int)])):  # snapshot: no-slots-in-namedtuple-subclass
    pass
```

```snapshot
error[SLOT002]: Subclasses of call-based `typing.NamedTuple()` should define `__slots__`
 --> src/mdtest_snippet.py:7:7
  |
7 | class UnusualButStillBad(NamedTuple("foo", [("x", int, "y", int)])):  # snapshot: no-slots-in-namedtuple-subclass
  |       ^^^^^^^^^^^^^^^^^^
```

Defining `__slots__` suppresses the diagnostic for either factory.

```py
class UnusualButOkay(NamedTuple("foo", [("x", int, "y", int)])):  # ok
    __slots__ = ()

class Good(namedtuple("foo", ["str", "int"])):  # ok
    __slots__ = ("foo",)
```

A direct `NamedTuple` base and a named tuple combined with `Enum` are not reported.

```py
class Good(NamedTuple):  # ok
    pass

class Good(namedtuple("foo", ["str", "int"]), Enum):  # ok
    pass
```

Multiple factory bases still trigger the check; the first factory determines the message.
An additional `object` base is allowed and does not suppress the diagnostic.

```py
# error: [no-slots-in-namedtuple-subclass] "Subclasses of `collections.namedtuple()` should define `__slots__`"
class UnusualButStillBad(
    namedtuple("foo", ["str", "int"]), NamedTuple("foo", [("x", int, "y", int)])
):
    pass

# error: [no-slots-in-namedtuple-subclass] "Subclasses of `collections.namedtuple()` should define `__slots__`"
class UnusualButStillBad(namedtuple("foo", ["str", "int"]), object):
    pass
```
