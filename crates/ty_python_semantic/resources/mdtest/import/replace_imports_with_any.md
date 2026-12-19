# Replace imports with Any

When a module cannot be found and matches the pattern, the import is replaced with `Any` and no
diagnostic is emitted.

The syntax uses globe patterns. See `allowed-unresolved-imports` for syntax.

## Unresolvable module is replaced with Any

```toml
[analysis]
replace-imports-with-any = ["foo.**"]
```

```py
import foo
from foo import bar
from foo.sub import baz

reveal_type(foo)  # revealed: Any
reveal_type(bar)  # revealed: Any
reveal_type(baz)  # revealed: Any
```

## Resolvable module is also replaced with Any

Even when the module exists and has type information, its types are replaced with `Any`.

```toml
[analysis]
replace-imports-with-any = ["pkg.**"]
```

`pkg/__init__.py`:

```py
x: int = 1
```

`pkg/sub.py`:

```py
y: str = "hello"
```

`main.py`:

```py
from pkg import x
from pkg.sub import y
import pkg

reveal_type(x)  # revealed: Any
reveal_type(y)  # revealed: Any
reveal_type(pkg)  # revealed: Any
```

## Replaced imports in annotations

In annotations, both the computed value `MyClass` and the type alias `Ints` become `Any`.

```toml
[analysis]
replace-imports-with-any = ["pkg.*_pb2"]
```

`pkg/gen_pb2.py`:

```py
def make_class() -> object: ...

MyClass = make_class()
Ints = list[int]
```

`pkg/__init__.py`:

```py
from .gen_pb2 import *

if input():
    from .gen_pb2 import Ints as Items
else:
    Items = list[str]
```

Re-exports preserve the replacement. For `Items`, only one branch contributes `Any`.

`main.py`:

```py
from pkg.gen_pb2 import MyClass
from pkg import Ints, Items

reveal_type(MyClass)  # revealed: Any

def f(direct: MyClass, reexported: Ints, conditional: Items):
    reveal_type(direct)  # revealed: Any
    reveal_type(reexported)  # revealed: Any
    reveal_type(conditional)  # revealed: Any | list[str]
```

## Ordinary imports of values typed as Any

Without replacement, importing a computed value of type `Any` does not make it a type alias.

`values.py`:

```py
MyClass = eval("int")
```

`main.py`:

```py
from values import MyClass

reveal_type(MyClass)  # revealed: Any

def f(x: MyClass): ...  # error: [invalid-type-form]
```

## Glob Pattern

```toml
[analysis]
replace-imports-with-any = ["aws*.**"]
```

```py
import aws
import awscli
import awscli.customizations

reveal_type(aws)  # revealed: Any
reveal_type(awscli)  # revealed: Any
reveal_type(awscli.customizations)  # revealed: Any
```

## Negative pattern

```toml
[analysis]
replace-imports-with-any = ["pkg.**", "!pkg.keep"]
```

`pkg/__init__.py`:

```py
```

`pkg/keep.py`:

```py
value: int = 1
```

`main.py`:

```py
from pkg.keep import value
from pkg.skip import other

reveal_type(value)  # revealed: int
reveal_type(other)  # revealed: Any
```

## Relative Imports

The match happens on the module absolute path. If the absolute path that a relative import is
pointing to matches the condition it will be applied.

```toml
[analysis]
replace-imports-with-any = ["**.foo", "bar"]
```

`package/__init__.py`:

```py
```

`package/foo.py`:

```py
val = 1
```

`package/main.py`:

```py
from .foo import val

# .bar would not match "bar" rule because the absolute import is package.bar
from .bar import val2  # error: [import-not-found]

reveal_type(val)  # revealed: Any
```

## Submodules imported with `from`

We match the full name of a submodule, even in relative imports. If a package only sometimes defines
`__getattr__`, that affects names supplied by the fallback, not real submodules.

```toml
[analysis]
replace-imports-with-any = ["pkg.*_pb2"]
```

`pkg/__init__.py`:

```py
value_pb2: int = 1

if input():
    def __getattr__(name: str) -> str:
        return name
```

`pkg/value_pb2.py`:

```py
```

`pkg/gen_pb2.py`:

```py
MyClass = object()
```

`pkg/other.py`:

```py
from . import gen_pb2
from . import missing  # error: [possibly-missing-import]

reveal_type(gen_pb2)  # revealed: Any
```

Both import forms work in annotations. A package attribute keeps its type even when it shares its
name with a matching submodule.

`main.py`:

```py
import pkg.gen_pb2 as gen
from pkg import gen_pb2, other, value_pb2

reveal_type(gen)  # revealed: Any
reveal_type(gen_pb2)  # revealed: Any
reveal_type(other)  # revealed: <module 'pkg.other'>
reveal_type(value_pb2)  # revealed: int

def f(x: gen.MyClass, y: gen_pb2.MyClass):
    reveal_type(x)  # revealed: Any
    reveal_type(y)  # revealed: Any
```

## Non-matching modules are unaffected

```toml
[analysis]
replace-imports-with-any = ["skipped.**"]
```

`real_module.py`:

```py
value: int = 42
```

`main.py`:

```py
from real_module import value

reveal_type(value)  # revealed: int
```
