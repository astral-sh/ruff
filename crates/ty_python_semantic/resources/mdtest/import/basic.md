# Structures

## Imported modules can be reassigned

Importing a module binds its current module-literal type, but does not declare that later
assignments must preserve that exact type.

```py
import os
from types import ModuleType

def normalize(module: ModuleType) -> ModuleType:
    return module

os = normalize(os)
reveal_type(os)  # revealed: ModuleType
```

## Imported names can be rebound by match patterns in loops

Checking whether an imported name is `Final` must not recursively infer synthetic loop or
comprehension bindings when a match pattern rebinds that name.

```py
import os as x

class C:
    x = object()

items = [object()]

for _ in items:
    match (x for _ in items):
        case C.x as x:
            pass
        case C():  # error: [unreachable-case]
            x = 0
```

## Imported names can be rebound by context managers

An imported name is an ordinary binding, so a context-manager target may replace it with a value of
another type.

`values.py`:

```py
value: str = "before"
```

```py
from values import value

class Manager:
    def __enter__(self) -> int:
        return 1

    def __exit__(self, exc_type, exc_value, traceback): ...

with Manager() as value:
    reveal_type(value)  # revealed: int
```

## Imported names can participate in cyclic loop and match bindings

Names introduced by `from` imports can create the same cyclic loop and match bindings as imported
modules, even when the imported value is not final.

`source.py`:

```py
value = object()
```

`main.py`:

```py
from source import value

class Matcher:
    value = object()

items = [object()]

for _ in items:
    match (value for _ in items):
        case Matcher.value as value:
            pass
        case Matcher():  # error: [unreachable-case]
            value = 0
```

## Existing annotations constrain imported bindings

An import must respect an existing declaration without creating a conflicting declaration of its
own.

`values.py`:

```py
value: str = "available"
```

```py
value: str | None

try:
    from values import value
except ImportError:
    value = None

reveal_type(value)  # revealed: str | None
```

## Imported values must satisfy existing annotations

Although an import does not declare a type, its value must still be assignable to an existing local
declaration.

`values.py`:

```py
value: str = "incompatible"
```

```py
value: int

from values import value  # error: [invalid-assignment]

reveal_type(value)  # revealed: int
```

## Star-imported names can be reassigned

Wildcard imports bind the names they introduce without declaring their imported types.

`values.py`:

```py
value: str = "before"
```

```py
from values import *

value = 1
reveal_type(value)  # revealed: Literal[1]
```

## Class import following

```py
from b import C as D

E = D
reveal_type(E)  # revealed: <class 'C'>
```

`b.py`:

```py
class C: ...
```

## Module member resolution

```py
import b

D = b.C
reveal_type(D)  # revealed: <class 'C'>
```

`b.py`:

```py
class C: ...
```

## Nested

```py
import a.b

reveal_type(a.b.C)  # revealed: <class 'C'>
```

`a/__init__.py`:

```py
```

`a/b.py`:

```py
class C: ...
```

## Deeply nested

```py
import a.b.c

reveal_type(a.b.c.C)  # revealed: <class 'C'>
```

`a/__init__.py`:

```py
```

`a/b/__init__.py`:

```py
```

`a/b/c.py`:

```py
class C: ...
```

## Nested with rename

```py
import a.b as b

reveal_type(b.C)  # revealed: <class 'C'>
```

`a/__init__.py`:

```py
```

`a/b.py`:

```py
class C: ...
```

## Deeply nested with rename

```py
import a.b.c as c

reveal_type(c.C)  # revealed: <class 'C'>
```

`a/__init__.py`:

```py
```

`a/b/__init__.py`:

```py
```

`a/b/c.py`:

```py
class C: ...
```

## Unresolvable module import

```py
import zqzqzqzqzqzqzq  # snapshot: import-not-found
```

```snapshot
error[import-not-found]: Cannot resolve imported module `zqzqzqzqzqzqzq`
 --> src/mdtest_snippet.py:1:8
  |
1 | import zqzqzqzqzqzqzq  # snapshot: import-not-found
  |        ^^^^^^^^^^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```

## Unresolvable submodule imports

```py
# Topmost component resolvable, submodule not resolvable:
import a.foo  # snapshot: import-not-found

# Topmost component unresolvable:
import b.foo  # snapshot: import-not-found
```

```snapshot
error[import-not-found]: Cannot resolve imported module `a.foo`
 --> src/mdtest_snippet.py:2:8
  |
2 | import a.foo  # snapshot: import-not-found
  |        ^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment

error[import-not-found]: Cannot resolve imported module `b.foo`
 --> src/mdtest_snippet.py:5:8
  |
5 | import b.foo  # snapshot: import-not-found
  |        ^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```

`a/__init__.py`:

```py
```

## Long paths

It's unlikely that a single module component is as long as in this example, but Windows treats paths
that are longer than 200 and something specially. This test ensures that ty can handle those paths
gracefully.

```toml
system = "os"
```

`AveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPath/__init__.py`:

```py
class Foo: ...
```

```py
from AveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPathAveryLongPath import (
    Foo,
)

reveal_type(Foo())  # revealed: Foo
```

