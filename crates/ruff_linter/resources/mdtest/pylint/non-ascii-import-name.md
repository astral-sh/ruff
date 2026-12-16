# `non-ascii-import-name` (`PLC2403`)

```toml
target-version = "py315"
lint.select = ["PLC2403"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Import bindings

Ruff reports non-ASCII import aliases in both `from` and direct imports; ASCII aliases are accepted.

```py
# snapshot: non-ascii-import-name
from os.path import join as łos  # Error
from os.path import join as los  # OK

# snapshot: non-ascii-import-name
import os.path.join as łos  # Error
import os.path.join as los  # OK
```

```snapshot
error[PLC2403]: Module alias `łos` contains a non-ASCII character
 --> src/mdtest_snippet.py:2:29
  |
2 | from os.path import join as łos  # Error
  |                             ^^^
help: Use an ASCII-only alias


error[PLC2403]: Module alias `łos` contains a non-ASCII character
 --> src/mdtest_snippet.py:6:24
  |
6 | import os.path.join as łos  # Error
  |                        ^^^
help: Use an ASCII-only alias
```

Without an alias, a non-ASCII module or imported member name is reported and Ruff suggests an ASCII alias.

```py
# snapshot: non-ascii-import-name
import os.path.łos  # Error (recommend an ASCII alias)
import os.path.los  # OK

# snapshot: non-ascii-import-name
from os.path import łos  # Error (recommend an ASCII alias)
from os.path import los  # OK
```

```snapshot
error[PLC2403]: Module name `os.path.łos` contains a non-ASCII character
 --> src/mdtest_snippet.py:9:8
  |
9 | import os.path.łos  # Error (recommend an ASCII alias)
  |        ^^^^^^^^^^^
help: Use an ASCII-only alias


error[PLC2403]: Module name `łos` contains a non-ASCII character
  --> src/mdtest_snippet.py:13:21
   |
13 | from os.path import łos  # Error (recommend an ASCII alias)
   |                     ^^^
help: Use an ASCII-only alias
```

A non-ASCII segment in the source module does not make an ASCII bound name invalid. An explicit ASCII alias is also accepted.

```py
from os.path.łos import foo  # OK
from os.path.los import foo  # OK

from os.path import łos as foo  # OK
from os.path import los as foo  # OK
```
