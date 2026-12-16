# Import sorting with preserved whitespace (`I001`)

```toml
target-version = "py315"
lint.select = ["I001"]
lint.preview = false
src = []
```

## Byte order mark

A UTF-8 byte order mark is accepted before a sorted import block and remains at the start of the file when imports are reordered.

<!-- fmt:off -->

### Already sorted imports

```py
﻿import bar
import foo

```

### Reordered imports

```py
﻿import foo  # snapshot: unsorted-imports
import bar

```

```snapshot
error[I001]: Import block is un-sorted or un-formatted
 --> src/mdtest_snippet.py:1:1
  |
1 | / import foo  # snapshot: unsorted-imports
2 | | import bar
  | |__________^
help: Organize imports
  |
  - �import foo  # snapshot: unsorted-imports
  - import bar
1 + �import bar
2 + import foo  # snapshot: unsorted-imports
  |
```

<!-- fmt:on -->

## Tab-indented imports

Already sorted imports retain their tab indentation, both in an ordinary import block and in a nested suite.

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

### Nested suite

```py
from numpy import (
	cos,
	int8,
	int16,
	int32,
	int64,
	sin,
	tan,
	uint8,
	uint16,
	uint32,
	uint64,
)

if True:
	# inside nested block
	from numpy import (
		cos,
		int8,
		int16,
		int32,
		int64,
		sin,
		tan,
		uint8,
		uint16,
		uint32,
		uint64,
	)

```

### Top-level block

```py
from numpy import (
	cos,
	int8,
	int16,
	int32,
	int64,
	sin,
	tan,
	uint8,
	uint16,
	uint32,
	uint64,
)

```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->
