# `unsorted-imports` (`I001`)

```toml
lint.select = ["I001"]
```

## Trailing commas in `from` imports

### A single aliased member

A single aliased member is not split, so the trailing comma is respected.

```py
from glob import (
    glob as g,
)
```

### No aliased members

A statement without aliases is not split, so the trailing comma is respected.

```py
from sys import (
    argv,
    stderr,
)
```

### One plain name and several aliased members

Each aliased member gets its own statement. The trailing comma on the original
import should not force any of the single-member statements onto multiple lines.

```py
# snapshot: unsorted-imports
from aws_cdk import (
    NestedStack,
    aws_ecr as ecr,
    aws_ecs as ecs,
    aws_events as events,
    aws_events_targets as targets,
    aws_iam as iam,
    aws_logs as logs,
)
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/mdtest_snippet.py:2:1
   |
 2 | / from aws_cdk import (
 3 | |     NestedStack,
 4 | |     aws_ecr as ecr,
 5 | |     aws_ecs as ecs,
 6 | |     aws_events as events,
 7 | |     aws_events_targets as targets,
 8 | |     aws_iam as iam,
 9 | |     aws_logs as logs,
10 | | )
   | |_^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from aws_cdk import (
  -     NestedStack,
  -     aws_ecr as ecr,
  -     aws_ecs as ecs,
  -     aws_events as events,
  -     aws_events_targets as targets,
  -     aws_iam as iam,
  -     aws_logs as logs,
  - )
2 + from aws_cdk import NestedStack
3 + from aws_cdk import aws_ecr as ecr
4 + from aws_cdk import aws_ecs as ecs
5 + from aws_cdk import aws_events as events
6 + from aws_cdk import aws_events_targets as targets
7 + from aws_cdk import aws_iam as iam
8 + from aws_cdk import aws_logs as logs
  |
```

### Multiple plain names

Multiple non-aliased members keep the trailing comma when split from aliases.

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from m import (a, b, c as d,)
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/mdtest_snippet.py:2:1
  |
2 | from m import (a, b, c as d,)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from m import (a, b, c as d,)
2 + from m import (
3 +     a,
4 +     b,
5 + )
6 + from m import c as d
  |
```

### Duplicate plain names

Only one plain name remains after deduplication, so each import fits on one line.

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from m import (a, a, c as d,)
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/mdtest_snippet.py:2:1
  |
2 | from m import (a, a, c as d,)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from m import (a, a, c as d,)
2 + from m import a
3 + from m import c as d
  |
```

## Standard-library import organization

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Direct imports before `from` imports

Within a standard-library import block, direct imports precede `from` imports.

`import_from_after_import.py`:

```py
# snapshot: unsorted-imports
from collections import Collection
import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/import_from_after_import.py:2:1
  |
2 | / from collections import Collection
3 | | import os
  | |_________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + import os
3 | from collections import Collection
  - import os
  |
```

### Duplicate direct imports

Duplicate direct imports are removed while distinct aliases remain.

`deduplicate_imports.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import os
import os
import os as os1
import os as os2

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/deduplicate_imports.py:2:1
  |
2 | / import os
3 | | import os
4 | | import os as os1
5 | | import os as os2
  | |________________^
help: Organize imports
  |
2 | import os
  - import os
3 | import os as os1
  |
```

### Combining `from` imports

Members imported from the same module are combined and sorted. A long member list wraps
across lines.

`combine_import_from.py`:

```py
# snapshot: unsorted-imports
from collections import Awaitable
from collections import AsyncIterable
from collections import Collection
from collections import ChainMap
from collections import MutableSequence, MutableMapping
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/combine_import_from.py:2:1
  |
2 | / from collections import Awaitable
3 | | from collections import AsyncIterable
4 | | from collections import Collection
5 | | from collections import ChainMap
6 | | from collections import MutableSequence, MutableMapping
  | |_______________________________________________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from collections import Awaitable
  - from collections import AsyncIterable
  - from collections import Collection
  - from collections import ChainMap
  - from collections import MutableSequence, MutableMapping
2 + from collections import (
3 +     AsyncIterable,
4 +     Awaitable,
5 +     ChainMap,
6 +     Collection,
7 +     MutableMapping,
8 +     MutableSequence,
9 + )
  |
```

### Separating future imports

Future statements form their own section, followed by a blank line and sorted standard-library
imports.

`separate_future_imports.py`:

```py
# snapshot: unsorted-imports
import sys
import os
from __future__ import annotations
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/separate_future_imports.py:2:1
  |
2 | / import sys
3 | | import os
4 | | from __future__ import annotations
  | |__________________________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - import sys
  - import os
2 | from __future__ import annotations
3 +
4 + import os
5 + import sys
  |
```

### Already sorted imports

An already sorted standard-library import block does not need an edit.

`no_reorder_within_section.py`:

```py
# OK
import os
import sys
```

## Third-party imports

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Separating third-party imports

Standard-library imports form a section before third-party imports; both sections are sorted.

`separate_third_party_imports.py`:

```py
# snapshot: unsorted-imports
import pandas as pd
import sys
import numpy as np
import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/separate_third_party_imports.py:2:1
  |
2 | / import pandas as pd
3 | | import sys
4 | | import numpy as np
5 | | import os
  | |_________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - import pandas as pd
2 + import os
3 | import sys
4 +
5 | import numpy as np
  - import os
6 + import pandas as pd
  |
```

### Natural ordering

Numeric suffixes in module names sort in natural order, and imported members are sorted too.

`natural_order.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import numpy1
import numpy10
import numpy2
from numpy import (
    cos,
    int8,
    sin,
    int32,
    int64,
    tan,
    uint8,
    uint16,
    int16,
    uint32,
    uint64,
)

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/natural_order.py:2:1
   |
 2 | / import numpy1
 3 | | import numpy10
 4 | | import numpy2
 5 | | from numpy import (
 6 | |     cos,
 7 | |     int8,
 8 | |     sin,
 9 | |     int32,
10 | |     int64,
11 | |     tan,
12 | |     uint8,
13 | |     uint16,
14 | |     int16,
15 | |     uint32,
16 | |     uint64,
17 | | )
   | |_^
help: Organize imports
   |
2  | import numpy1
3  + import numpy2
4  | import numpy10
   - import numpy2
5  | from numpy import (
6  |     cos,
7  |     int8,
   -     sin,
8  +     int16,
9  |     int32,
10 |     int64,
11 +     sin,
12 |     tan,
13 |     uint8,
14 |     uint16,
   -     int16,
15 |     uint32,
   |
```

## Relative imports

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Relative import levels

Imports from parent packages precede imports from the current package.

`order_relative_imports_by_level.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from .a import a
from ..a import a
from ..b import a
from .b import a

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/order_relative_imports_by_level.py:2:1
  |
2 | / from .a import a
3 | | from ..a import a
4 | | from ..b import a
5 | | from .b import a
  | |________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from .a import a
2 | from ..a import a
3 | from ..b import a
4 + from .a import a
5 | from .b import a
  |
```

### Wildcard imports

A wildcard import comes before named imports from the same relative module.

`star_before_others.py`:

```py
# snapshot: unsorted-imports
from .logging import config_logging
from .settings import ENV
from .settings import *
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/star_before_others.py:2:1
  |
2 | / from .logging import config_logging
3 | | from .settings import ENV
4 | | from .settings import *
  | |_______________________^
help: Organize imports
  |
2 | from .logging import config_logging
3 + from .settings import *
4 | from .settings import ENV
  - from .settings import *
  |
```

## Comments and formatting

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Comments on aliased imports

When imports are reorganized, comments attached to members and aliases remain associated with them.

`as_imports_comments.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from foo import (  # Comment on `foo`
    Member as Alias,  # Comment on `Alias`
)

from bar import (  # Comment on `bar`
    Member,  # Comment on `Member`
)

from baz import (  # Comment on `baz`
    Member as Alias  # Comment on `Alias`
)

from bop import (  # Comment on `bop`
    Member  # Comment on `Member`
)

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/as_imports_comments.py:2:1
   |
 2 | / from foo import (  # Comment on `foo`
 3 | |     Member as Alias,  # Comment on `Alias`
 4 | | )
 5 | |
 6 | | from bar import (  # Comment on `bar`
 7 | |     Member,  # Comment on `Member`
 8 | | )
 9 | |
10 | | from baz import (  # Comment on `baz`
11 | |     Member as Alias  # Comment on `Alias`
12 | | )
13 | |
14 | | from bop import (  # Comment on `bop`
15 | |     Member  # Comment on `Member`
16 | | )
   | |_^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from foo import (  # Comment on `foo`
  -     Member as Alias,  # Comment on `Alias`
  - )
  -
2 | from bar import (  # Comment on `bar`
3 |     Member,  # Comment on `Member`
  - )
  -
  - from baz import (  # Comment on `baz`
  -     Member as Alias  # Comment on `Alias`
4 | )
  -
  - from bop import (  # Comment on `bop`
  -     Member  # Comment on `Member`
5 + from baz import Member as Alias  # Comment on `baz`  # Comment on `Alias`
6 + from bop import Member  # Comment on `bop`  # Comment on `Member`
7 + from foo import (  # Comment on `foo`
8 +     Member as Alias,  # Comment on `Alias`
9 | )
  |
```

