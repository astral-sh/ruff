# `pytest-incorrect-pytest-import` (`PT013`)

```toml
target-version = "py315"
lint.select = ["PT013"]
```

## Importing pytest

Use `import pytest`, optionally with its redundant self-alias, rather than renaming pytest or
importing its members directly. Imports from other modules and relative imports are not affected.

`PT013.py`:

```py
# OK

import pytest
import pytest as pytest
from notpytest import fixture
from . import fixture
from .pytest import fixture

# Error

# snapshot: pytest-incorrect-pytest-import
import pytest as other_name

# snapshot: pytest-incorrect-pytest-import
from pytest import fixture

# snapshot: pytest-incorrect-pytest-import
from pytest import fixture as other_name
```

```snapshot
error[PT013]: Incorrect import of `pytest`; use `import pytest` instead
  --> src/PT013.py:12:1
   |
12 | import pytest as other_name
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PT013]: Incorrect import of `pytest`; use `import pytest` instead
  --> src/PT013.py:15:1
   |
15 | from pytest import fixture
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PT013]: Incorrect import of `pytest`; use `import pytest` instead
  --> src/PT013.py:18:1
   |
18 | from pytest import fixture as other_name
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
