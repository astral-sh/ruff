# `late-future-import` (`F404`)

```toml
target-version = "py315"
lint.select = ["F404"]
```

## Import after an ordinary import

A module docstring and earlier future imports are allowed. A future import following an ordinary
import is reported; importing the `__future__` module normally remains legal.

```py
"""Docstring"""

from __future__ import absolute_import

from collections import namedtuple

# snapshot: late-future-import
from __future__ import print_function

import __future__
```

```snapshot
error[F404]: `from __future__` imports must occur at the beginning of the file
 --> src/mdtest_snippet.py:8:1
  |
8 | from __future__ import print_function
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Non-docstring expression

A second string expression is not the module docstring, so a future import after it is too late.

```py
"""Docstring"""

"""Non-docstring"""

# error: [late-future-import] "`from __future__` imports must occur at the beginning of the file"
from __future__ import absolute_import
```

## Module docstring with Pyflakes enabled

```toml
target-version = "py315"
lint.select = ["F"]
```

A docstring before a future import is accepted with the full Pyflakes family enabled.

```py
"docstring is allowed before future import"

from __future__ import division
```

## Assignment before a future import

```toml
target-version = "py315"
lint.select = ["F"]
```

An assignment before the import makes it late.

```py
x = 5
# error: [late-future-import] "`from __future__` imports must occur at the beginning of the file"
from __future__ import division
```

## Used import before a future import

```toml
target-version = "py315"
lint.select = ["F"]
```

The earlier ordinary import can be used without changing the future-import diagnostic.

```py
from foo import bar

# error: [late-future-import] "`from __future__` imports must occur at the beginning of the file"
from __future__ import division

bar
```
