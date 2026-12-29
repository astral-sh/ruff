# `star-import` (`F403`)

```toml
target-version = "py315"
lint.select = ["F403"]
```

## Wildcard imports and suppressions

A wildcard import is reported because its imported names cannot be determined. An unrelated `noqa`
code does not suppress this diagnostic.

```py
# snapshot: star-import
from F634 import *

# error: [star-import] "`from F634 import *` used; unable to detect undefined names"
from F634 import *  # noqa: E501
```

```snapshot
error[F403]: `from F634 import *` used; unable to detect undefined names
 --> src/mdtest_snippet.py:2:1
  |
2 | from F634 import *
  | ^^^^^^^^^^^^^^^^^^
```

An unqualified `noqa`, or one naming `F403`, suppresses the warning.

```py
from F634 import *  # noqa
from F634 import *  # noqa: F403
from F634 import *  # noqa: F403, E501
```

## Relative future wildcard import

```toml
target-version = "py313"
lint.select = ["F403"]
```

A relative import from `.__future__` is an ordinary wildcard import in Python 3.13 and is reported.

```py
# snapshot: star-import
from .__future__ import *
```

```snapshot
error[F403]: `from .__future__ import *` used; unable to detect undefined names
 --> src/mdtest_snippet.py:2:1
  |
2 | from .__future__ import *
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
```
