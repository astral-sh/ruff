# `unnecessary-list-cast` (`PERF101`)

```toml
target-version = "py310"
lint.select = ["PERF101"]
```

## Iterable casts and mutation

Casting a known tuple, list, or set to `list` before a `for` loop creates an unnecessary copy when
the loop does not mutate that iterable. The safe fix removes the cast and keeps the original iterable.

```py
foo_tuple = (1, 2, 3)
foo_list = [1, 2, 3]
foo_set = {1, 2, 3}
foo_dict = {1: 2, 3: 4}
foo_int = 123

for i in list(foo_tuple):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
 --> src/mdtest_snippet.py:7:10
  |
7 | for i in list(foo_tuple):  # snapshot: unnecessary-list-cast
  |          ^^^^^^^^^^^^^^^
help: Remove `list()` cast
  |
6 |
  - for i in list(foo_tuple):  # snapshot: unnecessary-list-cast
7 + for i in foo_tuple:  # snapshot: unnecessary-list-cast
8 |     pass
  |
```

```py

for i in list(foo_list):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:10:10
   |
10 | for i in list(foo_list):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^^
help: Remove `list()` cast
   |
9  |
   - for i in list(foo_list):  # snapshot: unnecessary-list-cast
10 + for i in foo_list:  # snapshot: unnecessary-list-cast
11 |     pass
   |
```

```py

for i in list(foo_set):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:13:10
   |
13 | for i in list(foo_set):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^
help: Remove `list()` cast
   |
12 |
   - for i in list(foo_set):  # snapshot: unnecessary-list-cast
13 + for i in foo_set:  # snapshot: unnecessary-list-cast
14 |     pass
   |
```

Literal iterables are handled directly.

```py

for i in list((1, 2, 3)):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:16:10
   |
16 | for i in list((1, 2, 3)):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^^^
help: Remove `list()` cast
   |
15 |
   - for i in list((1, 2, 3)):  # snapshot: unnecessary-list-cast
16 + for i in (1, 2, 3):  # snapshot: unnecessary-list-cast
17 |     pass
   |
```

```py

for i in list([1, 2, 3]):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:19:10
   |
19 | for i in list([1, 2, 3]):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^^^
help: Remove `list()` cast
   |
18 |
   - for i in list([1, 2, 3]):  # snapshot: unnecessary-list-cast
19 + for i in [1, 2, 3]:  # snapshot: unnecessary-list-cast
20 |     pass
   |
```

```py

for i in list({1, 2, 3}):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:22:10
   |
22 | for i in list({1, 2, 3}):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^^^
help: Remove `list()` cast
   |
21 |
   - for i in list({1, 2, 3}):  # snapshot: unnecessary-list-cast
22 + for i in {1, 2, 3}:  # snapshot: unnecessary-list-cast
23 |     pass
   |
```

A multiline literal retains its source layout when the cast is removed.

<!-- fmt:off -->

```py

# snapshot: unnecessary-list-cast
for i in list(
    {
    1,
    2,
    3,
    }
):
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:26:10
   |
26 |   for i in list(
   |  __________^
27 | |     {
28 | |     1,
29 | |     2,
30 | |     3,
31 | |     }
32 | | ):
   | |_^
help: Remove `list()` cast
   |
25 | # snapshot: unnecessary-list-cast
   - for i in list(
   -     {
26 + for i in {
27 |     1,
28 |     2,
29 |     3,
   -     }
   - ):
30 +     }:
31 |     pass
   |
```

<!-- fmt:on -->

A comment inside the cast can be removed by the edit, so that fix is unsafe.

<!-- fmt:off -->

```py

# snapshot: unnecessary-list-cast
for i in list( # Comment
    {1, 2, 3}
):  # PERF101
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:36:10
   |
36 |   for i in list( # Comment
   |  __________^
37 | |     {1, 2, 3}
38 | | ):  # PERF101
   | |_^
help: Remove `list()` cast
   |
35 | # snapshot: unnecessary-list-cast
   - for i in list( # Comment
   -     {1, 2, 3}
   - ):  # PERF101
36 + for i in {1, 2, 3}:  # PERF101
37 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A dictionary, an integer literal, or a name bound to an integer is not covered by this rule.

```py

