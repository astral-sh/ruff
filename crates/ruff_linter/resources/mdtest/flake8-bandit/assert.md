# `assert` (`S101`)

```toml
target-version = "py315"
lint.select = ["S101"]
```

## Assertions

An `assert` statement is reported because optimized Python execution can remove it.

```py
# snapshot: assert
assert True
```

```snapshot
error[S101]: Use of `assert` detected
 --> src/mdtest_snippet.py:2:1
  |
2 | assert True
  | ^^^^^^
```

Assertions inside functions are checked too.

```py
def fn():
    x = 1
    # error: [assert] "Use of `assert` detected"
    assert x == 1
    # error: [assert] "Use of `assert` detected"
    assert x == 2
```

Assertions used only while type checking are accepted.

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    assert True  # OK
```