### Line-length boundaries

An indented import is wrapped when it exceeds the line length, while shorter imports remain on one line.

`fit_line_length.py`:

<!-- fmt:off -->

```py
from line_with_88 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
from line_with_89 import (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
)

if indented:
    # snapshot: unsorted-imports
    from line_with_88 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    from line_with_89 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    from line_with_90 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    from line_with_91 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    from line_with_92 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    from line_with_93 import (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    )

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/fit_line_length.py:8:5
   |
 8 | /     from line_with_88 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
 9 | |     from line_with_89 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
10 | |     from line_with_90 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
11 | |     from line_with_91 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
12 | |     from line_with_92 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
13 | |     from line_with_93 import (
14 | |         aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
15 | |     )
   | |_____^
help: Organize imports
   |
8  |     from line_with_88 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   -     from line_with_89 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   -     from line_with_90 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   -     from line_with_91 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
   -     from line_with_92 import aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
9  +     from line_with_89 import (
10 +         aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
11 +     )
12 +     from line_with_90 import (
13 +         aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
14 +     )
15 +     from line_with_91 import (
16 +         aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
17 +     )
18 +     from line_with_92 import (
19 +         aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
20 +     )
21 |     from line_with_93 import (
   |
```

### Widths of trailing comments

Trailing comments count toward an import’s width; a preceding comment does not. Unicode characters count by their displayed width.

`fit_line_length_comment.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import a
# Don't take this comment into account when determining whether the next import can fit on one line.
from b import c
from d import e  # Do take this comment into account when determining whether the next import can fit on one line.
# The next import fits on one line.
from f import g  # 012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ
# The next import doesn't fit on one line.
from h import i  # 012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/fit_line_length_comment.py:2:1
  |
2 | / import a
3 | | # Don't take this comment into account when determining whether the next import can fit on one line.
4 | | from b import c
5 | | from d import e  # Do take this comment into account when determining whether the next import can fit on one line.
6 | | # The next import fits on one line.
7 | | from f import g  # 012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ
8 | | # The next import doesn't fit on one line.
9 | | from h import i  # 012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9
  | |_______________^
help: Organize imports
   |
2  | import a
3  +
4  | # Don't take this comment into account when determining whether the next import can fit on one line.
5  | from b import c
   - from d import e  # Do take this comment into account when determining whether the next import can fit on one line.
6  + from d import (
7  +     e,  # Do take this comment into account when determining whether the next import can fit on one line.
8  + )
9  +
10 | # The next import fits on one line.
11 | from f import g  # 012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ
12 +
13 | # The next import doesn't fit on one line.
   - from h import i  # 012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9
14 + from h import (
15 +     i,  # 012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9
16 + )
   |
```

### Preserving comment order

A comment block remains with its associated import when nearby imports are sorted.

`preserve_comment_order.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import io
# Old MacDonald had a farm,
# EIEIO
# And on his farm he had a cow,
# EIEIO
# With a moo-moo here and a moo-moo there
# Here a moo, there a moo, everywhere moo-moo
# Old MacDonald had a farm,
# EIEIO
from errno import EIO
import abc
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/preserve_comment_order.py:2:1
   |
 2 | / import io
 3 | | # Old MacDonald had a farm,
 4 | | # EIEIO
 5 | | # And on his farm he had a cow,
 6 | | # EIEIO
 7 | | # With a moo-moo here and a moo-moo there
 8 | | # Here a moo, there a moo, everywhere moo-moo
 9 | | # Old MacDonald had a farm,
10 | | # EIEIO
11 | | from errno import EIO
12 | | import abc
   | |__________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
2  + import abc
3  | import io
4  +
5  | # Old MacDonald had a farm,
--------------------------------------------------------------------------------
13 | from errno import EIO
   - import abc
   |
```

### Comments on wildcard imports

Wildcard and named imports remain separate, with their leading and trailing comments preserved.

`preserve_import_star.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from some_other_module import some_class
from some_other_module import *
# Above
from some_module import some_class  # Aside
# Above
from some_module import *  # Aside
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/preserve_import_star.py:2:1
  |
2 | / from some_other_module import some_class
3 | | from some_other_module import *
4 | | # Above
5 | | from some_module import some_class  # Aside
6 | | # Above
7 | | from some_module import *  # Aside
  | |_________________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from some_other_module import some_class
  - from some_other_module import *
2 | # Above
  - from some_module import some_class  # Aside
  - # Above
3 | from some_module import *  # Aside
4 +
5 + # Above
6 + from some_module import some_class  # Aside
7 + from some_other_module import *
8 + from some_other_module import some_class
  |
```

### Indentation without a logical indent token

Ruff detects the two-space indentation in a parenthesized import even when the file has no logical indentation token.

`two_space.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from math import (
  sin,
  tan,
  cos,
  nan,
  pi,
)

del sin, cos, tan, pi, nan

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/two_space.py:2:1
  |
2 | / from math import (
3 | |   sin,
4 | |   tan,
5 | |   cos,
6 | |   nan,
7 | |   pi,
8 | | )
  | |_^
help: Organize imports
  |
2 | from math import (
  -   sin,
  -   tan,
3 |   cos,
4 |   nan,
5 |   pi,
6 +   sin,
7 +   tan,
8 | )
  |
```

## Nested import blocks

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Conditional branches

Imports are organized independently inside each conditional branch.

`if_elif_else.py`:

```py
if "sdist" in cmds:
    _sdist = cmds["sdist"]
elif "setuptools" in sys.modules:
    from setuptools.command.sdist import sdist as _sdist
else:
    # snapshot: unsorted-imports
    from setuptools.command.sdist import sdist as _sdist
    from distutils.command.sdist import sdist as _sdist
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/if_elif_else.py:7:5
  |
7 | /     from setuptools.command.sdist import sdist as _sdist
8 | |     from distutils.command.sdist import sdist as _sdist
  | |_______________________________________________________^
help: Organize imports
  |
6 |     # snapshot: unsorted-imports
7 +     from distutils.command.sdist import sdist as _sdist
8 |     from setuptools.command.sdist import sdist as _sdist
  -     from distutils.command.sdist import sdist as _sdist
  |
```

### Match arms

Each match arm has its own import block and safe sorting edit.

`match_case.py`:

```py
match 1:
    case 1:
        # snapshot: unsorted-imports
        import sys
        import os
    case 2:
        # snapshot: unsorted-imports
        import collections
        import abc
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/match_case.py:4:9
  |
4 | /         import sys
5 | |         import os
  | |_________________^
help: Organize imports
  |
3 |         # snapshot: unsorted-imports
4 +         import os
5 |         import sys
  -         import os
6 |     case 2:
  |

error[I001]: Import block is un-sorted or un-formatted
 --> src/match_case.py:8:9
  |
8 | /         import collections
9 | |         import abc
  | |__________________^
help: Organize imports
  |
7 |         # snapshot: unsorted-imports
8 +         import abc
9 |         import collections
  -         import abc
  |
```

### Preserving indentation

Sorting an import block preserves the indentation of its enclosing branch.

`preserve_indentation.py`:

```py
if True:
    # snapshot: unsorted-imports
    import sys
    import os
else:
    # snapshot: unsorted-imports
    import sys
    import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/preserve_indentation.py:3:5
  |
3 | /     import sys
4 | |     import os
  | |_____________^
help: Organize imports
  |
2 |     # snapshot: unsorted-imports
3 +     import os
4 |     import sys
  -     import os
5 | else:
  |

error[I001]: Import block is un-sorted or un-formatted
 --> src/preserve_indentation.py:7:5
  |
7 | /     import sys
8 | |     import os
  | |_____________^
help: Organize imports
  |
6 |     # snapshot: unsorted-imports
7 +     import os
8 |     import sys
  -     import os
  |
```

## Name and alias ordering

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Similar names and aliases

Names, capitalization and aliases determine the order of otherwise similar imports.

`sort_similar_imports.py`:

