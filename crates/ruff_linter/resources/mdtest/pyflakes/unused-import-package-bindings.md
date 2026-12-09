# Imported package bindings (`F401`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Package and submodule uses

Using a package or submodule satisfies the corresponding imported binding. Importing different
submodules does not redefine the shared package name.

### Dotted module

```py
import fu.bar

fu.bar
```

### Two submodules in one import

```py
import fu.bar, fu.baz

fu.bar, fu.baz
```

### Two submodule statements

```py
import fu.bar
import fu.baz

fu.bar, fu.baz
```

### Package and submodule imports

#### Package before submodule

Stable mode accepts both imports when the package is used. In preview, using the package does not
mark the separately imported submodule as used.

```py
import fu

# snapshot(preview): unused-import
import fu.bar

fu.x
```

```snapshot
error[F401]: `fu.bar` imported but unused
 --> src/mdtest_snippet.py:4:8
  |
4 | import fu.bar
  |        ^^^^^^
help: Remove unused import: `fu.bar`
  |
3 | # snapshot(preview): unused-import
  - import fu.bar
4 |
  |
```

#### Submodule before package

```py
# error(preview): [unused-import] "`fu.bar` imported but unused"
import fu.bar
import fu

fu.x
```

### Package alias and submodule

```py
import foo as f
import foo.bar

f.bar.do_something()
```

### Package alias and nested submodule

```py
import foo as f
import foo.bar.blah

f.bar.blah.do_something()
```

## Assignment evaluation order

The right-hand side uses the imported name before the assignment replaces it.

### Same name on both sides

```py
import fu

fu = fu
```

### Tuple assignment target

```py
import fu

fu, bar = fu
```

### List assignment target

```py
import fu

[fu, bar] = fu
```

### Augmented assignment target

```py
import fu

fu += fu
```

## Alternative and class bindings

Imports can also be used through alternative branches or class-related bindings.

### Fallback import

```py
try:
    import fu
except ImportError:
    import bar as fu
fu
```

### Class import and instance attribute

```py
class C:
    import i

    def __init__(self):
        self.i
```

### Method default argument

```py
import foo


class Thing(object):
    def foo(self, parser=foo.parse_foo):
        pass
```

## Aliases and shadowing

Using an alias counts as using the import even if it matches the module name. A shadowing parameter
or lambda argument does not hide a separate module-level use.

### From-import alias matching the module

```py
from moo import fu as moo

moo
```

### Module alias matching its name

```py
import fu as fu

fu
```

### Submodule alias matching the package

```py
import fu.bar as fu

fu
```

### Shadowing parameter and module use

```py
import fu


def fun(fu):
    print(fu)


print(fu)
```

### Shadowing lambda parameter and module use

```py
import fu

lambda fu: fu
fu()
```
