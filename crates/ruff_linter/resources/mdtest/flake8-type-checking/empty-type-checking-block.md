# Empty type-checking blocks (`TC005`)

```toml
target-version = "py315"
lint.select = ["TC005"]
```

## Empty and nonempty guarded blocks

A type-checking block containing only `pass` is empty and can be deleted safely. The same deletion applies inside a function.

```py
from typing import TYPE_CHECKING, List

if TYPE_CHECKING:
    pass  # snapshot: empty-type-checking-block


def example():
    if TYPE_CHECKING:
        pass  # snapshot: empty-type-checking-block
    return
```

```snapshot
error[TC005]: Found empty type-checking block
 --> src/mdtest_snippet.py:4:5
  |
4 |     pass  # snapshot: empty-type-checking-block
  |     ^^^^
help: Delete empty type-checking block
  |
2 |
  - if TYPE_CHECKING:
  -     pass  # snapshot: empty-type-checking-block
3 |
  |


error[TC005]: Found empty type-checking block
 --> src/mdtest_snippet.py:9:9
  |
9 |         pass  # snapshot: empty-type-checking-block
  |         ^^^^
help: Delete empty type-checking block
  |
7 | def example():
  -     if TYPE_CHECKING:
  -         pass  # snapshot: empty-type-checking-block
8 |     return
  |
```

An empty block in a class body can also be removed.

```py
class Test:
    if TYPE_CHECKING:
        pass  # snapshot: empty-type-checking-block
    x = 2
```

```snapshot
error[TC005]: Found empty type-checking block
  --> src/mdtest_snippet.py:13:9
   |
13 |         pass  # snapshot: empty-type-checking-block
   |         ^^^^
help: Delete empty type-checking block
   |
11 | class Test:
   -     if TYPE_CHECKING:
   -         pass  # snapshot: empty-type-checking-block
12 |     x = 2
   |
```

A block containing a nested statement or an annotation is not empty.

```py
if TYPE_CHECKING:
    if 2:
        pass


if TYPE_CHECKING:
    x: List
```

The guard imported from `typing_extensions` is recognized too.

```py
from typing_extensions import TYPE_CHECKING

if TYPE_CHECKING:
    pass  # snapshot: empty-type-checking-block
```

```snapshot
error[TC005]: Found empty type-checking block
  --> src/mdtest_snippet.py:25:5
   |
25 |     pass  # snapshot: empty-type-checking-block
   |     ^^^^
help: Delete empty type-checking block
   |
23 |
   - if TYPE_CHECKING:
   -     pass  # snapshot: empty-type-checking-block
24 | # https://github.com/astral-sh/ruff/issues/11368
   |
```

A type-checking branch with an `else` or `elif` branch is preserved.

```py
# https://github.com/astral-sh/ruff/issues/11368
if TYPE_CHECKING:
    pass
else:
    pass
if TYPE_CHECKING:
    pass
elif test:
    pass
```