```py
# snapshot: unsorted-imports
from a import b
from a import BAD as DEF
from a import B
from a import Boo as DEF
from a import B as Abc
from a import B as A
from a import B as DEF
from a import b as a
from a import b as x
from a import b as c
from b import c
from a import b as d
from a import b as y
from b import C
from b import c as d

import A
import a
import b
import B

import x as y
import x as A
import x as Y
import x
import x as a
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/sort_similar_imports.py:2:1
   |
 2 | / from a import b
 3 | | from a import BAD as DEF
 4 | | from a import B
 5 | | from a import Boo as DEF
 6 | | from a import B as Abc
 7 | | from a import B as A
 8 | | from a import B as DEF
 9 | | from a import b as a
10 | | from a import b as x
11 | | from a import b as c
12 | | from b import c
13 | | from a import b as d
14 | | from a import b as y
15 | | from b import C
16 | | from b import c as d
17 | |
18 | | import A
19 | | import a
20 | | import b
21 | | import B
22 | |
23 | | import x as y
24 | | import x as A
25 | | import x as Y
26 | | import x
27 | | import x as a
   | |_____________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
   - from a import b
2  + import A
3  + import a
4  + import B
5  + import b
6  + import x
7  + import x as A
8  + import x as Y
9  + import x as a
10 + import x as y
11 | from a import BAD as DEF
   - from a import B
   - from a import Boo as DEF
12 + from a import B, b
13 + from a import B as A
14 | from a import B as Abc
   - from a import B as A
15 | from a import B as DEF
16 + from a import Boo as DEF
17 | from a import b as a
   - from a import b as x
18 | from a import b as c
   - from b import c
19 | from a import b as d
20 + from a import b as x
21 | from a import b as y
   - from b import C
22 + from b import C, c
23 | from b import c as d
   -
   - import A
   - import a
   - import b
   - import B
   -
   - import x as y
   - import x as A
   - import x as Y
   - import x
   - import x as a
   |
```

### Unicode aliases

Unicode alias spellings are preserved while direct and `from` imports are sorted.

`unicode.py`:

```py
# snapshot: unsorted-imports
from astropy.constants import hbar as ℏ
from numpy import pi as π
import numpy as ℂℇℊℋℌℍℎℐℑℒℓℕℤΩℨKÅℬℭℯℰℱℹℴ
import numpy as CƐgHHHhIILlNZΩZKÅBCeEFio

h = 2 * π * ℏ
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/unicode.py:2:1
  |
2 | / from astropy.constants import hbar as ℏ
3 | | from numpy import pi as π
4 | | import numpy as ℂℇℊℋℌℍℎℐℑℒℓℕℤΩℨKÅℬℭℯℰℱℹℴ
5 | | import numpy as CƐgHHHhIILlNZΩZKÅBCeEFio
  | |________________________________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + import numpy as CƐgHHHhIILlNZΩZKÅBCeEFio
3 + import numpy as ℂℇℊℋℌℍℎℐℑℒℓℕℤΩℨKÅℬℭℯℰℱℹℴ
4 | from astropy.constants import hbar as ℏ
5 | from numpy import pi as π
  - import numpy as ℂℇℊℋℌℍℎℐℑℒℓℕℤΩℨKÅℬℭℯℰℱℹℴ
  - import numpy as CƐgHHHhIILlNZΩZKÅBCeEFio
6 |
  |
```

## Relative wildcard formatting

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Long type-ignore comment

A wildcard import remains on one line together with its long type-ignore comment.

`no_wrap_star.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from .subscription import * # type: ignore  # some very long comment explaining why this needs a type ignore
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/no_wrap_star.py:2:1
  |
2 | from .subscription import * # type: ignore  # some very long comment explaining why this needs a type ignore
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from .subscription import * # type: ignore  # some very long comment explaining why this needs a type ignore
2 + from .subscription import *  # type: ignore  # some very long comment explaining why this needs a type ignore
  |
```

## Case-sensitive sorting

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.case-sensitive = true
```

### Capitalization

With case-sensitive sorting enabled, uppercase names precede lowercase names.

`case_sensitive.py`:

```py
# snapshot: unsorted-imports
import A
import B
import b
import C
import d
import E
import f
from g import a, B, c
from h import A, b, C
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/case_sensitive.py:2:1
   |
 2 | / import A
 3 | | import B
 4 | | import b
 5 | | import C
 6 | | import d
 7 | | import E
 8 | | import f
 9 | | from g import a, B, c
10 | | from h import A, b, C
   | |_____________________^
help: Organize imports
   |
3  | import B
4  + import C
5  + import E
6  | import b
   - import C
7  | import d
   - import E
8  | import f
   - from g import a, B, c
   - from h import A, b, C
9  + from g import B, a, c
10 + from h import A, C, b
   |
```

## Sorting import types together

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.force-sort-within-sections = true
lint.isort.force-to-top = ["z"]
```

### Module and member aliases

Direct imports and `from` imports are sorted together by module, including aliases.

`force_sort_within_sections_with_as_names.py`:

```py
# snapshot: unsorted-imports
import encodings
from datetime import timezone as tz
from datetime import timedelta
import datetime as dt
import datetime
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/force_sort_within_sections_with_as_names.py:2:1
  |
2 | / import encodings
3 | | from datetime import timezone as tz
4 | | from datetime import timedelta
5 | | import datetime as dt
6 | | import datetime
  | |_______________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + import datetime
3 + import datetime as dt
4 + from datetime import timedelta
5 + from datetime import timezone as tz
6 | import encodings
  - from datetime import timezone as tz
  - from datetime import timedelta
  - import datetime as dt
  - import datetime
  |
```

## Sorting import types together with spacing

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.force-sort-within-sections = true
lint.isort.lines-between-types = 2
```

### Already interleaved imports

When import types are sorted together, the lines-between-types setting does not split them into separate groups.

`force_sort_within_sections_lines_between.py`:

```py
from a import x
import b
from c import y
import d
```

## From imports first

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.from-first = true
lint.isort.lines-between-types = 1
```

### Already sorted import types

A `from` import before a direct import, separated by one blank line, is already sorted under this setting.

`from_first.py`:

```py
from __future__ import blah

from os import path

import os
```

## Imports without sections

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.no-sections = true
```

### Already sorted imports

Without sections, otherwise different import categories can remain adjacent in a sorted block.

`no_sections.py`:

```py
from __future__ import annotations

import django.settings
import os
import pytz
import sys
from . import local
from library import foo
```

## Removing the standard-library section

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.section-order = ["future", "third-party", "first-party", "local-folder"]
lint.isort.force-sort-within-sections = true
```

### Standard-library names in the default section

When the standard-library section is omitted, its imports are sorted together with imports in the default section.

`no_standard_library.py`:

```py
# snapshot: unsorted-imports
from __future__ import annotations

import os
import django.settings
from library import foo
import pytz

from . import local
import sys
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/no_standard_library.py:2:1
   |
 2 | / from __future__ import annotations
 3 | |
 4 | | import os
 5 | | import django.settings
 6 | | from library import foo
 7 | | import pytz
 8 | |
 9 | | from . import local
10 | | import sys
   | |__________^
help: Organize imports
   |
3  |
   - import os
4  | import django.settings
5  | from library import foo
6  + import os
7  | import pytz
8  + import sys
9  |
10 | from . import local
   - import sys
   |
```

## Empty sections without leading blank lines

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.no-lines-before = ["standard-library", "local-folder"]
```

### Adjacent imports

The configured sections do not require a blank line before them, even when intervening sections are empty.

`no_lines_before_with_empty_sections.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from __future__ import annotations
from typing import Any
from . import my_local_folder_object

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/no_lines_before_with_empty_sections.py:2:1
  |
2 | / from __future__ import annotations
3 | | from typing import Any
4 | | from . import my_local_folder_object
  | |____________________________________^
help: Organize imports
  |
3 | from typing import Any
4 +
5 | from . import my_local_folder_object
  |
```

## Spacing between import types

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.lines-between-types = 2
```

### Two blank lines

Direct and `from` imports are separated by two blank lines within each section; names are still sorted.

`lines_between_types.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from __future__ import annotations

import datetime
import json


from binascii import hexlify

import requests


from sanic import Sanic
from loguru import Logger

from . import config
from .data import Data

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/lines_between_types.py:2:1
   |
 2 | / from __future__ import annotations
 3 | |
 4 | | import datetime
 5 | | import json
 6 | |
 7 | |
 8 | | from binascii import hexlify
 9 | |
10 | | import requests
11 | |
12 | |
13 | | from sanic import Sanic
14 | | from loguru import Logger
15 | |
16 | | from . import config
17 | | from .data import Data
   | |______________________^
help: Organize imports
   |
12 |
13 + from loguru import Logger
14 | from sanic import Sanic
   - from loguru import Logger
15 |
   |
```

## Sorting by length

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.length-sort = true
```

### Imported members

Imported member names are sorted by length, including non-ASCII identifiers.

`length_sort_non_ascii_members.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from module1 import (
    loooooooooooooong,
    σηορτ,
    mediuuuuum,
    shoort,
    looooooooooooooong,
    μεδιυυυυυμ,
    short,
    mediuuuuuum,
    λοοοοοοοοοοοοοονγ,
)

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/length_sort_non_ascii_members.py:2:1
   |
 2 | / from module1 import (
 3 | |     loooooooooooooong,
 4 | |     σηορτ,
 5 | |     mediuuuuum,
 6 | |     shoort,
 7 | |     looooooooooooooong,
 8 | |     μεδιυυυυυμ,
 9 | |     short,
10 | |     mediuuuuuum,
11 | |     λοοοοοοοοοοοοοονγ,
12 | | )
   | |_^
help: Organize imports
   |
2  | from module1 import (
   -     loooooooooooooong,
3  +     short,
4  |     σηορτ,
5  +     shoort,
6  |     mediuuuuum,
   -     shoort,
   -     looooooooooooooong,
7  |     μεδιυυυυυμ,
   -     short,
8  |     mediuuuuuum,
9  +     loooooooooooooong,
10 |     λοοοοοοοοοοοοοονγ,
11 +     looooooooooooooong,
12 | )
   |
