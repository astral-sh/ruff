# Uses of implicit re-exports

## Default behavior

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

## With `use-of-implicit-reexport` enabled

```toml
[rules]
use-of-implicit-reexport = "error"
```

### Named imports and attribute access

If `api` stops using `Path` and removes the import, `main.py` breaks. With
`use-of-implicit-reexport` enabled, we flag the import in `main.py` but still infer the type of
`FilePath`.

`api.py`:

```py
from pathlib import Path
```

`main.py`:

```py
from api import Path as FilePath  # snapshot: use-of-implicit-reexport

reveal_type(FilePath)  # revealed: <class 'Path'>
```

```snapshot
error[use-of-implicit-reexport]: Module `api` does not explicitly export `Path`
 --> src/main.py:1:17
  |
1 | from api import Path as FilePath  # snapshot: use-of-implicit-reexport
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

# error: [use-of-implicit-reexport]
reveal_type(api.Path)  # revealed: <class 'Path'>

def read(path: api.Path) -> str:  # error: [use-of-implicit-reexport]
    return path.read_text()

module = api if input() else cli
module.Path(".")  # error: [use-of-implicit-reexport]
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
from api import ls  # error: [use-of-implicit-reexport]
```

### Importing a submodule after re-exporting its parent

`import xml.etree` binds `xml` to the same package again, so `api` still explicitly re-exports
`xml`. On its own, `import http.client` only implicitly re-exports `http`.

`api.py`:

```py
import xml as xml
import xml.etree
import http.client
```

```py
from api import xml  # ok
from api import http  # error: [use-of-implicit-reexport]
```

### Dynamically computed `__all__`

Some modules export every name that doesn't start with an underscore. We can't determine the
contents of `__all__` here, so we allow both ways of accessing `Path`.

`api.py`:

```py
from pathlib import Path

__all__ = [name for name in dir() if not name.startswith("_")]
```

```py
import api
from api import Path  # ok

reveal_type(api.Path)  # revealed: <class 'Path'>
```

### Third-party packages

The `http_client` package exposes `Client` at the top level. We can use that public API without
importing from the private `_client` module. If our own `api.py` imports `Client`, we still flag
uses of its implicit re-export.

```toml
[environment]
python = "/.venv"

[rules]
use-of-implicit-reexport = "error"
```

`/.venv/<path-to-site-packages>/http_client/_client.py`:

```py
class Client: ...
```

`/.venv/<path-to-site-packages>/http_client/__init__.py`:

```py
from ._client import Client
```

`api.py`:

```py
from http_client import Client  # ok
```

```py
import http_client
from api import Client  # error: [use-of-implicit-reexport]

reveal_type(http_client.Client)  # revealed: <class 'Client'>
reveal_type(Client)  # revealed: <class 'Client'>
```

### Wildcard imports

The rule skips wildcard imports. Here, `from api import *` brings `Path` into scope even though
`api` only imports it for its own use.

`api.py`:

```py
from pathlib import Path
```

```py
from api import *  # ok

reveal_type(Path)  # revealed: <class 'Path'>
```

### Stub files

Imports in a stub are private unless the stub explicitly re-exports them. We still report a missing
member and infer `Unknown` when `use-of-implicit-reexport` is enabled.

`api.pyi`:

```pyi
import os
from pathlib import Path
```

```py
from api import os  # error: [missing-module-member]
from api import Path  # error: [missing-module-member]

reveal_type(os)  # revealed: Unknown
reveal_type(Path)  # revealed: Unknown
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

# error: [use-of-implicit-reexport]
reveal_type(settings.timeout)  # revealed: int

settings.timeout = 5
reveal_type(settings.timeout)  # revealed: Literal[5]
```

### Reassigning a module global

`settings` defines `timeout` itself. We can still import it or read it as an attribute even though
`set_timeout` reassigns it using `global`.

`settings.py`:

```py
timeout = 30

def set_timeout(seconds: int) -> None:
    global timeout
    timeout = seconds
```

```py
import settings
from settings import timeout  # ok

print(settings.timeout)  # ok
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
from settings import retries  # error: [use-of-implicit-reexport]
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
from settings import os  # error: [use-of-implicit-reexport]

reveal_type(HOME)  # revealed: str
reveal_type(settings.HOME)  # revealed: str
```

### Package submodules

`from pkg import client` imports the submodule directly. It doesn't depend on the import in
`pkg/__init__.py`. The same holds for `generated` when we replace its type with `Any`.

```toml
[rules]
use-of-implicit-reexport = "error"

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

### Overlapping search paths

With both `/` and `/src` on the search path, ty can identify `pkg/__init__.py` as `src.pkg`. We
still recognize `pkg.client` as the package's own submodule.

```toml
[environment]
extra-paths = ["/"]

[rules]
use-of-implicit-reexport = "error"
```

`pkg/__init__.py`:

```py
from pkg import client
import json
```

`pkg/client.py`:

```py
```

```py
import pkg

reveal_type(pkg.client)  # revealed: <module 'pkg.client'>
print(pkg.json)  # error: [use-of-implicit-reexport]
```

### A submodule shadows an import

Initially, `pkg.json` refers to the standard library module. After `import pkg.json`,
`from pkg import json` gives us the submodule.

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
```
