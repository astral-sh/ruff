# `unnecessary-dict-index-lookup` (`PLR1733`)

```toml
target-version = "py315"
lint.select = ["PLR1733"]
```

## Reusing the loop value

A value obtained from `dict.items()` is available directly in the loop or comprehension; looking it up again by key adds an unnecessary operation.

```py
FRUITS = {"apple": 1, "orange": 10, "berry": 22}


def fix_these():
    # snapshot: unnecessary-dict-index-lookup
    [FRUITS[fruit_name] for fruit_name, fruit_count in FRUITS.items()]  # PLR1733
    # snapshot: unnecessary-dict-index-lookup
    {FRUITS[fruit_name] for fruit_name, fruit_count in FRUITS.items()}  # PLR1733
    {
        # snapshot: unnecessary-dict-index-lookup
        fruit_name: FRUITS[fruit_name]
        for fruit_name, fruit_count in FRUITS.items()
    }  # PLR1733

    for fruit_name, fruit_count in FRUITS.items():
        # snapshot: unnecessary-dict-index-lookup
        print(FRUITS[fruit_name])  # PLR1733
        # snapshot: unnecessary-dict-index-lookup
        blah = FRUITS[fruit_name]  # PLR1733
        # snapshot: unnecessary-dict-index-lookup
        assert FRUITS[fruit_name] == "pear"  # PLR1733
```

```snapshot
error[PLR1733]: Unnecessary lookup of dictionary value by key
 --> src/mdtest_snippet.py:6:6
  |
6 |     [FRUITS[fruit_name] for fruit_name, fruit_count in FRUITS.items()]  # PLR1733
  |      ^^^^^^^^^^^^^^^^^^
help: Use existing variable
  |
5 |     # snapshot: unnecessary-dict-index-lookup
  -     [FRUITS[fruit_name] for fruit_name, fruit_count in FRUITS.items()]  # PLR1733
6 +     [fruit_count for fruit_name, fruit_count in FRUITS.items()]  # PLR1733
7 |     # snapshot: unnecessary-dict-index-lookup
  |


error[PLR1733]: Unnecessary lookup of dictionary value by key
 --> src/mdtest_snippet.py:8:6
  |
8 |     {FRUITS[fruit_name] for fruit_name, fruit_count in FRUITS.items()}  # PLR1733
  |      ^^^^^^^^^^^^^^^^^^
help: Use existing variable
  |
7 |     # snapshot: unnecessary-dict-index-lookup
  -     {FRUITS[fruit_name] for fruit_name, fruit_count in FRUITS.items()}  # PLR1733
8 +     {fruit_count for fruit_name, fruit_count in FRUITS.items()}  # PLR1733
9 |     {
  |


error[PLR1733]: Unnecessary lookup of dictionary value by key
  --> src/mdtest_snippet.py:11:21
   |
11 |         fruit_name: FRUITS[fruit_name]
   |                     ^^^^^^^^^^^^^^^^^^
help: Use existing variable
   |
10 |         # snapshot: unnecessary-dict-index-lookup
   -         fruit_name: FRUITS[fruit_name]
11 +         fruit_name: fruit_count
12 |         for fruit_name, fruit_count in FRUITS.items()
   |


error[PLR1733]: Unnecessary lookup of dictionary value by key
  --> src/mdtest_snippet.py:17:15
   |
17 |         print(FRUITS[fruit_name])  # PLR1733
   |               ^^^^^^^^^^^^^^^^^^
help: Use existing variable
   |
16 |         # snapshot: unnecessary-dict-index-lookup
   -         print(FRUITS[fruit_name])  # PLR1733
17 +         print(fruit_count)  # PLR1733
18 |         # snapshot: unnecessary-dict-index-lookup
   |


error[PLR1733]: Unnecessary lookup of dictionary value by key
  --> src/mdtest_snippet.py:19:16
   |
19 |         blah = FRUITS[fruit_name]  # PLR1733
   |                ^^^^^^^^^^^^^^^^^^
help: Use existing variable
   |
18 |         # snapshot: unnecessary-dict-index-lookup
   -         blah = FRUITS[fruit_name]  # PLR1733
19 +         blah = fruit_count  # PLR1733
20 |         # snapshot: unnecessary-dict-index-lookup
   |


error[PLR1733]: Unnecessary lookup of dictionary value by key
  --> src/mdtest_snippet.py:21:16
   |
21 |         assert FRUITS[fruit_name] == "pear"  # PLR1733
   |                ^^^^^^^^^^^^^^^^^^
help: Use existing variable
   |
20 |         # snapshot: unnecessary-dict-index-lookup
   -         assert FRUITS[fruit_name] == "pear"  # PLR1733
21 +         assert fruit_count == "pear"  # PLR1733
22 | def dont_fix_these():
   |
```