for i in list(foo_dict):  # OK
    pass

for i in list(1):  # OK
    pass

for i in list(foo_int):  # OK
    pass
```

Other calls are ignored. Mutating the iterated list requires keeping the copy.

```py


import itertools

for i in itertools.product(foo_int):  # OK
    pass

for i in list(foo_list):  # OK
    foo_list.append(i + 1)
```

Mutating a different list does not prevent the fix.

```py

for i in list(foo_list):  # snapshot: unnecessary-list-cast
    # Make sure we match the correct list
    other_list.append(i + 1)
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:59:10
   |
59 | for i in list(foo_list):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^^
help: Remove `list()` cast
   |
58 |
   - for i in list(foo_list):  # snapshot: unnecessary-list-cast
59 + for i in foo_list:  # snapshot: unnecessary-list-cast
60 |     # Make sure we match the correct list
   |
```

A method call on the iterated tuple or set is conservatively treated as a mutation.

```py

for i in list(foo_tuple):  # OK
    foo_tuple.append(i + 1)

for i in list(foo_set):  # OK
    foo_set.append(i + 1)
```

Tuple unpacking can establish that the iterated name is bound to a tuple.

```py

x, y, nested_tuple = (1, 2, (3, 4, 5))

for i in list(nested_tuple):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:71:10
   |
71 | for i in list(nested_tuple):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^^^^^^
help: Remove `list()` cast
   |
70 |
   - for i in list(nested_tuple):  # snapshot: unnecessary-list-cast
71 + for i in nested_tuple:  # snapshot: unnecessary-list-cast
72 |     pass
   |
```

Nested method calls, item assignments, and item deletion also count as mutations.

```py

for i in list(foo_list):  # OK
    if True:
        foo_list.append(i + 1)

for i in list(foo_list):  # OK
    if True:
        foo_list[i] = i + 1

for i in list(foo_list):  # OK
    if True:
        del foo_list[i + 1]

```

The qualified `builtins.list` spelling is recognized.

```py
import builtins

for i in builtins.list(nested_tuple):  # snapshot: unnecessary-list-cast
    pass
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:88:10
   |
88 | for i in builtins.list(nested_tuple):  # snapshot: unnecessary-list-cast
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `list()` cast
   |
87 |
   - for i in builtins.list(nested_tuple):  # snapshot: unnecessary-list-cast
88 + for i in nested_tuple:  # snapshot: unnecessary-list-cast
89 |     pass
   |
```

A parenthesized builtin with no space after `in` requires the replacement to add padding.

<!-- fmt:off -->

```py

# https://github.com/astral-sh/ruff/issues/18783
items = (1, 2, 3)
for i in(list)(items):  # snapshot: unnecessary-list-cast
    print(i)
```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
  --> src/mdtest_snippet.py:93:9
   |
93 | for i in(list)(items):  # snapshot: unnecessary-list-cast
   |         ^^^^^^^^^^^^^
help: Remove `list()` cast
   |
92 | items = (1, 2, 3)
   - for i in(list)(items):  # snapshot: unnecessary-list-cast
93 + for i in items:  # snapshot: unnecessary-list-cast
94 |     print(i)
   |
```

<!-- fmt:on -->

Removing the cast also discards all six comments inside this parenthesized call, so the fix is
unsafe.

<!-- fmt:off -->

```py

# https://github.com/astral-sh/ruff/issues/18784
items = (1, 2, 3)
# snapshot: unnecessary-list-cast
for i in (  # 1
    list  # 2
    # 3
)(  # 4
    items  # 5
    # 6
):
    print(i)

```

```snapshot
error[PERF101]: Do not cast an iterable to `list` before iterating over it
   --> src/mdtest_snippet.py:99:10
    |
 99 |   for i in (  # 1
    |  __________^
100 | |     list  # 2
101 | |     # 3
102 | | )(  # 4
103 | |     items  # 5
104 | |     # 6
105 | | ):
    | |_^
help: Remove `list()` cast
    |
98  | # snapshot: unnecessary-list-cast
    - for i in (  # 1
    -     list  # 2
    -     # 3
    - )(  # 4
    -     items  # 5
    -     # 6
    - ):
99  + for i in items:
100 |     print(i)
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