## Multiple objects imported from an unresolved module

If multiple members are imported from a module that cannot be resolved, only a single diagnostic is
emitted for the `import from` statement:

```py
# snapshot: import-not-found
from does_not_exist import foo, bar, baz
```

```snapshot
error[import-not-found]: Cannot resolve imported module `does_not_exist`
 --> src/mdtest_snippet.py:2:6
  |
2 | from does_not_exist import foo, bar, baz
  |      ^^^^^^^^^^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```

## Attempting to import a stdlib module that's not yet been added

```toml
[environment]
python-version = "3.10"
```

```py
import tomllib  # snapshot: import-not-found
from string.templatelib import Template  # snapshot: import-not-found
from importlib.resources import abc  # snapshot: missing-module-member
```

```snapshot
error[import-not-found]: Cannot resolve imported module `tomllib`
 --> src/mdtest_snippet.py:1:8
  |
1 | import tomllib  # snapshot: import-not-found
  |        ^^^^^^^
info: The stdlib module `tomllib` is only available on Python 3.11+
info: Python 3.10 was assumed when resolving modules because it was specified on the command line

error[import-not-found]: Cannot resolve imported module `string.templatelib`
 --> src/mdtest_snippet.py:2:6
  |
2 | from string.templatelib import Template  # snapshot: import-not-found
  |      ^^^^^^^^^^^^^^^^^^
info: The stdlib module `string.templatelib` is only available on Python 3.14+
info: Python 3.10 was assumed when resolving modules because it was specified on the command line

error[missing-module-member]: Module `importlib.resources` has no member `abc`
 --> src/mdtest_snippet.py:3:33
  |
3 | from importlib.resources import abc  # snapshot: missing-module-member
  |                                 ^^^
info: The stdlib module `importlib.resources` only has a `abc` submodule on Python 3.11+
info: Python 3.10 was assumed when resolving modules because it was specified on the command line
```

## Attempting to import a stdlib submodule when both parts haven't yet been added

`compression` and `compression.zstd` were both added in 3.14 so there is a typeshed `VERSIONS` entry
for `compression` but not `compression.zstd`. We can't be confident `compression.zstd` exists but we
do know `compression` does and can still give good diagnostics about it.

```toml
[environment]
python-version = "3.10"
```

```py
import compression.zstd  # snapshot: import-not-found
from compression import zstd  # snapshot: import-not-found
import compression.fakebutwhocansay  # snapshot: import-not-found
from compression import fakebutwhocansay  # snapshot: import-not-found
```

```snapshot
error[import-not-found]: Cannot resolve imported module `compression.zstd`
 --> src/mdtest_snippet.py:1:8
  |
1 | import compression.zstd  # snapshot: import-not-found
  |        ^^^^^^^^^^^^^^^^
info: The stdlib module `compression` is only available on Python 3.14+
info: Python 3.10 was assumed when resolving modules because it was specified on the command line

error[import-not-found]: Cannot resolve imported module `compression`
 --> src/mdtest_snippet.py:2:6
  |
2 | from compression import zstd  # snapshot: import-not-found
  |      ^^^^^^^^^^^
info: The stdlib module `compression` is only available on Python 3.14+
info: Python 3.10 was assumed when resolving modules because it was specified on the command line

error[import-not-found]: Cannot resolve imported module `compression.fakebutwhocansay`
 --> src/mdtest_snippet.py:3:8
  |
3 | import compression.fakebutwhocansay  # snapshot: import-not-found
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: The stdlib module `compression` is only available on Python 3.14+
info: Python 3.10 was assumed when resolving modules because it was specified on the command line

error[import-not-found]: Cannot resolve imported module `compression`
 --> src/mdtest_snippet.py:4:6
  |
4 | from compression import fakebutwhocansay  # snapshot: import-not-found
  |      ^^^^^^^^^^^
info: The stdlib module `compression` is only available on Python 3.14+
info: Python 3.10 was assumed when resolving modules because it was specified on the command line
```

## Attempting to import a stdlib module that was previously removed

```toml
[environment]
python-version = "3.13"
```

```py
import aifc  # snapshot: import-not-found
from distutils import sysconfig  # snapshot: import-not-found
```

```snapshot
error[import-not-found]: Cannot resolve imported module `aifc`
 --> src/mdtest_snippet.py:1:8
  |
1 | import aifc  # snapshot: import-not-found
  |        ^^^^
info: The stdlib module `aifc` is only available on Python <=3.12
info: Python 3.13 was assumed when resolving modules because it was specified on the command line

error[import-not-found]: Cannot resolve imported module `distutils`
 --> src/mdtest_snippet.py:2:6
  |
2 | from distutils import sysconfig  # snapshot: import-not-found
  |      ^^^^^^^^^
info: The stdlib module `distutils` is only available on Python <=3.11
info: Python 3.13 was assumed when resolving modules because it was specified on the command line
```

## Cannot shadow core standard library modules

`types.py`:

```py
x: int
```

```py
# error: [missing-module-member]
from types import x

from types import FunctionType
```