A mutation of the dictionary entry, key, or value invalidates the original item binding. Ruff also accepts loops that intentionally discard the value.

```py
def dont_fix_these():
    # once there is an assignment to the dict[index], we stop emitting diagnostics
    for fruit_name, fruit_count in FRUITS.items():
        FRUITS[fruit_name] = 0  # OK
        assert FRUITS[fruit_name] == 0  # OK

    # once there is an assignment to the key, we stop emitting diagnostics
    for fruit_name, fruit_count in FRUITS.items():
        fruit_name = 0  # OK
        assert FRUITS[fruit_name] == 0  # OK

    # once there is an assignment to the value, we stop emitting diagnostics
    for fruit_name, fruit_count in FRUITS.items():
        if fruit_count < 5:
            fruit_count = -fruit_count
        assert FRUITS[fruit_name] == 0  # OK


def value_intentionally_unused():
    [FRUITS[fruit_name] for fruit_name, _ in FRUITS.items()]  # OK
    {FRUITS[fruit_name] for fruit_name, _ in FRUITS.items()}  # OK
    {fruit_name: FRUITS[fruit_name] for fruit_name, _ in FRUITS.items()}  # OK

    for fruit_name, _ in FRUITS.items():
        print(FRUITS[fruit_name])  # OK
        blah = FRUITS[fruit_name]  # OK
        assert FRUITS[fruit_name] == "pear"  # OK
```

The existing value can be reused inside a nested loop or comprehension.

```py
def rewrite_client_arrays(value_arrays: dict[str, list[int]]) -> dict[str, list[int]]:
    """Function from https://github.com/zulip/zulip/blob/3da91e951cd03cfa0b9c67378224e348353f36a6/analytics/views/stats.py#L617C1-L626C25"""
    mapped_arrays: dict[str, list[int]] = {}
    for label, array in value_arrays.items():
        mapped_label = client_label_map(label)
        if mapped_label in mapped_arrays:
            for i in range(len(array)):
                # snapshot: unnecessary-dict-index-lookup
                mapped_arrays[mapped_label][i] += value_arrays[label][i]  # PLR1733
        else:
            mapped_arrays[mapped_label] = [
                # snapshot: unnecessary-dict-index-lookup
                value_arrays[label][i]
                for i in range(len(array))
            ]  # PLR1733
    return mapped_arrays
```

```snapshot
error[PLR1733]: Unnecessary lookup of dictionary value by key
  --> src/mdtest_snippet.py:57:51
   |
57 |                 mapped_arrays[mapped_label][i] += value_arrays[label][i]  # PLR1733
   |                                                   ^^^^^^^^^^^^^^^^^^^
help: Use existing variable
   |
56 |                 # snapshot: unnecessary-dict-index-lookup
   -                 mapped_arrays[mapped_label][i] += value_arrays[label][i]  # PLR1733
57 +                 mapped_arrays[mapped_label][i] += array[i]  # PLR1733
58 |         else:
   |


error[PLR1733]: Unnecessary lookup of dictionary value by key
  --> src/mdtest_snippet.py:61:17
   |
61 |                 value_arrays[label][i]
   |                 ^^^^^^^^^^^^^^^^^^^
help: Use existing variable
   |
60 |                 # snapshot: unnecessary-dict-index-lookup
   -                 value_arrays[label][i]
61 +                 array[i]
62 |                 for i in range(len(array))
   |
```

A key introduced by a separate loop in a `for`-`else` suite is not the original item key.

```py
def for_else_no_false_positive(result: dict[str, float]) -> dict[str, float]:
    for res_glob, res_priority in result.items():
        if res_priority > 0:
            break
    else:
        for res_glob in result.keys():
            if result[res_glob] <= 0:  # okay, res_glob from loop may be unbound
                result.pop(res_glob)
    return result
```

Mutations inside a `while` loop and unpacking assignments to an item binding are accepted ([#29842](https://github.com/astral-sh/ruff/issues/29842)).

```py
def issue_29842():
    # Issue #29842: do not flag d[k] when d[k] is mutated in a while loop
    for fruit, count in FRUITS.items():
        while FRUITS[fruit] >= 2:
            print("eating banana")
            FRUITS[fruit] -= 2

    # unpack assignment to key
    for fruit_name, fruit_count in FRUITS.items():
        fruit_name, _ = 0, 0
        assert FRUITS[fruit_name] == 0

    # unpack assignment to value
    for fruit_name, fruit_count in FRUITS.items():
        _, fruit_count = 0, 0
        assert FRUITS[fruit_name] == 0

    # list unpack assignment
    for fruit_name, fruit_count in FRUITS.items():
        [fruit_name, _] = 0, 0
        assert FRUITS[fruit_name] == 0
```
