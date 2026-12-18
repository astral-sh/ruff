# `unnecessary-list-index-lookup` (`PLR1736`)

```toml
target-version = "py315"
lint.select = ["PLR1736"]
```

## Reusing the loop value

The value yielded by `enumerate` can be used directly instead of indexing the same sequence again. Qualified `builtins.enumerate` calls are recognized too.

```py
import builtins

letters = ["a", "b", "c"]


def fix_these():
    # snapshot: unnecessary-list-index-lookup
    [letters[index] for index, letter in enumerate(letters)]  # PLR1736
    # snapshot: unnecessary-list-index-lookup
    {letters[index] for index, letter in enumerate(letters)}  # PLR1736
    # snapshot: unnecessary-list-index-lookup
    {letter: letters[index] for index, letter in enumerate(letters)}  # PLR1736

    for index, letter in enumerate(letters):
        # snapshot: unnecessary-list-index-lookup
        print(letters[index])  # PLR1736
        # snapshot: unnecessary-list-index-lookup
        blah = letters[index]  # PLR1736
        # snapshot: unnecessary-list-index-lookup
        assert letters[index] == "d"  # PLR1736

    for index, letter in builtins.enumerate(letters):
        # snapshot: unnecessary-list-index-lookup
        print(letters[index])  # PLR1736
        # snapshot: unnecessary-list-index-lookup
        blah = letters[index]  # PLR1736
        # snapshot: unnecessary-list-index-lookup
        assert letters[index] == "d"  # PLR1736
```

```snapshot
error[PLR1736]: List index lookup in `enumerate()` loop
 --> src/mdtest_snippet.py:8:6
  |
8 |     [letters[index] for index, letter in enumerate(letters)]  # PLR1736
  |      ^^^^^^^^^^^^^^
help: Use the loop variable directly
  |
7 |     # snapshot: unnecessary-list-index-lookup
  -     [letters[index] for index, letter in enumerate(letters)]  # PLR1736
8 +     [letter for index, letter in enumerate(letters)]  # PLR1736
9 |     # snapshot: unnecessary-list-index-lookup
  |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:10:6
   |
10 |     {letters[index] for index, letter in enumerate(letters)}  # PLR1736
   |      ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
9  |     # snapshot: unnecessary-list-index-lookup
   -     {letters[index] for index, letter in enumerate(letters)}  # PLR1736
10 +     {letter for index, letter in enumerate(letters)}  # PLR1736
11 |     # snapshot: unnecessary-list-index-lookup
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:12:14
   |
12 |     {letter: letters[index] for index, letter in enumerate(letters)}  # PLR1736
   |              ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
11 |     # snapshot: unnecessary-list-index-lookup
   -     {letter: letters[index] for index, letter in enumerate(letters)}  # PLR1736
12 +     {letter: letter for index, letter in enumerate(letters)}  # PLR1736
13 |
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:16:15
   |
16 |         print(letters[index])  # PLR1736
   |               ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
15 |         # snapshot: unnecessary-list-index-lookup
   -         print(letters[index])  # PLR1736
16 +         print(letter)  # PLR1736
17 |         # snapshot: unnecessary-list-index-lookup
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:18:16
   |
18 |         blah = letters[index]  # PLR1736
   |                ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
17 |         # snapshot: unnecessary-list-index-lookup
   -         blah = letters[index]  # PLR1736
18 +         blah = letter  # PLR1736
19 |         # snapshot: unnecessary-list-index-lookup
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:20:16
   |
20 |         assert letters[index] == "d"  # PLR1736
   |                ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
19 |         # snapshot: unnecessary-list-index-lookup
   -         assert letters[index] == "d"  # PLR1736
20 +         assert letter == "d"  # PLR1736
21 |
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:24:15
   |
24 |         print(letters[index])  # PLR1736
   |               ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
23 |         # snapshot: unnecessary-list-index-lookup
   -         print(letters[index])  # PLR1736
24 +         print(letter)  # PLR1736
25 |         # snapshot: unnecessary-list-index-lookup
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:26:16
   |
26 |         blah = letters[index]  # PLR1736
   |                ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
25 |         # snapshot: unnecessary-list-index-lookup
   -         blah = letters[index]  # PLR1736
26 +         blah = letter  # PLR1736
27 |         # snapshot: unnecessary-list-index-lookup
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:28:16
   |
28 |         assert letters[index] == "d"  # PLR1736
   |                ^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
27 |         # snapshot: unnecessary-list-index-lookup
   -         assert letters[index] == "d"  # PLR1736
28 +         assert letter == "d"  # PLR1736
29 | def dont_fix_these():
   |
```

Changes to the sequence, index, or value binding prevent the rewrite. Intentionally discarding the value with `_` is also accepted.

