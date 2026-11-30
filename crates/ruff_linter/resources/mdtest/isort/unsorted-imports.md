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

```py
# snapshot: unsorted-imports
from m import (a, b, c as d,)
```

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

```py
# snapshot: unsorted-imports
from m import (a, a, c as d,)
```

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