```

### Module names

The same length ordering applies to directly imported modules with non-ASCII names.

`length_sort_non_ascii_modules.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import loooooooooooooong
import mediuuuuuum
import short
import σηορτ
import shoort
import mediuuuuum
import λοοοοοοοοοοοοοονγ
import μεδιυυυυυμ
import looooooooooooooong

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/length_sort_non_ascii_modules.py:2:1
   |
 2 | / import loooooooooooooong
 3 | | import mediuuuuuum
 4 | | import short
 5 | | import σηορτ
 6 | | import shoort
 7 | | import mediuuuuum
 8 | | import λοοοοοοοοοοοοοονγ
 9 | | import μεδιυυυυυμ
10 | | import looooooooooooooong
   | |_________________________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
   - import loooooooooooooong
   - import mediuuuuuum
2  | import short
3  | import σηορτ
4  | import shoort
5  | import mediuuuuum
6  + import μεδιυυυυυμ
7  + import mediuuuuuum
8  + import loooooooooooooong
9  | import λοοοοοοοοοοοοοονγ
   - import μεδιυυυυυμ
10 | import looooooooooooooong
   |
```

### Relative module names

Relative imports are sorted by the length of their module path.

`length_sort_with_relative_imports.py`:

```py
# snapshot: unsorted-imports
from ..looooooooooooooong import a
from ...mediuuuum import b
from .short import c
from ....short import c
from . import d
from .mediuuuum import a
from ......short import b
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/length_sort_with_relative_imports.py:2:1
  |
2 | / from ..looooooooooooooong import a
3 | | from ...mediuuuum import b
4 | | from .short import c
5 | | from ....short import c
6 | | from . import d
7 | | from .mediuuuum import a
8 | | from ......short import b
  | |_________________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from ..looooooooooooooong import a
  - from ...mediuuuum import b
2 + from . import d
3 | from .short import c
4 | from ....short import c
  - from . import d
5 | from .mediuuuum import a
6 | from ......short import b
7 + from ...mediuuuum import b
8 + from ..looooooooooooooong import a
  |
```

## Configured section headings

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.known-first-party = ["my_first_party"]
[lint.isort.import-heading]
future = "Future imports"
standard-library = "Standard library imports"
third-party = "Third party imports"
first-party = "First party imports"
local-folder = "Local folder imports"
```

### Headings already in place

Already sorted imports with each configured section heading in place require no edit.

`import_heading_already_correct.py`:

```py
# Future imports
from __future__ import annotations

# Standard library imports
import os
import sys

# Third party imports
import pandas
import requests

# First party imports
from my_first_party import my_first_party_object

# Local folder imports
from . import my_local_folder_object
```

## File-level skip directives

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### isort directive

The `isort: skip_file` directive disables sorting for the entire file, including blocks separated by `isort: split`.

`isort_skip_file.py`:

```py
# isort: skip_file
import e
import f

# isort: split

import a
import b
import c
import d
```

### Ruff directive

The Ruff-prefixed form also disables sorting throughout the file.

`ruff_skip_file.py`:

```py
# ruff: isort: skip_file
import e
import f

# isort: split

import a
import b
import c
import d
```

## Type-ignore comments

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Already sorted imports

Type-ignore comments on already sorted direct and `from` imports do not require a change.

`type_comments.py`:

```py
import A  # type: ignore
from B import C  # type: ignore
```

## Unsorted direct imports

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Reordering within a section

Direct imports within a standard-library section are sorted by name.

`reorder_within_section.py`:

```py
# snapshot: unsorted-imports
import sys
import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/reorder_within_section.py:2:1
  |
2 | / import sys
3 | | import os
  | |_________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + import os
3 | import sys
  - import os
  |
```

## Import comments

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Merging commented member imports

Sorting and combining imports preserves comments attached to modules and imported members.

`comments.py`:

<!-- fmt:off -->

```py
# Comment 1
# Comment 2
# snapshot: unsorted-imports
import D

# Comment 3a
import C

# Comment 3b
import C

import B  # Comment 4

# Comment 5

# Comment 6
from A import (
    a,  # Comment 7
    b,
    c,  # Comment 8
)
from A import (
    a,  # Comment 9
    b,  # Comment 10
    c,  # Comment 11
)

from D import a_long_name_to_force_multiple_lines # Comment 12
from D import another_long_name_to_force_multiple_lines # Comment 13

from E import a  # Comment 1

from F import a  # Comment 1
from F import b
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/comments.py:4:1
   |
 4 | / import D
 5 | |
 6 | | # Comment 3a
 7 | | import C
 8 | |
 9 | | # Comment 3b
10 | | import C
11 | |
12 | | import B  # Comment 4
13 | |
14 | | # Comment 5
15 | |
16 | | # Comment 6
17 | | from A import (
18 | |     a,  # Comment 7
19 | |     b,
20 | |     c,  # Comment 8
21 | | )
22 | | from A import (
23 | |     a,  # Comment 9
24 | |     b,  # Comment 10
25 | |     c,  # Comment 11
26 | | )
27 | |
28 | | from D import a_long_name_to_force_multiple_lines # Comment 12
29 | | from D import another_long_name_to_force_multiple_lines # Comment 13
30 | |
31 | | from E import a  # Comment 1
32 | |
33 | | from F import a  # Comment 1
34 | | from F import b
   | |_______________^
help: Organize imports
   |
3  | # snapshot: unsorted-imports
   - import D
4  + import B  # Comment 4
5  |
6  | # Comment 3a
   - import C
   -
7  | # Comment 3b
8  | import C
9  + import D
10 |
   - import B  # Comment 4
   -
11 | # Comment 5
   -
12 | # Comment 6
13 | from A import (
   -     a,  # Comment 7
   -     b,
   -     c,  # Comment 8
14 +     a,  # Comment 7  # Comment 9
15 +     b,  # Comment 10
16 +     c,  # Comment 8  # Comment 11
17 | )
   - from A import (
   -     a,  # Comment 9
   -     b,  # Comment 10
   -     c,  # Comment 11
18 + from D import (
19 +     a_long_name_to_force_multiple_lines,  # Comment 12
20 +     another_long_name_to_force_multiple_lines,  # Comment 13
21 | )
   -
   - from D import a_long_name_to_force_multiple_lines # Comment 12
   - from D import another_long_name_to_force_multiple_lines # Comment 13
   -
22 | from E import a  # Comment 1
   -
   - from F import a  # Comment 1
   - from F import b
23 + from F import (
24 +     a,  # Comment 1
25 +     b,
26 + )
   |
```

### Inline type-ignore comments

Type-ignore comments remain effective when imports are combined or wrapped.

`inline_comments.py`:

```py
# snapshot: unsorted-imports
from a.prometheus.metrics import (  # type:ignore[attr-defined]
    TERMINAL_CURRENTLY_RUNNING_TOTAL,
)

from b.prometheus.metrics import (
    TERMINAL_CURRENTLY_RUNNING_TOTAL,  # type:ignore[attr-defined]
)

from c.prometheus.metrics import TERMINAL_CURRENTLY_RUNNING_TOTAL  # type:ignore[attr-defined]

from d.prometheus.metrics import TERMINAL_CURRENTLY_RUNNING_TOTAL, OTHER_RUNNING_TOTAL  # type:ignore[attr-defined]
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/inline_comments.py:2:1
   |
 2 | / from a.prometheus.metrics import (  # type:ignore[attr-defined]
 3 | |     TERMINAL_CURRENTLY_RUNNING_TOTAL,
 4 | | )
 5 | |
 6 | | from b.prometheus.metrics import (
 7 | |     TERMINAL_CURRENTLY_RUNNING_TOTAL,  # type:ignore[attr-defined]
 8 | | )
 9 | |
10 | | from c.prometheus.metrics import TERMINAL_CURRENTLY_RUNNING_TOTAL  # type:ignore[attr-defined]
11 | |
12 | | from d.prometheus.metrics import TERMINAL_CURRENTLY_RUNNING_TOTAL, OTHER_RUNNING_TOTAL  # type:ignore[attr-defined]
   | |______________________________________________________________________________________^
help: Organize imports
  |
4 | )
  -
5 | from b.prometheus.metrics import (
6 |     TERMINAL_CURRENTLY_RUNNING_TOTAL,  # type:ignore[attr-defined]
7 | )
  -
8 | from c.prometheus.metrics import TERMINAL_CURRENTLY_RUNNING_TOTAL  # type:ignore[attr-defined]
  -
  - from d.prometheus.metrics import TERMINAL_CURRENTLY_RUNNING_TOTAL, OTHER_RUNNING_TOTAL  # type:ignore[attr-defined]
9 + from d.prometheus.metrics import OTHER_RUNNING_TOTAL, TERMINAL_CURRENTLY_RUNNING_TOTAL  # type:ignore[attr-defined]
  |
```

### Multi-alias line pragma comments

