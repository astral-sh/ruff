# Imports from a module

## A single name

In preview, a single imported name can exceed the line width. A magic trailing
comma still forces a split, and parentheses keep comments inside the alias.

```toml
line-width = 32

[[case]]
name = "default"

[[case]]
name = "ignore comma"
magic-trailing-comma = "ignore"
```

```py
from package.submodule import handler
from package.submodule import (handler,)
from package.submodule import (
    handler as  # alias
    callback
)
```

```snapshot
--- default (stable), ignore comma (stable)
from package.submodule import (
    handler,
)
from package.submodule import (
    handler,
)
from package.submodule import (
    handler as  # alias
    callback,
)

--- default (preview)
from package.submodule import handler
from package.submodule import (
    handler,
)
from package.submodule import (
    handler as  # alias
    callback,
)

--- ignore comma (preview)
from package.submodule import handler
from package.submodule import handler
from package.submodule import (
    handler as  # alias
    callback,
)
```
