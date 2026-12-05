# `future-feature-not-defined` (`F407`)

```toml
target-version = "py315"
lint.select = ["F407"]
```

## Feature names

Known future features are accepted. An unknown feature is reported at the imported name.

```py
from __future__ import print_function

# snapshot: future-feature-not-defined
from __future__ import non_existent_feature
```

```snapshot
error[F407]: Future feature `non_existent_feature` is not defined
 --> src/mdtest_snippet.py:4:24
  |
4 | from __future__ import non_existent_feature
  |                        ^^^^^^^^^^^^^^^^^^^^
```

## Known feature with Pyflakes enabled

```toml
target-version = "py315"
lint.select = ["F"]
```

A known future import does not trigger another Pyflakes diagnostic.

```py
from __future__ import division
```

## Imported feature names

```toml
target-version = "py315"
lint.select = ["F"]
```

Known future features also bind names that can be used in the module.

```py
from __future__ import division
from __future__ import print_function

assert print_function is not division
```

## Unknown feature with Pyflakes enabled

```toml
target-version = "py315"
lint.select = ["F"]
```

A missing feature is still reported when the whole family is enabled.

```py
# error: [future-feature-not-defined] "Future feature `print_statement` is not defined"
from __future__ import print_statement
```

## Wildcard future import

```toml
target-version = "py315"
lint.select = ["F"]
```

A wildcard is not a defined future feature; Ruff highlights the `*` itself.

```py
# snapshot: future-feature-not-defined
from __future__ import *
```

```snapshot
error[F407]: Future feature `*` is not defined
 --> src/mdtest_snippet.py:2:24
  |
2 | from __future__ import *
  |                        ^
```
