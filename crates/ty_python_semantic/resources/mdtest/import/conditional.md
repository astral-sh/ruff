# Conditional imports

## Maybe unbound

`maybe_unbound.py`:

```py
def coinflip() -> bool:
    return True

if coinflip():
    y = 3

x = y  # error: [possibly-unresolved-reference]

# revealed: Literal[3]
reveal_type(x)

# revealed: Literal[3]
# error: [possibly-unresolved-reference]
reveal_type(y)
```

```py
# error: [possibly-missing-import] "Member `y` of module `maybe_unbound` may be missing"
from maybe_unbound import x, y

reveal_type(x)  # revealed: Literal[3]
reveal_type(y)  # revealed: Literal[3]
```

## Maybe unbound annotated

`maybe_unbound_annotated.py`:

```py
def coinflip() -> bool:
    return True

if coinflip():
    y: int = 3

x = y  # error: [possibly-unresolved-reference]

# revealed: Literal[3]
reveal_type(x)

# revealed: Literal[3]
# error: [possibly-unresolved-reference]
reveal_type(y)
```

Importing an annotated name prefers the declared type over the inferred type:

```py
# error: [possibly-missing-import] "Member `y` of module `maybe_unbound_annotated` may be missing"
from maybe_unbound_annotated import x, y

reveal_type(x)  # revealed: Literal[3]
reveal_type(y)  # revealed: int
```

## Maybe undeclared

Importing a possibly undeclared name still gives us its declared type:

`maybe_undeclared.py`:

```py
def coinflip() -> bool:
    return True

if coinflip():
    x: int
```

```py
from maybe_undeclared import x

reveal_type(x)  # revealed: int
```

## Reimport

`c.py`:

```py
def f(): ...
```

`b.py`:

```py
def coinflip() -> bool:
    return True

if coinflip():
    from c import f
else:
    def f(): ...
```

```py
from b import f

# TODO: We should disambiguate in such cases between `b.f` and `c.f`.
reveal_type(f)  # revealed: (def f() -> Unknown) | (def f() -> Unknown)
```

## Reimport with stub declaration

When we have a declared type in one path and only an inferred-from-definition type in the other, we
should still be able to unify those:

`c.pyi`:

```pyi
x: int
```

`b.py`:

```py
def coinflip() -> bool:
    return True

if coinflip():
    from c import x
else:
    x = 1
```

```py
from b import x

reveal_type(x)  # revealed: int
```

## Unconditional calls during module initialization

Importers assume the module finished initializing. Within the module, we still check the call and
treat later statements as unreachable.

`source.py`:

```py
from typing_extensions import Never

def stop(message: str) -> Never:
    raise RuntimeError(message)

def answer() -> int:
    return 42

stop(0)  # error: [invalid-argument-type]
reveal_type(answer)  # revealed: Never

def later() -> str:
    return "later"
```

`facade.py`:

```py
from source import later
```

```py
import source
from source import answer
from facade import later

reveal_type(answer)  # revealed: def answer() -> int
reveal_type(source.later)  # revealed: def later() -> str
reveal_type(later)  # revealed: def later() -> str
```

## A call that prevents one branch from exporting its bindings

Only the branch that completes normally contributes bindings and declarations.

`source.py`:

```py
import sys

value = 1
kept = 2
if input():
    value = "bad"
    del kept
    missing = 3
    declared: str = "bad"
    sys.exit()
else:
    declared: int = 4
```

```py
from source import value, kept, declared
from source import missing  # error: [missing-module-member]

reveal_type(value)  # revealed: Literal[1]
reveal_type(kept)  # revealed: Literal[2]
reveal_type(declared)  # revealed: int
```

## A suppressed exception

The module can finish initializing even though the call never returns.

`source.py`:

```py
import sys
from contextlib import suppress

value = 1
with suppress(SystemExit):
    sys.exit()
    value = 2
```

```py
from source import value

reveal_type(value)  # revealed: Literal[1]
```

## An assertion inferred to always fail

An unrelated assertion doesn't change which class the module exports. See
[ty#1709](https://github.com/astral-sh/ty/issues/1709).

`source.py`:

```py
class Container:
    instance: "Container"

class Destination: ...

assert Container.instance is None
reveal_type(Destination)  # revealed: Never
```

```py
from source import Destination

def connect(destination: Destination): ...  # ok

reveal_type(Destination)  # revealed: <class 'Destination'>
```

## Platform checks during initialization

A successful import implies that the guard against unsupported platforms passed. We still evaluate
platform checks that select between exports.

```toml
[environment]
python-platform = "linux"
```

`source.py`:

```py
import sys

if sys.platform == "win32":
    windows_only = 1

match sys.platform:
    case "win32":  # error: [unreachable-case]
        platform = "windows"
    case _:
        platform = "other"

if sys.platform != "win32":
    raise ImportError

value = 2
```

```py
from source import platform, value
from source import windows_only  # error: [missing-module-member]

reveal_type(platform)  # revealed: Literal["other"]
reveal_type(value)  # revealed: Literal[2]
```

## Narrowing an export

`source.py`:

```py
def read() -> str | None:
    return None

value = read()
if value is None:
    raise ValueError
```

```py
from source import value

reveal_type(value)  # revealed: str
```

## Exports defined inside a while loop

Knowing that the loop finished doesn't tell us whether its body ran at all.

`source.py`:

```py
while input():
    value = 1
    declared: int = 2
```

```py
from source import value  # error: [possibly-missing-import]
from source import declared  # error: [possibly-missing-import]
```
