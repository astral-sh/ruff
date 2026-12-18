# `subprocess-run-with-universal-newlines` (`UP021`)

```toml
target-version = "py315"
lint.select = ["UP021"]
```

## The text keyword

The deprecated `universal_newlines` keyword is replaced with `text`.

```py
import subprocess
from subprocess import run

# Errors
# snapshot: subprocess-run-with-universal-newlines
subprocess.run(["foo"], universal_newlines=True, check=True)
```

```snapshot
error[UP021]: `universal_newlines` is deprecated, use `text`
 --> src/mdtest_snippet.py:6:25
  |
6 | subprocess.run(["foo"], universal_newlines=True, check=True)
  |                         ^^^^^^^^^^^^^^^^^^
help: Replace with `text` keyword argument
  |
5 | # snapshot: subprocess-run-with-universal-newlines
  - subprocess.run(["foo"], universal_newlines=True, check=True)
6 + subprocess.run(["foo"], text=True, check=True)
7 | # snapshot: subprocess-run-with-universal-newlines
  |
```

If `text` is already provided, the redundant deprecated keyword is removed.

```py
# snapshot: subprocess-run-with-universal-newlines
subprocess.run(["foo"], universal_newlines=True, text=True)
```

```snapshot
error[UP021]: `universal_newlines` is deprecated, use `text`
 --> src/mdtest_snippet.py:8:25
  |
8 | subprocess.run(["foo"], universal_newlines=True, text=True)
  |                         ^^^^^^^^^^^^^^^^^^
help: Replace with `text` keyword argument
  |
7 | # snapshot: subprocess-run-with-universal-newlines
  - subprocess.run(["foo"], universal_newlines=True, text=True)
8 + subprocess.run(["foo"], text=True)
9 | # snapshot: subprocess-run-with-universal-newlines
  |
```

The same replacement applies when `run` is directly imported.

```py
# snapshot: subprocess-run-with-universal-newlines
run(["foo"], universal_newlines=True, check=False)
```

```snapshot
error[UP021]: `universal_newlines` is deprecated, use `text`
  --> src/mdtest_snippet.py:10:14
   |
10 | run(["foo"], universal_newlines=True, check=False)
   |              ^^^^^^^^^^^^^^^^^^
help: Replace with `text` keyword argument
   |
9  | # snapshot: subprocess-run-with-universal-newlines
   - run(["foo"], universal_newlines=True, check=False)
10 + run(["foo"], text=True, check=False)
11 | # OK
   |
```

Calls without the deprecated keyword are not reported.

```py
# OK
subprocess.run(["foo"], check=True)
```
