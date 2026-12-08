# Runtime import movement with unusual whitespace (`TC004`)

```toml
target-version = "py315"
lint.select = ["TC004"]
lint.preview = false
```

## Form feed before a line continuation

When the preceding import ends in a form feed before a backslash, the unsafe fix inserts the runtime import before those characters and replaces the guarded import with `pass` ([#19175](https://github.com/astral-sh/ruff/issues/19175)).

<!-- fmt:off -->

```py
from typing import TYPE_CHECKING\

# snapshot: runtime-import-in-type-checking-block
if TYPE_CHECKING: import builtins
builtins.print("!")

```

```snapshot
error[TC004]: Move import `builtins` out of type-checking block. Import is used for more than type hinting.
 --> src/mdtest_snippet.py:4:26
  |
4 | if TYPE_CHECKING: import builtins
  |                          ^^^^^^^^
5 | builtins.print("!")
  | -------- Used at runtime here
help: Move out of type-checking block
  |
  - from typing import TYPE_CHECKING␌\
1 + from typing import TYPE_CHECKING; import builtins␌\
2 |
3 | # snapshot: runtime-import-in-type-checking-block
  - if TYPE_CHECKING: import builtins
4 + if TYPE_CHECKING: pass
5 | builtins.print("!")
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
