# Unused script dependencies

ty reports a dependency declared in a PEP 723 script if the script itself does not import a module
provided by that distribution. The `dependency-metadata` tables below simulate the package IDs and
module owners that uv supplies to ty.

```toml
[environment]
python = "/.venv"
```

## An unused declaration

The script uses `pillow` by importing `PIL`. Only the unrelated file `other.py` imports `httpx`, so
ty highlights the full `httpx` requirement in `script.py`.

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`/.venv/<path-to-site-packages>/httpx/__init__.py`:

```py
```

`other.py`:

```py
import httpx
```

`script.py`:

```py
# /// script
# dependencies = [
#     "pillow",
# # snapshot: unused-dependency
#     "HTTPX[http2]>=0.28",
# ]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["pillow", "httpx"] }]
# distributions.pillow = { name = "pillow" }
# distributions.httpx = { name = "httpx" }
# module-owners.PIL = ["pillow"]
# module-owners.httpx = ["httpx"]
# ///
import PIL
```

```snapshot
warning[unused-dependency]: Dependency `httpx` is declared but never imported
 --> src/script.py:5:7
  |
5 | #     "HTTPX[http2]>=0.28",
  |       ^^^^^^^^^^^^^^^^^^^^
```

## Importing a module with a different name

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`/.venv/<path-to-site-packages>/PIL/Image.py`:

```py
def new(mode, size): ...
```

`script.py`:

```py
# /// script
# dependencies = ["pillow"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["pillow"] }]
# distributions.pillow = { name = "pillow" }
# module-owners.PIL = ["pillow"]
# ///
from PIL import Image

image = Image.new("RGB", (100, 100))
```

## Imports in local modules

The script imports `helper`, which imports `httpx`. ty reports `httpx` as unused because it only
checks imports in the script itself.

`/.venv/<path-to-site-packages>/httpx/__init__.py`:

```py
```

`helper.py`:

```py
import httpx
```

`script.py`:

```py
# /// script
# # error: [unused-dependency] "`httpx`"
# dependencies = ["httpx"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["httpx"] }]
# distributions.httpx = { name = "httpx" }
# module-owners.httpx = ["httpx"]
# ///
import helper
```

## Imports in nested scopes

Both a type-only import and an aliased call to `import_module` count as uses. Calling a local
function named `__import__` leaves `httpx` unused.

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`/.venv/<path-to-site-packages>/requests/__init__.py`:

```py
```

`script.py`:

```py
# /// script
# dependencies = [
#     "pillow",
#     "requests",
# # error: [unused-dependency] "`httpx`"
#     "httpx",
# ]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["pillow", "requests", "httpx"] }]
# distributions.pillow = { name = "pillow" }
# distributions.requests = { name = "requests" }
# distributions.httpx = { name = "httpx" }
# module-owners.PIL = ["pillow"]
# module-owners.requests = ["requests"]
# module-owners.httpx = ["httpx"]
# ///
from importlib import import_module as load
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import requests

def read_image():
    image = load("PIL")
    return image

def __import__(name):
    return name

__import__("httpx")
```

## Dynamic imports with unknown names

ty reports `pillow` as unused even though the user could enter `PIL` at runtime.

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`script.py`:

```py
# /// script
# # error: [unused-dependency] "`pillow`"
# dependencies = ["pillow"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["pillow"] }]
# distributions.pillow = { name = "pillow" }
# module-owners.PIL = ["pillow"]
# ///
__import__(input())
```

## Unions of import functions (known limitation)

`load("httpx")` imports `httpx` whether `load` is `__import__` or `import_module`. ty misses the
import because `load` has a union type and incorrectly reports `httpx` as unused.

`/.venv/<path-to-site-packages>/httpx/__init__.py`:

```py
```

`script.py`:

```py
# /// script
# # error: [unused-dependency] "`httpx`"
# dependencies = ["httpx"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["httpx"] }]
# distributions.httpx = { name = "httpx" }
# module-owners.httpx = ["httpx"]
# ///
from importlib import import_module

load = __import__ if input() else import_module
load("httpx")
```

## Namespace packages

Two distributions contribute to the `shared` namespace. Importing the namespace itself counts as a
use of both distributions. Importing `shared.a` only uses `a-lib`.

`/.venv/<path-to-site-packages>/shared/a.py`:

```py
```

`/.venv/<path-to-site-packages>/shared/b.py`:

```py
```

`namespace.py`:

```py
# /// script
# dependencies = ["a-lib", "b-lib"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/namespace.py", dependencies = ["a", "b"] }]
# distributions.a = { name = "a-lib" }
# distributions.b = { name = "b-lib" }
# module-owners.shared = ["a", "b"]
# module-owners."shared.a" = ["a"]
# module-owners."shared.b" = ["b"]
# ///
import shared
```

