# Sorting imports with CRLF line endings (`I001`)

```toml
target-version = "py315"
lint.select = ["I001"]
lint.preview = false
src = []
```

Sorting the names also wraps this long import. Each new line in the fix should use the same CRLF
line ending as the original import.

<!-- fmt:off -->

```py
# snapshot: unsorted-imports
from long_module_name import member_one, member_two, member_three, member_four, member_five

```

<!-- fmt:on -->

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
