# `delete-full-slice` (`FURB131`)

```toml
target-version = "py315"
lint.select = ["FURB131"]
lint.preview = true
```

## Deleting a full slice

Deleting a full slice of a known list can use `clear`. Other slice forms and unknown receiver types are accepted.

```py
from typing import Dict, List

names = {"key": "value"}
nums = [1, 2, 3]
x = 42
y = "hello"
```

```py
# these should match

# snapshot: delete-full-slice
del nums[:]
```

```snapshot
error[FURB131]: Prefer `clear` over deleting a full slice
  --> src/mdtest_snippet.py:10:1
   |
10 | del nums[:]
   | ^^^^^^^^^^^
help: Replace with `clear()`
   |
9  | # snapshot: delete-full-slice
   - del nums[:]
10 + nums.clear()
11 | del names[:]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
del names[:]
```

```py
# snapshot: delete-full-slice
del x, nums[:]
```

```snapshot
error[FURB131]: Prefer `clear` over deleting a full slice
  --> src/mdtest_snippet.py:13:1
   |
13 | del x, nums[:]
   | ^^^^^^^^^^^^^^
help: Replace with `clear()`
```

```py
del y, names[:], x
```

```py
def yes_one(x: list[int]):
    # snapshot: delete-full-slice
    del x[:]
```

```snapshot
error[FURB131]: Prefer `clear` over deleting a full slice
  --> src/mdtest_snippet.py:17:5
   |
17 |     del x[:]
   |     ^^^^^^^^
help: Replace with `clear()`
   |
16 |     # snapshot: delete-full-slice
   -     del x[:]
17 +     x.clear()
18 | def yes_two(x: dict[int, str]):
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def yes_two(x: dict[int, str]):
    # FURB131
    del x[:]
```

```py
def yes_three(x: List[int]):
    # snapshot: delete-full-slice
    del x[:]
```

```snapshot
error[FURB131]: Prefer `clear` over deleting a full slice
  --> src/mdtest_snippet.py:23:5
   |
23 |     del x[:]
   |     ^^^^^^^^
help: Replace with `clear()`
   |
22 |     # snapshot: delete-full-slice
   -     del x[:]
23 +     x.clear()
24 | def yes_four(x: Dict[int, str]):
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def yes_four(x: Dict[int, str]):
    # FURB131
    del x[:]


def yes_five(x: Dict[int, str]):
    # FURB131
    del x[:]

    x = 1


from builtins import list as SneakyList

sneaky = SneakyList()
```

```py
# snapshot: delete-full-slice
del sneaky[:]
```

```snapshot
error[FURB131]: Prefer `clear` over deleting a full slice
  --> src/mdtest_snippet.py:40:1
   |
40 | del sneaky[:]
   | ^^^^^^^^^^^^^
help: Replace with `clear()`
   |
39 | # snapshot: delete-full-slice
   - del sneaky[:]
40 + sneaky.clear()
41 | # these should not
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# these should not

del names["key"]
del nums[0]
x = 1
del x
del nums[1:2]
del nums[:2]
del nums[1:]
del nums[::2]


def no_one(param):
    del param[:]
```
