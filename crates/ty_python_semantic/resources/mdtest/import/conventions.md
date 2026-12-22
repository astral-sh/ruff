# Import conventions

This document describes the conventions for importing symbols.

Reference:

- <https://typing.python.org/en/latest/spec/distributing.html#import-conventions>

## Builtins scope

When looking up for a name, ty will fallback to using the builtins scope if the name is not found in
the global scope. The `builtins.pyi` file, that will be used to resolve any symbol in the builtins
scope, contains multiple symbols from other modules (e.g., `typing`) but those are not re-exported.

```py
# These symbols are being imported in `builtins.pyi` but shouldn't be considered as being
# available in the builtins scope.

# error: "Name `Literal` used when not defined"
reveal_type(Literal)  # revealed: Unknown

# error: "Name `sys` used when not defined"
reveal_type(sys)  # revealed: Unknown
```

## Builtins import

Similarly, trying to import the symbols from the builtins module which aren't re-exported should
also raise an error.

```py
# error: "Module `builtins` has no member `Literal`"
# error: "Module `builtins` has no member `sys`"
from builtins import Literal, sys

reveal_type(Literal)  # revealed: Unknown
reveal_type(sys)  # revealed: Unknown

# error: "Module `math` has no member `Iterable`"
from math import Iterable

reveal_type(Iterable)  # revealed: Unknown
```

## Implicit re-exports in runtime modules

By default, names imported in a `.py` file are available to other modules without an explicit
re-export.

`api.py`:

```py
import math
```

`main.py`:

```py
import api
from api import math

reveal_type(math)  # revealed: <module 'math'>
reveal_type(api.math)  # revealed: <module 'math'>
```

## Checking for implicit re-exports

```toml
[rules]
implicit-reexport = "error"
```

### Named imports and module attributes

The rule reports uses of implicitly re-exported names while preserving their types.

`models.py`:

```py
class User: ...
```

`api.py`:

```py
import models
from models import User
```

`main.py`:

```py
import api

# snapshot: implicit-reexport
from api import User
from api import models as data  # error: [implicit-reexport]

reveal_type(User)  # revealed: <class 'User'>
reveal_type(data)  # revealed: <module 'models'>
# error: [implicit-reexport]
reveal_type(api.User)  # revealed: <class 'User'>

def make_user() -> api.User:  # error: [implicit-reexport]
    return User()
```

```snapshot
error[implicit-reexport]: Module `api` does not explicitly export `User`
 --> src/main.py:4:17
  |
4 | from api import User
  |                 ^^^^
  |
 ::: src/api.py:2:20
  |
2 | from models import User
  |                    ---- Imported here
help: Import the name directly from its defining module or add `User` to `api.__all__`
```

### Attribute access on a union of modules

One attribute access produces one diagnostic even when both modules implicitly re-export the name.

`a.py`:

```py
import math
```

`b.py`:

```py
import math
```

`main.py`:

```py
import a
import b

def f(flag: bool):
    module = a if flag else b
    return module.math.sqrt(4)  # error: [implicit-reexport]
```

### Explicit re-exports

A redundant alias or an entry in `__all__` marks a re-export as explicit. Renaming an import alone
doesn't.

`api.py`:

```py
import math as math
import sys as system
import os as operating_system
from pathlib import Path as Path

__all__ = ["system"]
```

`main.py`:

```py
from api import math, system, Path  # ok
from api import operating_system  # error: [implicit-reexport]
from api import *  # ok
```

### Wildcard imports

A wildcard import produces one diagnostic even when it imports multiple implicit re-exports.

`api.py`:

```py
import math
import sys
```

`main.py`:

```py
from api import *  # snapshot: implicit-reexport

reveal_type(math)  # revealed: <module 'math'>
reveal_type(sys)  # revealed: <module 'sys'>
```

```snapshot
error[implicit-reexport]: Module `api` does not explicitly export `math`
 --> src/main.py:1:17
  |
1 | from api import *  # snapshot: implicit-reexport
  |                 ^ This wildcard import includes `math`
  |
 ::: src/api.py:1:8
  |
1 | import math
  |        ---- Imported here
help: Import the names you need directly or list all public names in `api.__all__`
```

### Wildcard imports with a computed `__all__`

When the exporting module always defines `__all__`, the wildcard imports only names it explicitly
lists. Even if ty can't determine the contents of the list, it shouldn't flag `_math`.

`api.py`:

```py
import math as _math

x = 1
__all__ = [name for name in ("x",)]
```

`main.py`:

```py
from api import *  # ok

reveal_type(x)  # revealed: Literal[1]
```

### Package submodules

A submodule can be imported directly even if the package also imports it. Replacing the submodule's
type with `Any` preserves this behavior.

```toml
[rules]
implicit-reexport = "error"

[analysis]
replace-imports-with-any = ["pkg.child"]
```

