# `implicit-namespace-package` (`INP001`)

```toml
target-version = "py315"
lint.select = ["INP001"]
```

## Python module in a directory without an initializer

A Python module below the project root is reported when its directory has no `__init__.py`.

`test_fail_nonempty/example.py`:

```py
print('hi')  # snapshot: implicit-namespace-package

```

```snapshot
error[INP001]: File `/src/test_fail_nonempty/example.py` is part of an implicit namespace package. Add an `__init__.py`.
--> src/test_fail_nonempty/example.py:1:1
```

## Suppressing the diagnostic

A first-line `noqa` suppresses the file-level diagnostic.

`test_ignored/example.py`:

```py
import os  # noqa: INP001

```

## PEP 723 script

A file containing inline script metadata is treated as a script rather than a package module.

`test_pass_pep723/script.py`:

```py
# /// script
# requires-python = ">=3.11"
# dependencies = [
#   "requests<3",
#   "rich",
# ]
# ///

import requests
from rich.pretty import pprint

resp = requests.get("https://peps.python.org/api/peps.json")
data = resp.json()
pprint([(k, v["title"]) for k, v in data.items()][:10])

```

## Stub file

A stub file does not require a package initializer, even when it is empty.

`test_pass_pyi/example.pyi`:

```pyi
```

## Extensionless script

An extensionless command is not treated as an importable Python module.

`test_pass_script/script`:

```py
#!/usr/bin/env python3

print("Hello, INP001!")

```

## Shebang in a Python file

A Python file whose first line is a shebang is treated as a script.

`test_pass_shebang/example.py`:

```py
#!/bin/env/python
print('hi')

```
