# `suspicious-subprocess-import` (`S404`)

```toml
preview = true
target-version = "py315"
lint.select = ["S404"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-subprocess-import
import subprocess
```

```snapshot
error[S404]: `subprocess` module is possibly insecure
 --> src/mdtest_snippet.py:2:8
  |
2 | import subprocess
  |        ^^^^^^^^^^
```

```py
# snapshot: suspicious-subprocess-import
from subprocess import Popen
```

```snapshot
error[S404]: `subprocess` module is possibly insecure
 --> src/mdtest_snippet.py:4:6
  |
4 | from subprocess import Popen
  |      ^^^^^^^^^^
```

```py
# error: 6 [suspicious-subprocess-import] "`subprocess` module is possibly insecure"
from subprocess import Popen as pop
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import subprocess
from subprocess import Popen
from subprocess import Popen as pop
```