`pkg/__init__.py`:

```py
from . import other
import pkg.child as child
```

`pkg/child.py`:

```py
```

`pkg/other.py`:

```py
```

`main.py`:

```py
from pkg import other, child

reveal_type(other)  # revealed: <module 'pkg.other'>
reveal_type(child)  # revealed: Any
```

### A submodule shadows an imported name

Importing `pkg.child` makes the submodule available even though the package also binds `child` to an
unrelated import.

`pkg/__init__.py`:

```py
import math as child
```

`pkg/child.py`:

```py
```

`main.py`:

```py
import pkg.child
from pkg import child
from pkg import *  # ok

reveal_type(pkg.child)  # revealed: <module 'pkg.child'>
reveal_type(child)  # revealed: <module 'pkg.child'>
```

### Module-level `__getattr__`

A module can provide attributes dynamically without importing them.

`api.py`:

```py
import math

def __getattr__(name: str) -> int:
    return 0
```

`main.py`:

```py
import api
from api import dynamic
from api import math  # error: [implicit-reexport]

reveal_type(dynamic)  # revealed: int
reveal_type(api.dynamic)  # revealed: int
reveal_type(math)  # revealed: <module 'math'>
```

### Overwritten imports

Only the binding that reaches the end of the module is visible to importers.

`api.py`:

```py
import math

math = 0
```

`main.py`:

```py
from api import math  # ok
from api import *  # ok

reveal_type(math)  # revealed: Literal[0]
```

### Overwriting an attribute in the importing module

After the caller assigns to `api.value`, reading it uses the caller's value.

`source.py`:

```py
value: int = 1
```

`api.py`:

```py
from source import value
```

`main.py`:

```py
import api

api.value = 2
reveal_type(api.value)  # revealed: Literal[2]
```

### Declared names

A declaration supplies the public type even if an import later binds the name. The same applies when
both branches declare the name.

`source.py`:

```py
x = 1
y = 2
```

`api.py`:

```py
x: int = 0
if input():
    y: int = 0
else:
    y: int = 1
from source import x, y
```

`main.py`:

```py
from api import x, y  # ok

reveal_type(x)  # revealed: int
reveal_type(y)  # revealed: int
```

### Conditional re-exports

When just one branch relies on an implicit re-export, both branches still contribute to the type.

`api.py`:

```py
def coinflip() -> bool:
    return True

if coinflip():
    import math
else:
    math = None
```

`main.py`:

```py
from api import math  # error: [implicit-reexport]

reveal_type(math)  # revealed: <module 'math'> | None
```

### Stub files

Names that a stub imports without re-exporting remain unavailable.

`api.pyi`:

```pyi
import math
```

`main.py`:

```py
from api import math  # error: [missing-module-member]

reveal_type(math)  # revealed: Unknown
```

## Re-exported symbols in stub files

When a symbol is re-exported, importing it should not raise an error. This tests both `import ...`
and `from ... import ...` forms.

Note: Submodule imports in `import ...` form doesn't work because it's a syntax error. For example,
in `import os.path as os.path` the `os.path` is not a valid identifier.

```py
from b import Any, Literal, foo

reveal_type(Any)  # revealed: <special-form 'typing.Any'>
reveal_type(Literal)  # revealed: <special-form 'typing.Literal'>
reveal_type(foo)  # revealed: <module 'foo'>
```

`b.pyi`:

```pyi
import foo as foo
from typing import Any as Any, Literal as Literal
```

`foo.py`:

```py
```

## Non-exported symbols in stub files

Here, none of the symbols are being re-exported in the stub file.

```py
# error: 15 [missing-module-member] "Module `b` has no member `foo`"
# error: 20 [missing-module-member] "Module `b` has no member `Any`"
# error: 25 [missing-module-member] "Module `b` has no member `Literal`"
from b import foo, Any, Literal

reveal_type(Any)  # revealed: Unknown
reveal_type(Literal)  # revealed: Unknown
reveal_type(foo)  # revealed: Unknown
```

`b.pyi`:

```pyi
import foo
from typing import Any, Literal
```

`foo.pyi`:

```pyi
```

## Importing a submodule after re-exporting its parent

`import xml.etree` binds `xml` to the same package as `import xml as xml`, so the stub still
re-exports `xml`. On its own, `import http.client` leaves `http` private.

`api.pyi`:

```pyi
import xml as xml
import xml.etree
import http.client
```

```py
from api import xml
from api import http  # error: [missing-module-member]

reveal_type(xml)  # revealed: <module 'xml'>
```

## Nested non-exports

Here, a chain of modules all don't re-export an import.

```py
# error: "Module `a` has no member `Any`"
from a import Any

reveal_type(Any)  # revealed: Unknown
```

`a.pyi`:

```pyi
# error: "Module `b` has no member `Any`"
from b import Any

reveal_type(Any)  # revealed: Unknown
```

