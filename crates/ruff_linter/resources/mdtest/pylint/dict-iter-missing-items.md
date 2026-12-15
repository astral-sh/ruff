# `dict-iter-missing-items` (`PLE1141`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLE1141"]
```

## Dictionary key unpacking

Unpacking dictionary keys as pairs is reported; the unsafe fix iterates over `.items()`.

```py
from typing import Any


d = {1: 1, 2: 2}
d_tuple = {(1, 2): 3, (4, 5): 6}
d_tuple_annotated: Any = {(1, 2): 3, (4, 5): 6}
d_tuple_incorrect_tuple = {(1,): 3, (4, 5): 6}
l = [1, 2]
s1 = {1, 2}
s2 = {1, 2, 3}

# snapshot: dict-iter-missing-items
for k, v in d:
    pass

# snapshot: dict-iter-missing-items
for k, v in d_tuple_incorrect_tuple:
    pass
```

```snapshot
error[PLE1141]: Unpacking a dictionary in iteration without calling `.items()`
  --> src/mdtest_snippet.py:13:13
   |
13 | for k, v in d:
   |             ^
help: Add a call to `.items()`
   |
12 | # snapshot: dict-iter-missing-items
   - for k, v in d:
13 + for k, v in d.items():
14 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[PLE1141]: Unpacking a dictionary in iteration without calling `.items()`
  --> src/mdtest_snippet.py:17:13
   |
17 | for k, v in d_tuple_incorrect_tuple:
   |             ^^^^^^^^^^^^^^^^^^^^^^^
help: Add a call to `.items()`
   |
16 | # snapshot: dict-iter-missing-items
   - for k, v in d_tuple_incorrect_tuple:
17 + for k, v in d_tuple_incorrect_tuple.items():
18 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Iterating over items, keys, other collections, or dictionaries with tuple keys is accepted.

```py
for k, v in d.items():
    pass
for k in d.keys():
    pass
for i, v in enumerate(l):
    pass
for i, v in s1.intersection(s2):
    pass
for a, b in d_tuple:
    pass
for a, b in d_tuple_annotated:
    pass
```

Ruff determines key types from the dictionary literal or, for an empty literal, its annotation. Later subscript assignments do not change that inference.

```py
# Empty dict cases
empty_dict = {}
empty_dict["x"] = 1
# snapshot: dict-iter-missing-items
for k, v in empty_dict:
    pass

empty_dict_annotated_tuple_keys: dict[tuple[int, str], bool] = {}
for k, v in empty_dict_annotated_tuple_keys:
    pass

empty_dict_unannotated = {}
empty_dict_unannotated[("x", "y")] = True
# error: 13 [dict-iter-missing-items]
for k, v in empty_dict_unannotated:
    pass

empty_dict_annotated_str_keys: dict[str, int] = {}
empty_dict_annotated_str_keys["x"] = 1
# snapshot: dict-iter-missing-items
for k, v in empty_dict_annotated_str_keys:
    pass
```

```snapshot
error[PLE1141]: Unpacking a dictionary in iteration without calling `.items()`
  --> src/mdtest_snippet.py:35:13
   |
35 | for k, v in empty_dict:
   |             ^^^^^^^^^^
help: Add a call to `.items()`
   |
34 | # snapshot: dict-iter-missing-items
   - for k, v in empty_dict:
35 + for k, v in empty_dict.items():
36 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[PLE1141]: Unpacking a dictionary in iteration without calling `.items()`
  --> src/mdtest_snippet.py:51:13
   |
51 | for k, v in empty_dict_annotated_str_keys:
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add a call to `.items()`
   |
50 | # snapshot: dict-iter-missing-items
   - for k, v in empty_dict_annotated_str_keys:
51 + for k, v in empty_dict_annotated_str_keys.items():
52 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```
