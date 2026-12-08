# `banned-module-level-imports` (`TID253`)

Ruff reports imports of configured modules at the module level, so expensive dependencies can be
loaded only where they are needed. The ban includes imports from those modules and their submodules.

```toml
target-version = "py315"

[lint]
select = ["TID253"]

[lint.flake8-tidy-imports]
banned-module-level-imports = ["torch", "tensorflow"]
```

## Module-level imports

For `import` statements, the diagnostic highlights the imported name. For `from` imports, it
highlights the complete statement, including wildcard and multiple-name imports.

```py
# snapshot: banned-module-level-imports
import torch
```

```snapshot
error[TID253]: `torch` is banned at the module level
 --> src/mdtest_snippet.py:2:8
  |
2 | import torch
  |        ^^^^^
```

```py
# snapshot: banned-module-level-imports
from torch import *
```

```snapshot
error[TID253]: `torch` is banned at the module level
 --> src/mdtest_snippet.py:4:1
  |
4 | from torch import *
  | ^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: banned-module-level-imports
from tensorflow import a, b, c
```

```snapshot
error[TID253]: `tensorflow` is banned at the module level
 --> src/mdtest_snippet.py:6:1
  |
6 | from tensorflow import a, b, c
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

An alias does not avoid the ban, and the diagnostic includes the alias in its range.

```py
# snapshot: banned-module-level-imports
import torch as torch_wearing_a_trenchcoat
```

```snapshot
error[TID253]: `torch` is banned at the module level
 --> src/mdtest_snippet.py:8:8
  |
8 | import torch as torch_wearing_a_trenchcoat
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

An import following another statement on the same line is still at module level.

<!-- fmt:off -->

```py
# snapshot: banned-module-level-imports
x = 1; import tensorflow
```

<!-- fmt:on -->

```snapshot
error[TID253]: `tensorflow` is banned at the module level
  --> src/mdtest_snippet.py:10:15
   |
10 | x = 1; import tensorflow
   |               ^^^^^^^^^^
```

Banning a module also bans its submodules, whether imported directly or through a `from` import.

```py
# snapshot: banned-module-level-imports
import torch.foo.bar
```

```snapshot
error[TID253]: `torch` is banned at the module level
  --> src/mdtest_snippet.py:12:8
   |
12 | import torch.foo.bar
   |        ^^^^^^^^^^^^^
```

```py
# snapshot: banned-module-level-imports
from tensorflow.foo import bar
```

```snapshot
error[TID253]: `tensorflow` is banned at the module level
  --> src/mdtest_snippet.py:14:1
   |
14 | from tensorflow.foo import bar
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: [banned-module-level-imports] "`torch` is banned at the module level"
from torch.foo.bar import *
```

Imports nested inside functions or a `TYPE_CHECKING` block are allowed.

```py
def my_cool_function():
    import tensorflow.foo.bar


def another_cool_function():
    from torch.foo import bar


def import_alias():
    from torch.foo import bar


if TYPE_CHECKING:
    import torch
```
