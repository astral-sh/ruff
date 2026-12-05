# Imports in exports and annotations (`F401`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Exports

A module-level `__all__` entry or an expression used to construct it can use an import.

### List of export names

```py
import foo

__all__ = ["foo"]
```

### Tuple of export names

```py
import foo

__all__ = ("foo",)
```

### Exported attribute

```py
from foo import bar

__all__ = [bar.__name__]
```

### Exported name expression

```py
from foo import bar

__all__ = [bar]
```

### Concatenated export attributes

```py
from foo import bar
from bar import baz

__all__ = [bar.__name__] + [baz.__name__]
```

### Mixed string and attribute exports

```py
from foo import bar
from foo import baz

__all__ = ["bar", baz.__name__]
```

## Type alias annotations

Imports referenced by a type alias or its annotation are treated as used.

### Direct type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar

bar: TypeAlias = Bar
```

### Quoted type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar

bar: TypeAlias = "Bar"
```

### Class type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar


class A:
    bar: TypeAlias = Bar
```

### Quoted class type alias value

```py
from typing_extensions import TypeAlias
from foo import Bar


class A:
    bar: TypeAlias = "Bar"
```

### TypeAlias annotation only

```py
from typing_extensions import TypeAlias

bar: TypeAlias
```

## Annotations on imports

Annotating an imported binding can use another imported name as its annotation.

### Annotated imported binding

```py
from a import b, c

b: c
print(b)
```