Pragma comments on a line with multiple aliases stay scoped to those aliases when wrapped or merged, without duplicating pragmas on headers or aliases.

`multi_alias_line_pragma.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from ldap._ldap import (
    __version__, __license__, __author__,  # noqa: F401
)

from bar import (
    beta, alpha,  # noqa: F401
    delta, gamma,  # type: ignore
)

from baz import (
    beta, alpha,  # keep me next to the names I describe
)

from foo import (
    beta, alpha,  # noqa: F401
    delta, gamma,
)

from mixed import beta, alpha  # explain  # noqa: F401
from mixed import gamma

from quux import a, b  # noqa: F401
from quux import a, c  # noqa: F401

from qux import a, b  # noqa: F401
from qux import c

from slapdtest._slapdtest import SlapdObject, SlapdTestCase  # noqa: F401
from slapdtest._slapdtest import requires_ldapi, requires_sasl, requires_tls  # noqa: F401
from slapdtest._slapdtest import requires_init_fd  # noqa: F401
from slapdtest._slapdtest import skip_unless_ci  # noqa: F401
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/multi_alias_line_pragma.py:2:1
   |
 2 | / from ldap._ldap import (
 3 | |     __version__, __license__, __author__,  # noqa: F401
 4 | | )
 5 | |
 6 | | from bar import (
 7 | |     beta, alpha,  # noqa: F401
 8 | |     delta, gamma,  # type: ignore
 9 | | )
10 | |
11 | | from baz import (
12 | |     beta, alpha,  # keep me next to the names I describe
13 | | )
14 | |
15 | | from foo import (
16 | |     beta, alpha,  # noqa: F401
17 | |     delta, gamma,
18 | | )
19 | |
20 | | from mixed import beta, alpha  # explain  # noqa: F401
21 | | from mixed import gamma
22 | |
23 | | from quux import a, b  # noqa: F401
24 | | from quux import a, c  # noqa: F401
25 | |
26 | | from qux import a, b  # noqa: F401
27 | | from qux import c
28 | |
29 | | from slapdtest._slapdtest import SlapdObject, SlapdTestCase  # noqa: F401
30 | | from slapdtest._slapdtest import requires_ldapi, requires_sasl, requires_tls  # noqa: F401
31 | | from slapdtest._slapdtest import requires_init_fd  # noqa: F401
32 | | from slapdtest._slapdtest import skip_unless_ci  # noqa: F401
   | |_______________________________________________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
   - from ldap._ldap import (
   -     __version__, __license__, __author__,  # noqa: F401
   - )
   -
2  | from bar import (
   -     beta, alpha,  # noqa: F401
   -     delta, gamma,  # type: ignore
3  +     alpha,  # noqa: F401
4  +     beta,  # noqa: F401
5  +     delta,  # type: ignore
6  +     gamma,  # type: ignore
7  | )
   -
8  | from baz import (
   -     beta, alpha,  # keep me next to the names I describe
9  +     alpha,
10 +     beta,  # keep me next to the names I describe
11 | )
   -
12 | from foo import (
   -     beta, alpha,  # noqa: F401
   -     delta, gamma,
13 +     alpha,  # noqa: F401
14 +     beta,  # noqa: F401
15 +     delta,
16 +     gamma,
17 + )
18 + from ldap._ldap import (
19 +     __author__,  # noqa: F401
20 +     __license__,  # noqa: F401
21 +     __version__,  # noqa: F401
22 + )
23 + from mixed import (
24 +     alpha,  # explain  # noqa: F401
25 +     beta,  # explain  # noqa: F401
26 +     gamma,
27 + )
28 + from quux import (
29 +     a,  # noqa: F401
30 +     b,  # noqa: F401
31 +     c,  # noqa: F401
32 + )
33 + from qux import (
34 +     a,  # noqa: F401
35 +     b,  # noqa: F401
36 +     c,
37 + )
38 + from slapdtest._slapdtest import (
39 +     SlapdObject,  # noqa: F401
40 +     SlapdTestCase,  # noqa: F401
41 +     requires_init_fd,  # noqa: F401
42 +     requires_ldapi,  # noqa: F401
43 +     requires_sasl,  # noqa: F401
44 +     requires_tls,  # noqa: F401
45 +     skip_unless_ci,  # noqa: F401
46 | )
   -
   - from mixed import beta, alpha  # explain  # noqa: F401
   - from mixed import gamma
   -
   - from quux import a, b  # noqa: F401
   - from quux import a, c  # noqa: F401
   -
   - from qux import a, b  # noqa: F401
   - from qux import c
   -
   - from slapdtest._slapdtest import SlapdObject, SlapdTestCase  # noqa: F401
   - from slapdtest._slapdtest import requires_ldapi, requires_sasl, requires_tls  # noqa: F401
   - from slapdtest._slapdtest import requires_init_fd  # noqa: F401
   - from slapdtest._slapdtest import skip_unless_ci  # noqa: F401
   |
```

### Noqa width

A trailing `noqa` directive is excluded from the width check, and remains attached when another import needs wrapping.

`fit_line_length_pragma.py`:

<!-- fmt:off -->

```py
# The next import fits on one line once the pragma comment is excluded from the width;
# it should not be wrapped (the `# noqa` must stay effective).
# snapshot: unsorted-imports
from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa import x  # noqa: TID251
# The next import exceeds the line length even without the pragma comment;
# it must still be wrapped.
from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import x  # noqa: TID251


def f():
    # The next import fits on one line once the pragma comment is excluded from the
    # width, so it should not be wrapped.
    from cccccccccccccccccccccccccccccc.ccccccccccccccccccccccccccccccccccccc import bar  # noqa: PLC0415
    bar()

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/fit_line_length_pragma.py:4:1
  |
4 | / from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa import x  # noqa: TID251
5 | | # The next import exceeds the line length even without the pragma comment;
6 | | # it must still be wrapped.
7 | | from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import x  # noqa: TID251
  | |_________________________________________________________________________________________^
help: Organize imports
   |
4  | from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa import x  # noqa: TID251
5  +
6  | # The next import exceeds the line length even without the pragma comment;
7  | # it must still be wrapped.
   - from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import x  # noqa: TID251
8  + from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import (
9  +     x,  # noqa: TID251
10 + )
11 |
   |
```

### Comments before noqa

Text before a trailing `noqa` directive still contributes to the width limit.

`fit_line_length_mixed_pragma.py`:

<!-- fmt:off -->

```py
# The next import fits on one line once the trailing pragma is excluded from the width
# (the `# keep this` prefix still counts); it should not be wrapped.
# snapshot: unsorted-imports
from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa import x  # keep this  # noqa: TID251
# The next import exceeds the line length even without the trailing pragma
# (code plus the `# keep this` prefix is 89 columns); it must always be wrapped.
from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import x  # keep this  # noqa: TID251
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/fit_line_length_mixed_pragma.py:4:1
  |
4 | / from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa import x  # keep this  # noqa: TID251
5 | | # The next import exceeds the line length even without the trailing pragma
6 | | # (code plus the `# keep this` prefix is 89 columns); it must always be wrapped.
7 | | from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import x  # keep this  # noqa: TID251
  | |____________________________________________________________________________^
help: Organize imports
   |
4  | from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa import x  # keep this  # noqa: TID251
5  +
6  | # The next import exceeds the line length even without the trailing pragma
7  | # (code plus the `# keep this` prefix is 89 columns); it must always be wrapped.
   - from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import x  # keep this  # noqa: TID251
8  + from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb import (
9  +     x,  # keep this  # noqa: TID251
10 + )
   |
```

## Import blocks ending in a semicolon

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Module and nested blocks

Ruff reports an unsorted import block followed by another statement on the same line, but does not offer an automatic fix.

`trailing_suffix.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import sys
import os; x = 1

if True:
    # snapshot: unsorted-imports
    import sys
    import os; x = 1

```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/trailing_suffix.py:2:1
  |
2 | / import sys
3 | | import os; x = 1
  | |_________^
help: Organize imports

error[I001]: Import block is un-sorted or un-formatted
 --> src/trailing_suffix.py:7:5
  |
7 | /     import sys
8 | |     import os; x = 1
  | |_____________^
help: Organize imports
```

## Splitting member imports

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.force-single-line = true
```

### Propagating an inline comment

When a member import is split into individual statements, its inline comment is copied to the resulting statements.

`propagate_inline_comments.py`:

```py
# snapshot: unsorted-imports
from mypackage.subpackage import (  # long comment that seems to be a problem
    a_long_variable_name_that_causes_problems,
    items,
)
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/propagate_inline_comments.py:2:1
  |
2 | / from mypackage.subpackage import (  # long comment that seems to be a problem
3 | |     a_long_variable_name_that_causes_problems,
4 | |     items,
5 | | )
  | |_^
help: Organize imports
  |
3 |     a_long_variable_name_that_causes_problems,
  -     items,
4 | )
5 + from mypackage.subpackage import items  # long comment that seems to be a problem
  |
```

## Forced separate sections

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.forced-separate = ["tests", "not_there", "experiments"]
```

### Pattern order