`b.pyi`:

```pyi
# error: "Module `c` has no member `Any`"
from c import Any

reveal_type(Any)  # revealed: Unknown
```

`c.pyi`:

```pyi
from typing import Any

reveal_type(Any)  # revealed: <special-form 'typing.Any'>
```

## Nested mixed re-export and not

But, if the symbol is being re-exported explicitly in one of the modules in the chain, it should not
raise an error at that step in the chain.

```py
# error: "Module `a` has no member `Any`"
from a import Any

reveal_type(Any)  # revealed: Unknown
```

`a.pyi`:

```pyi
from b import Any

reveal_type(Any)  # revealed: Unknown
```

`b.pyi`:

```pyi
# error: "Module `c` has no member `Any`"
from c import Any as Any

reveal_type(Any)  # revealed: Unknown
```

`c.pyi`:

```pyi
from typing import Any

reveal_type(Any)  # revealed: <special-form 'typing.Any'>
```

## Exported as different name

The re-export convention only works when the aliased name is exactly the same as the original name.

```py
# error: "Module `a` has no member `Foo`"
from a import Foo

reveal_type(Foo)  # revealed: Unknown
```

`a.pyi`:

```pyi
from b import AnyFoo as Foo

reveal_type(Foo)  # revealed: <class 'AnyFoo'>
```

`b.pyi`:

```pyi
class AnyFoo: ...
```

## Exported using `__all__`

Here, the symbol is re-exported using the `__all__` variable.

```py
from a import Foo

reveal_type(Foo)  # revealed: <class 'Foo'>
```

`a.pyi`:

```pyi
from b import Foo

__all__ = ["Foo"]
```

`b.pyi`:

```pyi
class Foo: ...
```

## Re-exports with `__all__`

If a symbol is re-exported via redundant alias but is not included in `__all__`, it shouldn't raise
an error when using named import.

`named_import.py`:

```py
from a import Foo

reveal_type(Foo)  # revealed: <class 'Foo'>
```

`a.pyi`:

```pyi
from b import Foo as Foo

__all__ = []
```

`b.pyi`:

```pyi
class Foo: ...
```

However, a star import _would_ raise an error.

`star_import.py`:

```py
from a import *

# error: [unresolved-reference] "Name `Foo` used when not defined"
reveal_type(Foo)  # revealed: Unknown
```

## Re-exports in `__init__.pyi`

Similarly, for an `__init__.pyi` (stub) file, importing a non-exported name should raise an error
but the inference would be `Unknown`.

```py
# error: 15 "Module `a` has no member `Foo`"
# error: 20 "Module `a` has no member `c`"
from a import Foo, c, foo

reveal_type(Foo)  # revealed: Unknown
reveal_type(c)  # revealed: Unknown
reveal_type(foo)  # revealed: <module 'a.foo'>
```

`a/__init__.pyi`:

```pyi
from .b import c
from .foo import Foo
```

`a/foo.pyi`:

```pyi
class Foo: ...
```

`a/b/__init__.pyi`:

```pyi
```

`a/b/c.pyi`:

```pyi
```

## Conditional re-export in stub file

The following scenarios are when a re-export happens conditionally in a stub file.

### Global import

```py
# error: "Member `Foo` of module `a` may be missing"
from a import Foo

reveal_type(Foo)  # revealed: str
```

`a.pyi`:

```pyi
from b import Foo

def coinflip() -> bool: ...

if coinflip():
    Foo: str = ...

reveal_type(Foo)  # revealed: <class 'Foo'> | str
```

`b.pyi`:

```pyi
class Foo: ...
```

### Both branch is an import

Here, both the branches of the condition are import statements where one of them re-exports while
the other does not.

```py
# error: "Member `Foo` of module `a` may be missing"
from a import Foo

reveal_type(Foo)  # revealed: <class 'Foo'>
```

`a.pyi`:

```pyi
def coinflip() -> bool: ...

if coinflip():
    from b import Foo
else:
    from b import Foo as Foo

reveal_type(Foo)  # revealed: <class 'Foo'>
```

`b.pyi`:

```pyi
class Foo: ...
```

### Re-export in one branch

```py
# error: "Member `Foo` of module `a` may be missing"
from a import Foo

reveal_type(Foo)  # revealed: <class 'Foo'>
```

`a.pyi`:

```pyi
def coinflip() -> bool: ...

if coinflip():
    from b import Foo as Foo
```

`b.pyi`:

```pyi
class Foo: ...
```

### Non-export in one branch

```py
# error: "Module `a` has no member `Foo`"
from a import Foo

reveal_type(Foo)  # revealed: Unknown
```

`a.pyi`:

```pyi
def coinflip() -> bool: ...

if coinflip():
    from b import Foo
```

`b.pyi`:

```pyi
class Foo: ...
```
