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

## Implicit re-exports in Python modules

By default, `from api import Path` works even if `api.py` only imported `Path` for its own use. We
call this an **implicit re-export**.

`api.py`:

```py
from pathlib import Path
```

```py
import api
from api import Path

reveal_type(Path)  # revealed: <class 'Path'>
reveal_type(api.Path)  # revealed: <class 'Path'>
```

## Checking for implicit re-exports

```toml
[rules]
implicit-reexport = "error"
```

### Named imports and attribute access

If `api` stops using `Path` and removes the import, `main.py` breaks. With `implicit-reexport`
enabled, we flag the import in `main.py` but still infer the type of `FilePath`.

`api.py`:

```py
from pathlib import Path
```

`main.py`:

```py
from api import Path as FilePath  # snapshot: implicit-reexport

reveal_type(FilePath)  # revealed: <class 'Path'>
```

```snapshot
error[implicit-reexport]: Module `api` does not explicitly export `Path`
 --> src/main.py:1:17
  |
1 | from api import Path as FilePath  # snapshot: implicit-reexport
  |                 ^^^^
  |
 ::: src/api.py:1:21
  |
1 | from pathlib import Path
  |                     ---- Imported here
help: Import the name directly from its defining module or add `Path` to `api.__all__`
```

We also check attribute access, including in type annotations. If both `api` and `cli` implicitly
re-export `Path`, we report a single error for `module.Path`.

`cli.py`:

```py
from pathlib import Path
```

```py
import api
import cli

# error: [implicit-reexport]
reveal_type(api.Path)  # revealed: <class 'Path'>

def read(path: api.Path) -> str:  # error: [implicit-reexport]
    return path.read_text()

module = api if input() else cli
module.Path(".")  # error: [implicit-reexport]
```

### Explicit re-exports

A redundant alias like `Path as Path` makes a re-export explicit. If `api` renames an import, it can
explicitly re-export it by listing the new name in `__all__`, as it does for `cwd`.

`api.py`:

```py
import os as os
from pathlib import Path as Path
from os import getcwd as cwd, listdir as ls

__all__ = ["cwd"]
```

```py
from api import os, Path, cwd  # ok
from api import ls  # error: [implicit-reexport]
from api import *  # ok
```

### Wildcard imports

`api` implicitly re-exports both `math` and `sys`. We report a single error on the `*` and use
`math` as an example.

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

### A computed `__all__`

Here `api` builds `__all__` from its public names, leaving out `_math`. Even when we can't determine
the contents of `__all__`, we know that every name it lists is an explicit export.

`api.py`:

```py
import math as _math

pi = _math.pi
__all__ = [name for name in globals() if not name.startswith("_")]
```

```py
from api import *  # ok

reveal_type(pi)  # revealed: float
```

### Reassigning an imported name

`settings` overrides `retries`, so only `timeout` is an implicit re-export. Once the caller assigns
to `settings.timeout`, subsequent reads see the new value.

`defaults.py`:

```py
retries: int = 3
timeout: int = 30
```

`settings.py`:

```py
from defaults import retries, timeout

retries = 0
```

```py
import settings
from settings import retries  # ok

reveal_type(retries)  # revealed: Literal[0]

# error: [implicit-reexport]
reveal_type(settings.timeout)  # revealed: int

settings.timeout = 5
reveal_type(settings.timeout)  # revealed: Literal[5]
```

### Conditional imports

We flag the import of `retries` even though only one branch imports it from `defaults`. Both
branches contribute to its inferred type. We allow the import of `timeout` because `settings`
declares its type on both branches.

`defaults.py`:

```py
retries = 3
timeout = 30
```

`settings.py`:

```py
if input():
    retries = 0
    timeout: int = 5
else:
    timeout: int
    from defaults import retries, timeout
```

```py
from settings import retries  # error: [implicit-reexport]
from settings import timeout  # ok

reveal_type(retries)  # revealed: Literal[0, 3]
reveal_type(timeout)  # revealed: int
```

### Module-level `__getattr__`

`settings` looks up `HOME` in the environment. Only `os` comes from an import.

`settings.py`:

```py
import os

def __getattr__(name: str) -> str:
    return os.environ[name]
```

```py
import settings
from settings import HOME
from settings import os  # error: [implicit-reexport]

reveal_type(HOME)  # revealed: str
reveal_type(settings.HOME)  # revealed: str
```

### Package submodules

`from pkg import client` imports the submodule directly. It doesn't depend on the import in
`pkg/__init__.py`. The same holds for `generated` when we replace its type with `Any`.

```toml
[rules]
implicit-reexport = "error"

[analysis]
replace-imports-with-any = ["pkg.generated"]
```

`pkg/__init__.py`:

```py
from . import client
import pkg.generated as generated
```

`pkg/client.py`:

```py
```

`pkg/generated.py`:

```py
```

```py
from pkg import client, generated

reveal_type(client)  # revealed: <module 'pkg.client'>
reveal_type(generated)  # revealed: Any
```

### A submodule shadows an import

Initially, `pkg.json` refers to the standard library module. After `import pkg.json`, both forms of
`from` import give us the submodule.

`pkg/__init__.py`:

```py
import json
```

`pkg/json.py`:

```py
```

```py
import pkg.json
from pkg import json  # ok

reveal_type(pkg.json)  # revealed: <module 'pkg.json'>
reveal_type(json)  # revealed: <module 'pkg.json'>

from pkg import *  # ok

reveal_type(json)  # revealed: <module 'pkg.json'>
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

An import in a stub is private unless the stub explicitly re-exports it. Even with
`implicit-reexport` enabled, we report a missing member and infer `Unknown`.

```toml
[rules]
implicit-reexport = "error"
```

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