Configured patterns create separate sections in their specified order; a pattern with no matching import has no effect.

`forced_separate.py`:

```py
# Keep office_helper in the ordinary section,
# but separate tests and experiments in that order.
# snapshot: unsorted-imports
from office_helper.core import CoreState
import tests.common.foo as tcf
from tests.common import async_mock_service
from experiments.starry import *
from experiments.weird import varieties
from office_helper.assistants import entity_registry as er
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/forced_separate.py:4:1
  |
4 | / from office_helper.core import CoreState
5 | | import tests.common.foo as tcf
6 | | from tests.common import async_mock_service
7 | | from experiments.starry import *
8 | | from experiments.weird import varieties
9 | | from office_helper.assistants import entity_registry as er
  | |__________________________________________________________^
help: Organize imports
   |
3  | # snapshot: unsorted-imports
4  + from office_helper.assistants import entity_registry as er
5  | from office_helper.core import CoreState
6  +
7  | import tests.common.foo as tcf
8  | from tests.common import async_mock_service
9  +
10 | from experiments.starry import *
11 | from experiments.weird import varieties
   - from office_helper.assistants import entity_registry as er
   |
```

## User-defined default section

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.section-order = ["future", "django", "first-party", "local-folder"]
lint.isort.force-sort-within-sections = true
lint.isort.default-section = "django"
[lint.isort.sections]
django = ["django"]
```

### Already sorted imports

Imports without a separate configured section can be sorted together in the user-defined default section.

`default_section_user_defined.py`:

```py
from __future__ import annotations

import django.settings
from library import foo
import os
import pytz
import sys

from . import local
```

## Explicitly split import blocks

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Module and nested splits

The `isort: split` directive separates import blocks; sorting does not cross it, even when the directive appears twice.

`split.py`:

```py
import e
import f

# isort: split

import c
import d

# isort: split

import a
import b

if True:
    # snapshot: unsorted-imports
    import C
    import A

    # isort: split

    # snapshot: unsorted-imports
    import D
    import B


import e
import f

# isort: split
# isort: split

# snapshot: unsorted-imports
import d
import c
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/split.py:16:5
   |
16 | /     import C
17 | |     import A
   | |____________^
help: Organize imports
   |
15 |     # snapshot: unsorted-imports
16 +     import A
17 |     import C
   -     import A
18 |
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/split.py:22:5
   |
22 | /     import D
23 | |     import B
   | |____________^
help: Organize imports
   |
21 |     # snapshot: unsorted-imports
22 +     import B
23 |     import D
   -     import B
24 |
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/split.py:33:1
   |
33 | / import d
34 | | import c
   | |________^
help: Organize imports
   |
32 | # snapshot: unsorted-imports
33 + import c
34 | import d
   - import c
   |
```

## Trailing comments in parenthesized imports

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Comment placement

Trailing and interior comments remain associated with their imports; statements sharing a line are not automatically rewritten.

`trailing_comment.py`:

<!-- fmt:off -->

```py
from mylib import (
    MyClient,
    MyMgmtClient,
)  # some comment

pass

# snapshot: unsorted-imports
from mylib import (
    MyClient,
    MyMgmtClient,
); from foo import (
    bar
)# some comment

pass

# snapshot: unsorted-imports
from foo import (
    bar
)
from mylib import (
    MyClient,
    MyMgmtClient,
    # some comment
)

pass

from mylib import (
    MyClient,
    # some comment
)

pass

# snapshot: unsorted-imports
from mylib import (
    MyClient
    # some comment
)

pass

# snapshot: unsorted-imports
from mylib import (
    # some comment
    MyClient
)

pass

# a
# snapshot: unsorted-imports
from mylib import ( # b
    # c
    MyClient # d
    # e
) # f
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/trailing_comment.py:9:1
   |
 9 | / from mylib import (
10 | |     MyClient,
11 | |     MyMgmtClient,
12 | | ); from foo import (
13 | |     bar
14 | | )# some comment
   | |_^
help: Organize imports
   |
8  | # snapshot: unsorted-imports
9  + from foo import bar  # some comment
10 | from mylib import (
11 |     MyClient,
12 |     MyMgmtClient,
   - ); from foo import (
   -     bar
   - )# some comment
13 + )
14 |
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/trailing_comment.py:19:1
   |
19 | / from foo import (
20 | |     bar
21 | | )
22 | | from mylib import (
23 | |     MyClient,
24 | |     MyMgmtClient,
25 | |     # some comment
26 | | )
   | |_^
help: Organize imports
   |
18 | # snapshot: unsorted-imports
   - from foo import (
   -     bar
   - )