```py
def dont_fix_these():
    # once there is an assignment to the sequence[index], we stop emitting diagnostics
    for index, letter in enumerate(letters):
        letters[index] = "d"  # OK
        letters[index] += "e"  # OK
        assert letters[index] == "de"  # OK

    # once there is an assignment to the index, we stop emitting diagnostics
    for index, letter in enumerate(letters):
        index += 1  # OK
        print(letters[index])  # OK

    # once there is an assignment to the sequence, we stop emitting diagnostics
    for index, letter in enumerate(letters):
        letters = ["d", "e", "f"]  # OK
        print(letters[index])  # OK

    # once there is an assignment to the value, we stop emitting diagnostics
    for index, letter in enumerate(letters):
        letter = "d"
        print(letters[index])  # OK

    # once there is an deletion from or of the sequence or index, we stop emitting diagnostics
    for index, letter in enumerate(letters):
        del letters[index]  # OK
        print(letters[index])  # OK
    for index, letter in enumerate(letters):
        del letters  # OK
        print(letters[index])  # OK
    for index, letter in enumerate(letters):
        del index  # OK
        print(letters[index])  # OK


def value_intentionally_unused():
    [letters[index] for index, _ in enumerate(letters)]  # OK
    {letters[index] for index, _ in enumerate(letters)}  # OK
    {index: letters[index] for index, _ in enumerate(letters)}  # OK

    for index, _ in enumerate(letters):
        print(letters[index])  # OK
        blah = letters[index]  # OK
        letters[index] = "d"  # OK
```

Ruff can replace the indexed lookup when `start` is zero or omitted; nonzero starts are left unchanged.

```py
def start():
    # OK
    for index, list_item in enumerate(some_list, start=1):
        print(some_list[index])

    # PLR1736
    for index, list_item in enumerate(some_list, start=0):
        # snapshot: unnecessary-list-index-lookup
        print(some_list[index])

    # PLR1736
    for index, list_item in enumerate(some_list):
        # snapshot: unnecessary-list-index-lookup
        print(some_list[index])
```

```snapshot
error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:80:15
   |
80 |         print(some_list[index])
   |               ^^^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
79 |         # snapshot: unnecessary-list-index-lookup
   -         print(some_list[index])
80 +         print(list_item)
81 |
   |


error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:85:15
   |
85 |         print(some_list[index])
   |               ^^^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
84 |         # snapshot: unnecessary-list-index-lookup
   -         print(some_list[index])
85 +         print(list_item)
86 | def nested_index_lookup():
   |
```

The lookup is still redundant when it appears inside another subscription.

```py
def nested_index_lookup():
    data = {"a": 1, "b": 2}
    column_names = ["a", "b"]
    for index, column_name in enumerate(column_names):
        # snapshot: unnecessary-list-index-lookup
        _ = data[column_names[index]]  # PLR1736
```

```snapshot
error[PLR1736]: List index lookup in `enumerate()` loop
  --> src/mdtest_snippet.py:91:18
   |
91 |         _ = data[column_names[index]]  # PLR1736
   |                  ^^^^^^^^^^^^^^^^^^^
help: Use the loop variable directly
   |
90 |         # snapshot: unnecessary-list-index-lookup
   -         _ = data[column_names[index]]  # PLR1736
91 +         _ = data[column_name]  # PLR1736
92 | def while_loop_mutation():
   |
```

Mutations in a `while` loop and unpacking assignments invalidate the original binding.

```py
def while_loop_mutation():
    for index, letter in enumerate(letters):
        while len(letters[index]) < 5:
            letters[index] += "a"

    # unpack assignment to index
    for index, letter in enumerate(letters):
        index, _ = 1, 2
        print(letters[index])

    # list unpack assignment to letter
    for index, letter in enumerate(letters):
        [_, letter] = 1, "d"
        print(letters[index])
```

Comprehension filters and later generator clauses can use the value binding as well.

```py
def comprehension_if_clause(xs):
    # snapshot: unnecessary-list-index-lookup
    return [1 for i, x in enumerate(xs) if xs[i]]  # PLR1736


def enumerate_not_first_generator(xs, ys):
    # snapshot: unnecessary-list-index-lookup
    return [xs[i] for _ in ys for i, x in enumerate(xs)]  # PLR1736
```

```snapshot
error[PLR1736]: List index lookup in `enumerate()` loop
   --> src/mdtest_snippet.py:108:44
    |
108 |     return [1 for i, x in enumerate(xs) if xs[i]]  # PLR1736
    |                                            ^^^^^
help: Use the loop variable directly
    |
107 |     # snapshot: unnecessary-list-index-lookup
    -     return [1 for i, x in enumerate(xs) if xs[i]]  # PLR1736
108 +     return [1 for i, x in enumerate(xs) if x]  # PLR1736
109 |
    |


error[PLR1736]: List index lookup in `enumerate()` loop
   --> src/mdtest_snippet.py:113:13
    |
113 |     return [xs[i] for _ in ys for i, x in enumerate(xs)]  # PLR1736
    |             ^^^^^
help: Use the loop variable directly
    |
112 |     # snapshot: unnecessary-list-index-lookup
    -     return [xs[i] for _ in ys for i, x in enumerate(xs)]  # PLR1736
113 +     return [x for _ in ys for i, x in enumerate(xs)]  # PLR1736
    |
```
