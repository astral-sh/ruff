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