`child.py`:

```py
# /// script
# dependencies = [
#     "a-lib",
# # error: [unused-dependency] "`b-lib`"
#     "b-lib",
# ]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/child.py", dependencies = ["a", "b"] }]
# distributions.a = { name = "a-lib" }
# distributions.b = { name = "b-lib" }
# module-owners.shared = ["a", "b"]
# module-owners."shared.a" = ["a"]
# module-owners."shared.b" = ["b"]
# ///
from shared import a
```

## Type stubs for an installed package

ty uses the stubs for type checking, but the import uses `requests` at runtime. ty skips the
stub-only distribution because it provides no runtime modules.

`/.venv/<path-to-site-packages>/requests/__init__.py`:

```py
```

`/.venv/<path-to-site-packages>/requests-stubs/__init__.pyi`:

```pyi
```

`script.py`:

```py
# /// script
# dependencies = ["requests", "requests-stubs"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["requests", "stubs"] }]
# distributions.requests = { name = "requests" }
# distributions.stubs = { name = "requests-stubs" }
# module-owners.requests = ["requests"]
# ///
import requests
```

## A local module shadows an installed package

Python finds the local `PIL.py` first, so this import doesn't use `pillow`.

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`PIL.py`:

```py
```

`script.py`:

```py
# /// script
# # error: [unused-dependency] "`pillow`"
# dependencies = ["pillow"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["pillow"] }]
# distributions.pillow = { name = "pillow" }
# module-owners.PIL = ["pillow"]
# ///
import PIL
```

## Alternative versions

uv resolved two versions of `pillow`, but only knows which modules the installed version provides.
ty skips the warning because the other version could provide different modules.

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`script.py`:

```py
# /// script
# dependencies = ["pillow"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["installed", "other"] }]
# distributions.installed = { name = "pillow" }
# distributions.other = { name = "pillow" }
# module-owners.PIL = ["installed"]
# ///
print("Hello!")
```

## Repeated declarations

ty reports each unused distribution at its first declaration, even when the requirements spell the
name differently.

`/.venv/<path-to-site-packages>/a.py`:

```py
```

`/.venv/<path-to-site-packages>/z.py`:

```py
```

`script.py`:

```py
# /// script
# dependencies = [
# # error: [unused-dependency] "`z-lib`"
#     "Z_Lib>=1",
# # error: [unused-dependency] "`a-lib`"
#     "a-lib",
#     "z-lib<2",
# ]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/script.py", dependencies = ["a", "z"] }]
# distributions.a = { name = "a-lib" }
# distributions.z = { name = "z-lib" }
# module-owners.a = ["a"]
# module-owners.z = ["z"]
# ///
```

## Suppressing the warning

The first script suppresses the warning. The second script uses `pillow`, so its suppression is
unused.

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`unused.py`:

```py
# ty: ignore[unused-dependency]
# /// script
# dependencies = ["pillow"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/unused.py", dependencies = ["pillow"] }]
# distributions.pillow = { name = "pillow" }
# module-owners.PIL = ["pillow"]
# ///
print("Hello!")
```

`used.py`:

```py
# error: [unused-ignore-comment]
# ty: ignore[unused-dependency]
# /// script
# dependencies = ["pillow"]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/used.py", dependencies = ["pillow"] }]
# distributions.pillow = { name = "pillow" }
# module-owners.PIL = ["pillow"]
# ///
import PIL
```

## Suppressing individual dependencies

A trailing ignore applies only to the dependencies on its line, even when the metadata comes before
any Python code.

`/.venv/<path-to-site-packages>/PIL/__init__.py`:

```py
```

`/.venv/<path-to-site-packages>/httpx/__init__.py`:

```py
```

`leading.py`:

```py
# /// script
# dependencies = [
#     "pillow",  # ty: ignore[unused-dependency]
# # error: [unused-dependency] "`httpx`"
#     "httpx",
# ]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/leading.py", dependencies = ["pillow", "httpx"] }]
# distributions.pillow = { name = "pillow" }
# distributions.httpx = { name = "httpx" }
# module-owners.PIL = ["pillow"]
# module-owners.httpx = ["httpx"]
# ///
```

The same ignore also covers the preceding requirement when the metadata follows a docstring.

`after_docstring.py`:

```py
"""A script with inline metadata."""
# /// script
# dependencies = ["pillow"]  # ty: ignore[unused-dependency]
# [tool.ty.rules]
# unused-dependency = "warn"
# [tool.ty.dependency-metadata]
# projects = [{ path = "/src/after_docstring.py", dependencies = ["pillow"] }]
# distributions.pillow = { name = "pillow" }
# module-owners.PIL = ["pillow"]
# ///
```