19 + from foo import bar
20 | from mylib import (
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/trailing_comment.py:38:1
   |
38 | / from mylib import (
39 | |     MyClient
40 | |     # some comment
41 | | )
   | |_^
help: Organize imports
   |
37 | # snapshot: unsorted-imports
   - from mylib import (
   -     MyClient
   -     # some comment
   - )
38 + from mylib import MyClient  # some comment
39 |
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/trailing_comment.py:46:1
   |
46 | / from mylib import (
47 | |     # some comment
48 | |     MyClient
49 | | )
   | |_^
help: Organize imports
   |
45 | # snapshot: unsorted-imports
   - from mylib import (
   -     # some comment
   -     MyClient
   - )
46 + from mylib import MyClient  # some comment
47 |
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/trailing_comment.py:55:1
   |
55 | / from mylib import ( # b
56 | |     # c
57 | |     MyClient # d
58 | |     # e
59 | | ) # f
   | |_^
help: Organize imports
   |
54 | # snapshot: unsorted-imports
   - from mylib import ( # b
   -     # c
   -     MyClient # d
   -     # e
   - ) # f
55 + from mylib import MyClient  # b  # c  # d  # e  # f
   |
```

## Recognizing the main module

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.known-first-party = ["first_party"]
```

### Ordering __main__

The `__main__` module is grouped with first-party imports rather than third-party imports.

`main_first_party.py`:

```py
# snapshot: unsorted-imports
import os

import __main__
import third_party

import first_party

os.a
third_party.a
__main__.a
first_party.a
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/main_first_party.py:2:1
  |
2 | / import os
3 | |
4 | | import __main__
5 | | import third_party
6 | |
7 | | import first_party
  | |__________________^
help: Organize imports
  |
3 |
  - import __main__
4 | import third_party
5 |
6 + import __main__
7 | import first_party
  |
```

## Single-line imports with exclusions

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.force-single-line = true
lint.isort.single-line-exclusions = ["os", "logging.handlers"]
```

With single-line imports enabled, Ruff separates imported members except for modules explicitly
excluded from that setting. It preserves comments while sorting the import block.

`force_single_line.py`:

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import sys, math
from os import path, uname
from json import detect_encoding
from json import dump
from json import dumps as json_dumps
from json import load
from json import loads as json_loads
from logging.handlers import StreamHandler, FileHandler

# comment 1
from third_party import lib1, lib2, \
     lib3, lib7, lib5, lib6
# comment 2
from third_party import lib4

from foo import bar  # comment 3
from foo2 import bar2  # comment 4
from foo3 import bar3, baz3  # comment 5

# comment 6
from bar import (
     a, # comment 7
     b, # comment 8
)

# comment 9
from baz import *  # comment 10
```

<!-- fmt:on -->

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/force_single_line.py:2:1
   |
 2 | / import sys, math
 3 | | from os import path, uname
 4 | | from json import detect_encoding
 5 | | from json import dump
 6 | | from json import dumps as json_dumps
 7 | | from json import load
 8 | | from json import loads as json_loads
 9 | | from logging.handlers import StreamHandler, FileHandler
10 | |
11 | | # comment 1
12 | | from third_party import lib1, lib2, \
13 | |      lib3, lib7, lib5, lib6
14 | | # comment 2
15 | | from third_party import lib4
16 | |
17 | | from foo import bar  # comment 3
18 | | from foo2 import bar2  # comment 4
19 | | from foo3 import bar3, baz3  # comment 5
20 | |
21 | | # comment 6
22 | | from bar import (
23 | |      a, # comment 7
24 | |      b, # comment 8
25 | | )
26 | |
27 | | # comment 9
28 | | from baz import *  # comment 10
   | |_________________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
   - import sys, math
   - from os import path, uname
2  + import math
3  + import sys
4  | from json import detect_encoding
--------------------------------------------------------------------------------
8  | from json import loads as json_loads
   - from logging.handlers import StreamHandler, FileHandler
9  + from logging.handlers import FileHandler, StreamHandler
10 + from os import path, uname
11 |
   - # comment 1
   - from third_party import lib1, lib2, \
   -      lib3, lib7, lib5, lib6
   - # comment 2
   - from third_party import lib4
12 + # comment 6
13 + from bar import a  # comment 7
14 + from bar import b  # comment 8
15 |
16 + # comment 9
17 + from baz import *  # comment 10
18 | from foo import bar  # comment 3
19 | from foo2 import bar2  # comment 4
   - from foo3 import bar3, baz3  # comment 5
20 + from foo3 import bar3  # comment 5
21 + from foo3 import baz3  # comment 5
22 |
   - # comment 6
   - from bar import (
   -      a, # comment 7
   -      b, # comment 8
   - )
23 + # comment 1
24 + from third_party import lib1
25 + from third_party import lib2
26 + from third_party import lib3
27 |
   - # comment 9
   - from baz import *  # comment 10
28 + # comment 2
29 + from third_party import lib4
30 + from third_party import lib5
31 + from third_party import lib6
32 + from third_party import lib7
   |
```

## Future and lazy imports

Future and lazy imports are organized independently of ordinary imports.

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Future member import

The `from __future__` statement precedes a direct import of the `__future__` module.

`future_from.py`:

```py
# snapshot: unsorted-imports
import __future__
from __future__ import annotations
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/future_from.py:2:1
  |
2 | / import __future__
3 | | from __future__ import annotations
  | |__________________________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + from __future__ import annotations
3 | import __future__
  - from __future__ import annotations
  |
```

### Lazy imports

Ordinary imports precede their lazy counterparts.

`lazy_imports.py`:

```py
# snapshot: unsorted-imports
lazy from math import pi
from math import pi
lazy import os
import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/lazy_imports.py:2:1
  |
2 | / lazy from math import pi
3 | | from math import pi
4 | | lazy import os
5 | | import os
  | |_________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - lazy from math import pi
2 + import os
3 | from math import pi
4 | lazy import os
  - import os
5 + lazy from math import pi
  |
```

## Sorting import forms together

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.force-sort-within-sections = true
lint.isort.force-to-top = ["z"]
```

### Future imports

The future statement remains first when direct and member imports are sorted together.

`force_sort_within_sections_future.py`:

```py
# snapshot: unsorted-imports
import __future__
from __future__ import annotations
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/force_sort_within_sections_future.py:2:1
  |
2 | / import __future__
3 | | from __future__ import annotations
  | |__________________________________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + from __future__ import annotations
3 | import __future__
  - from __future__ import annotations
  |
```

### Lazy imports

Sorting within a section also orders ordinary and lazy imports together.

`lazy_force_sort_within_sections.py`:

```py
# snapshot: unsorted-imports
lazy from math import pi
from math import pi
lazy import os
import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/lazy_force_sort_within_sections.py:2:1
  |
2 | / lazy from math import pi
3 | | from math import pi
4 | | lazy import os
5 | | import os
  | |_________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + from math import pi
3 + import os
4 | lazy from math import pi
  - from math import pi
5 | lazy import os
  - import os
  |
```

## Lazy member imports first

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.from-first = true
lint.isort.lines-between-types = 1
```

### Direct and member imports

Member imports precede direct imports, with a blank line between the two forms.

`lazy_from_first.py`:

```py
# snapshot: unsorted-imports
lazy from math import pi
from math import pi
lazy import os
import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/lazy_from_first.py:2:1
  |
2 | / lazy from math import pi
3 | | from math import pi
4 | | lazy import os
5 | | import os
  | |_________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + from math import pi
3 +
4 + import os
5 | lazy from math import pi
  - from math import pi
6 +
7 | lazy import os
  - import os
  |
```

## Adding and updating section headings

Configured headings are inserted once above each import section.

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.known-first-party = ["my_first_party"]
[lint.isort.import-heading]
future = "Future imports"
standard-library = "Standard library imports"
third-party = "Third party imports"
first-party = "First party imports"
local-folder = "Local folder imports"
```

### Missing headings

Missing headings are inserted while imports are sorted.

<!-- fmt:off -->

`import_heading.py`:

```py
# snapshot: unsorted-imports
from __future__ import annotations

import os
import sys

import requests
import pandas

from my_first_party import my_first_party_object

from . import my_local_folder_object

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/import_heading.py:2:1
   |
 2 | / from __future__ import annotations
 3 | |
 4 | | import os
 5 | | import sys
 6 | |
 7 | | import requests
 8 | | import pandas
 9 | |
10 | | from my_first_party import my_first_party_object
11 | |
12 | | from . import my_local_folder_object
   | |____________________________________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
2  + # Future imports
3  | from __future__ import annotations
4  |
5  + # Standard library imports
6  | import os
7  | import sys
8  |
   - import requests
9  + # Third party imports
10 | import pandas
11 + import requests
12 |
13 + # First party imports
14 | from my_first_party import my_first_party_object
15 |
16 + # Local folder imports
17 | from . import my_local_folder_object
   |
```

<!-- fmt:on -->

### Existing headings

Existing headings are retained; a missing local-folder heading is inserted.

<!-- fmt:off -->

`import_heading_already_present.py`:

```py
# Future imports
from __future__ import annotations  # snapshot: unsorted-imports

# Standard library imports
import os
import sys

# Third party imports
import requests
import pandas

# First party imports
from my_first_party import my_first_party_object

from . import my_local_folder_object

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/import_heading_already_present.py:2:1
   |
 2 | / from __future__ import annotations  # snapshot: unsorted-imports
 3 | |
 4 | | # Standard library imports
 5 | | import os
 6 | | import sys
 7 | |
 8 | | # Third party imports
 9 | | import requests
10 | | import pandas
11 | |
12 | | # First party imports
13 | | from my_first_party import my_first_party_object
14 | |
15 | | from . import my_local_folder_object
   | |____________________________________^
help: Organize imports
   |
8  | # Third party imports
9  + import pandas
10 | import requests
   - import pandas
11 |
12 | # First party imports
13 | from my_first_party import my_first_party_object
14 |
15 + # Local folder imports
16 | from . import my_local_folder_object
   |
```

<!-- fmt:on -->

### Unsorted sections

Headings are added after imports are rearranged into sections.

<!-- fmt:off -->

`import_heading_unsorted.py`:

```py
# snapshot: unsorted-imports
import pandas
import os
from __future__ import annotations
import sys
import requests
from my_first_party import my_first_party_object
from . import my_local_folder_object

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/import_heading_unsorted.py:2:1
  |
2 | / import pandas
3 | | import os
4 | | from __future__ import annotations
5 | | import sys
6 | | import requests
7 | | from my_first_party import my_first_party_object
8 | | from . import my_local_folder_object
  | |____________________________________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
   - import pandas
   - import os
2  + # Future imports
3  | from __future__ import annotations
4  +
5  + # Standard library imports
6  + import os
7  | import sys
8  +
9  + # Third party imports
10 + import pandas
11 | import requests
12 +
13 + # First party imports
14 | from my_first_party import my_first_party_object
15 +
16 + # Local folder imports
17 | from . import my_local_folder_object
   |
```

<!-- fmt:on -->

### Repeated headings

Repeated copies of a section heading are reduced to one.

`import_heading_duplicate.py`:

```py
# Standard library imports
# Standard library imports
import os  # snapshot: unsorted-imports
import sys

import requests
import pandas
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/import_heading_duplicate.py:3:1
  |
3 | / import os  # snapshot: unsorted-imports
4 | | import sys
5 | |
6 | | import requests
7 | | import pandas
  | |_____________^
help: Organize imports
  |
1 | # Standard library imports
  - # Standard library imports
2 | import os  # snapshot: unsorted-imports
3 | import sys
4 |
5 + # Third party imports
6 + import pandas
7 | import requests
  - import pandas
  |
```

## Headings without a blank line

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.no-lines-before = ["local-folder"]
lint.isort.known-first-party = ["my_first_party"]
[lint.isort.import-heading]
future = "Future imports"
standard-library = "Standard library imports"
third-party = "Third party imports"
first-party = "First party imports"
local-folder = "Local folder imports"
```

### Local-folder heading

The local-folder heading is still inserted when that section has no leading blank line.

<!-- fmt:off -->

`import_heading_with_no_lines_before.py`:

```py
# snapshot: unsorted-imports
from __future__ import annotations

import os
import sys

import requests
import pandas

from my_first_party import my_first_party_object

from . import my_local_folder_object

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/import_heading_with_no_lines_before.py:2:1
   |
 2 | / from __future__ import annotations
 3 | |
 4 | | import os
 5 | | import sys
 6 | |
 7 | | import requests
 8 | | import pandas
 9 | |
10 | | from my_first_party import my_first_party_object
11 | |
12 | | from . import my_local_folder_object
   | |____________________________________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
2  + # Future imports
3  | from __future__ import annotations
4  |
5  + # Standard library imports
6  | import os
7  | import sys
8  |
9  + # Third party imports
10 + import pandas
11 | import requests
   - import pandas
12 |
13 + # First party imports
14 | from my_first_party import my_first_party_object
   -
15 + # Local folder imports
16 | from . import my_local_folder_object
   |
```

<!-- fmt:on -->

## Partial section headings

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
[lint.isort.import-heading]
standard-library = "Standard library imports"
third-party = "Third party imports"
```

### Configured sections only

Only sections with configured headings receive them.

`import_heading_partial.py`:

```py
# snapshot: unsorted-imports
import os
import sys

import requests
import pandas
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/import_heading_partial.py:2:1
  |
2 | / import os
3 | | import sys
4 | |
5 | | import requests
6 | | import pandas
  | |_____________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
2 + # Standard library imports
3 | import os
4 | import sys
5 |
6 + # Third party imports
7 + import pandas
8 | import requests
  - import pandas
  |
```

## Replacing incorrect headings

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.known-first-party = ["my_first_party"]
[lint.isort.import-heading]
standard-library = "Standard library imports"
third-party = "Third party imports"
first-party = "First party imports"
```

### Unrecognized headings

Unrecognized comments are preserved alongside the configured headings.

<!-- fmt:off -->

`import_heading_wrong_heading.py`:

```py
# Wrong heading
import os  # snapshot: unsorted-imports
import sys

# Also wrong heading
import pandas
import requests

from my_first_party import my_first_party_object

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/import_heading_wrong_heading.py:2:1
  |
2 | / import os  # snapshot: unsorted-imports
3 | | import sys
4 | |
5 | | # Also wrong heading
6 | | import pandas
7 | | import requests
8 | |
9 | | from my_first_party import my_first_party_object
  | |________________________________________________^
help: Organize imports
   |
1  | # Wrong heading
2  + # Standard library imports
3  | import os  # snapshot: unsorted-imports
4  | import sys
5  |
6  + # Third party imports
7  | # Also wrong heading
8  | import pandas
9  | import requests
10 |
11 + # First party imports
12 | from my_first_party import my_first_party_object
   |
```

<!-- fmt:on -->

## One configured heading

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
[lint.isort.import-heading]
third-party = "Third party imports"
```

### One section

A heading can be configured for a single import section.

`import_heading_single_section.py`:

```py
# snapshot: unsorted-imports
import requests
import pandas
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/import_heading_single_section.py:2:1
  |
2 | / import requests
3 | | import pandas
  | |_____________^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - import requests
2 + # Third party imports
3 | import pandas
4 + import requests
  |
```

## Headings with combined sorting

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.force-sort-within-sections = true
lint.isort.known-first-party = ["my_first_party"]
[lint.isort.import-heading]
future = "Future imports"
standard-library = "Standard library imports"
third-party = "Third party imports"
first-party = "First party imports"
local-folder = "Local folder imports"
```

### Section ordering

Headings remain attached to their sections when import forms are sorted together.

`import_heading_force_sort_within_sections.py`:

```py
# snapshot: unsorted-imports
from __future__ import annotations
from typing import Any

import requests
import pandas
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/import_heading_force_sort_within_sections.py:2:1
  |
2 | / from __future__ import annotations
3 | | from typing import Any
4 | |
5 | | import requests
6 | | import pandas
  | |_____________^
help: Organize imports
   |
1  | # snapshot: unsorted-imports
2  + # Future imports
3  | from __future__ import annotations
4  +
5  + # Standard library imports
6  | from typing import Any
7  |
   - import requests
8  + # Third party imports
9  | import pandas
10 + import requests
   |
```

## Spacing after import blocks

Ruff chooses spacing after imports based on the following statement and nearby comments.

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

### Statements, definitions, and comments

A sibling statement requires one blank line, a function definition requires two, and comment placement affects where the blank lines are inserted. Other nested and already spaced examples are accepted.

<!-- fmt:off -->

`insert_empty_lines.py`:

```py
# snapshot: unsorted-imports
import a
import b
x = 1
# snapshot: unsorted-imports
import os
import sys
def f():
    pass
if True:
    x = 1
    import collections
    import typing
class X: pass
y = 1
# snapshot: unsorted-imports
import os
import sys
"""Docstring"""

if True:
    import os


def f():
    pass


if True:
    import os
def f():
    pass

if True:
    x = 1
    import collections
    import typing
    class X: pass

if True:
    x = 1
    import collections
    import typing
    def f(): pass


import os

# Comment goes here.

def f():
    pass


# snapshot: unsorted-imports
import os

# Comment goes here.
def f():
    pass


import os

# Comment goes here.

# And another.
def f():
    pass

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/insert_empty_lines.py:2:1
  |
2 | / import a
3 | | import b
  | |________^
help: Organize imports
  |
3 | import b
4 +
5 | x = 1
  |

error[I001]: Import block is un-sorted or un-formatted
 --> src/insert_empty_lines.py:6:1
  |
6 | / import os
7 | | import sys
  | |__________^
help: Organize imports
   |
7  | import sys
8  +
9  +
10 | def f():
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/insert_empty_lines.py:17:1
   |
17 | / import os
18 | | import sys
   | |__________^
help: Organize imports
   |
18 | import sys
19 +
20 | """Docstring"""
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/insert_empty_lines.py:56:1
   |
56 | import os
   | ^^^^^^^^^
help: Organize imports
   |
57 |
58 +
59 | # Comment goes here.
   |
```

<!-- fmt:on -->

## Skipped imports

The `off` and `on` directives suspend and resume sorting. A skipped import also terminates the sortable block; sorting still applies to later imports, including imports separated by a semicolon.

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
```

```py
def f():
    # isort: off
    import sys
    import os
    import collections
    # isort: on


def f():
    # ruff: isort: off
    import sys
    import os
    import collections
    # ruff: isort: on
```

Sorting resumes before the later functions. Per-line skip comments leave just the following block or statement sortable.

<!-- fmt:off -->

```py
def f():
    import sys
    import os  # isort: skip
    # snapshot: unsorted-imports
    import collections
    import abc


def f():
    import sys
    import os  # isort:skip
    # snapshot: unsorted-imports
    import collections
    import abc


def f():
    import sys; import os  # isort:skip
    import sys; import os  # isort:skip  # isort:skip
    # snapshot: unsorted-imports
    import sys; import os
```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/mdtest_snippet.py:19:5
   |
19 | /     import collections
20 | |     import abc
   | |______________^
help: Organize imports
   |
18 |     # snapshot: unsorted-imports
19 +     import abc
20 |     import collections
   -     import abc
21 |
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/mdtest_snippet.py:27:5
   |
27 | /     import collections
28 | |     import abc
   | |______________^
help: Organize imports
   |
26 |     # snapshot: unsorted-imports
27 +     import abc
28 |     import collections
   -     import abc
29 |
   |

error[I001]: Import block is un-sorted or un-formatted
  --> src/mdtest_snippet.py:35:5
   |
35 |     import sys; import os
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Organize imports
   |
34 |     # snapshot: unsorted-imports
   -     import sys; import os
35 +     import os
36 +     import sys
   |
```

<!-- fmt:on -->

## LF line endings

```toml
target-version = "py315"
lint.select = ["I001"]
lint.preview = false
src = []
```

The import rewrite preserves LF line endings when wrapping and sorting members.

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from long_module_name import member_one, member_two, member_three, member_four, member_five


```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/mdtest_snippet.py:2:1
  |
2 | from long_module_name import member_one, member_two, member_three, member_four, member_five
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Organize imports
  |
1 | # snapshot: unsorted-imports
  - from long_module_name import member_one, member_two, member_three, member_four, member_five
2 + from long_module_name import (
3 +     member_five,
4 +     member_four,
5 +     member_one,
6 +     member_three,
7 +     member_two,
8 + )
9 |
  |
```

<!-- fmt:on -->

## Imports at the end of the file

```toml
target-version = "py315"
lint.select = ["I001"]
lint.preview = false
src = []
lint.isort.lines-after-imports = 3
```

When nothing follows the imports, Ruff does not append the configured three blank lines.

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from __future__ import annotations

from typing import Any

from requests import Session

from my_first_party import my_first_party_object

from . import my_local_folder_object

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
  --> src/mdtest_snippet.py:2:1
   |
 2 | / from __future__ import annotations
 3 | |
 4 | | from typing import Any
 5 | |
 6 | | from requests import Session
 7 | |
 8 | | from my_first_party import my_first_party_object
 9 | |
10 | | from . import my_local_folder_object
   | |____________________________________^
help: Organize imports
  |
5 |
  - from requests import Session
  -
6 | from my_first_party import my_first_party_object
7 + from requests import Session
8 |
  |
```

<!-- fmt:on -->

## Comments within and between import sections

Ruff inserts a blank line before a comment between imports in the same section. A comment that
starts the next section stays attached to that section.

```toml
target-version = "py315"
src = []
lint.select = ["I001"]
lint.isort.known-first-party = ["leading_prefix"]
```

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
import os
# This is a comment in the same section, so we need to add one newline.
import sys
import numpy as np
# This is a comment, but it starts a new section, so we don't need to add a newline
# before it.
import leading_prefix

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/mdtest_snippet.py:2:1
  |
2 | / import os
3 | | # This is a comment in the same section, so we need to add one newline.
4 | | import sys
5 | | import numpy as np
6 | | # This is a comment, but it starts a new section, so we don't need to add a newline
7 | | # before it.
8 | | import leading_prefix
  | |_____________________^
help: Organize imports
  |
2 | import os
3 +
4 | # This is a comment in the same section, so we need to add one newline.
5 | import sys
6 +
7 | import numpy as np
8 +
9 | # This is a comment, but it starts a new section, so we don't need to add a newline
  |
```

<!-- fmt:on -->
