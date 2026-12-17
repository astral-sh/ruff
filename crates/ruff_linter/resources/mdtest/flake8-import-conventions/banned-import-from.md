# `banned-import-from` (`ICN003`)

```toml
target-version = "py315"
lint.select = ["ICN003"]
lint.flake8-import-conventions.banned-from = ["logging.config", "typing", "pandas"]
```

## Banned from imports

A configured module cannot appear in a `from` import, including imports of several members or `*`.

```py
from logging.config import BaseConfigurator  # snapshot: banned-import-from

```

```snapshot
error[ICN003]: Members of `logging.config` should not be imported explicitly
 --> src/mdtest_snippet.py:1:1
  |
1 | from logging.config import BaseConfigurator  # snapshot: banned-import-from
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
from typing import Any, Dict  # snapshot: banned-import-from

```

```snapshot
error[ICN003]: Members of `typing` should not be imported explicitly
 --> src/mdtest_snippet.py:3:1
  |
3 | from typing import Any, Dict  # snapshot: banned-import-from
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
from typing import *  # snapshot: banned-import-from

```

```snapshot
error[ICN003]: Members of `typing` should not be imported explicitly
 --> src/mdtest_snippet.py:5:1
  |
5 | from typing import *  # snapshot: banned-import-from
  | ^^^^^^^^^^^^^^^^^^^^
```

```py
from pandas import DataFrame  # snapshot: banned-import-from
from pandas import *  # error: [banned-import-from] "Members of `pandas` should not be imported explicitly"

```

```snapshot
error[ICN003]: Members of `pandas` should not be imported explicitly
 --> src/mdtest_snippet.py:7:1
  |
7 | from pandas import DataFrame  # snapshot: banned-import-from
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Importing the configured module directly is accepted.

```py
import logging.config  # ok
import typing  # ok
import pandas  # ok

```
