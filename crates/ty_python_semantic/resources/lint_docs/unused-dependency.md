## What it does

Checks for declared dependencies whose modules are never imported.

For example, importing `PIL` uses the `pillow` distribution. ty reports `httpx` as unused.

```python {data-mdtest="ignore"}
# /// script
# dependencies = ["pillow", "httpx"]
# ///
import PIL
```

## Why is this bad?

Unused dependencies take time to install and can limit which versions of other packages the script
can use.

## Rule status

This rule is disabled by default and requires uv 0.13.2 or newer. To enable it, set
`project-manager.script = "uv"` and `rules.unused-dependency = "warn"` in your ty configuration.

## Known limitations

This rule only checks dependencies declared in [PEP 723](https://peps.python.org/pep-0723/) scripts.
ty doesn't follow imports into local modules. For example, if a script imports `helper` and only
`helper` imports `httpx`, ty reports `httpx` as unused.

ty skips dependencies without known importable modules and declarations whose alternative versions
cannot all be checked.

ty skips the check if it can't read or parse the script or if any import could hide a dependency.
This includes `from` imports, imports of submodules and namespace packages, unresolved imports, and
dynamic imports.

Some dependencies are used through commands or plugin discovery without being imported. Check for
these uses before removing a declaration.
