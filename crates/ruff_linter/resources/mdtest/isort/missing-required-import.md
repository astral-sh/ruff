# `missing-required-import` (`I002`)

```toml
target-version = "py315"
src = ["."]
lint.select = ["I002"]
lint.isort.required-imports = ["from __future__ import annotations"]
```

## Relative future import

A relative import from `.__future__` does not satisfy a required absolute future import.

`required_imports/relative_future_import.py`:

<!-- fmt:off -->

```py
from .__future__ import division  # snapshot: missing-required-import

```

<!-- fmt:on -->

```snapshot
error[I002]: Missing required import: `from __future__ import annotations`
--> src/required_imports/relative_future_import.py:1:1
help: Insert required import: `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | from .__future__ import division  # snapshot: missing-required-import
  |
```

## Required ordinary imports

```toml
target-version = "py315"
src = ["."]
lint.select = ["I002"]
lint.isort.required-imports = ["import this"]
```

A required ordinary import is inserted after future imports.

### With a module docstring

The module docstring remains before both imports.

`required_imports/docstring_future_import.py`:

<!-- fmt:off -->

```py
"a docstring"  # snapshot: missing-required-import
from __future__ import annotations
# EOF

```

<!-- fmt:on -->

```snapshot
error[I002]: Missing required import: `import this`
--> src/required_imports/docstring_future_import.py:1:1
help: Insert required import: `import this`
  |
2 | from __future__ import annotations
3 + import this
4 | # EOF
  |
```

### Without a module docstring

The same insertion order applies when the future import is the first statement.

`required_imports/future_import.py`:

<!-- fmt:off -->

```py
from __future__ import annotations  # snapshot: missing-required-import
# EOF

```

<!-- fmt:on -->

```snapshot
error[I002]: Missing required import: `import this`
--> src/required_imports/future_import.py:1:1
help: Insert required import: `import this`
  |
1 | from __future__ import annotations  # snapshot: missing-required-import
2 + import this
3 | # EOF
  |
```

## Required dotted aliases

A required alias of a dotted module is not rewritten as a member import.

```toml
target-version = "py315"
src = []
lint.select = ["I002", "PLR0402"]
lint.isort.required-imports = ["import concurrent.futures as futures"]
```

### Dotted module alias

The alias is accepted alongside the manual-from-import rule.

`required_imports/plr0402_skip.py`:

```py
import concurrent.futures as futures

1
```

## Required imports and unused imports

Imports listed as required are exempt from the unused-import rule. An unlisted module and a module imported under the wrong alias are still reported.

```toml
target-version = "py315"
src = []
lint.select = ["I002", "F401"]
lint.isort.required-imports = ["import os", "import shelve as alias", "from typing import List", "from typing import Set as SetAlias", "import urllib.parse"]
```

`required_imports/unused.py`:

```py
# Unused, but marked as required.
import os

# Unused, _not_ marked as required.
# snapshot: unused-import
import sys

# Unused, _not_ marked as required (due to the alias).
# snapshot: unused-import
import pathlib as non_alias

# Unused, marked as required.
import shelve as alias

# Unused, but marked as required.
from typing import List

# Unused, but marked as required.
from typing import Set as SetAlias

# Unused, but marked as required.
import urllib.parse
```

```snapshot
error[F401]: `sys` imported but unused
 --> src/required_imports/unused.py:6:8
  |
6 | import sys
  |        ^^^
help: Remove unused import: `sys`
  |
5 | # snapshot: unused-import
  - import sys
6 |
  |


error[F401]: `pathlib` imported but unused
  --> src/required_imports/unused.py:10:19
   |
10 | import pathlib as non_alias
   |                   ^^^^^^^^^
help: Remove unused import: `pathlib`
   |
9  | # snapshot: unused-import
   - import pathlib as non_alias
10 |
   |
```

## Required identity alias on an import

```toml
target-version = "py315"
src = []
lint.select = ["I002", "PLC0414"]
lint.isort.required-imports = ["import this as this"]
```

An import using the configured identity alias satisfies the required import. The alias is still
reported by `PLC0414`, but Ruff withholds its normal fix because removing it would violate the
required-import setting.

`required_imports/this_this.py`:

```py
# snapshot: useless-import-alias
import this as this
```

```snapshot
error[PLC0414]: Required import does not rename original package.
 --> src/required_imports/this_this.py:2:8
  |
2 | import this as this
  |        ^^^^^^^^^^^^
help: Change required import or disable rule.
```

## Required identity alias on a from-import

```toml
target-version = "py315"
src = []
lint.select = ["I002", "PLC0414"]
lint.isort.required-imports = ["from module import this as this"]
```

The same restriction applies when the required identity alias belongs to a `from` import.

`required_imports/this_this_from.py`:

```py
# snapshot: useless-import-alias
from module import this as this
```

```snapshot
error[PLC0414]: Required import does not rename original package.
 --> src/required_imports/this_this_from.py:2:20
  |
2 | from module import this as this
  |                    ^^^^^^^^^^^^
help: Change required import or disable rule.
```
