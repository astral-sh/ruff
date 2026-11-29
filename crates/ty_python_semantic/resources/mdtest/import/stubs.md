# Stubs

## Import from stub declaration

```py
from b import x

y = x
reveal_type(y)  # revealed: int
```

`b.pyi`:

```pyi
x: int
```

## Import from non-stub with declaration and definition

```py
from b import x

y = x
reveal_type(y)  # revealed: int
```

`b.py`:

```py
x: int = 1
```

## Import a function alongside other declarations from a bundled stub

Re-exporting a function preserves its signature when another import needs the rest of the stub.

```toml
[environment]
python-version = "3.11"
python-platform = "linux"
```

`bridge.pyi`:

```pyi
from keyword import iskeyword as iskeyword
```

```py
from bridge import iskeyword
from keyword import kwlist

reveal_type(iskeyword(kwlist[0]))  # revealed: bool
iskeyword(123)  # error: [invalid-argument-type]
```

## Call a bundled function with a default argument

```toml
[environment]
python-version = "3.11"
python-platform = "linux"
```

```py
import html

reveal_type(html.escape("<p>"))  # revealed: str
reveal_type(html.escape("<p>", quote=False))  # revealed: str
html.escape("", quote="yes")  # error: [invalid-argument-type]
```
