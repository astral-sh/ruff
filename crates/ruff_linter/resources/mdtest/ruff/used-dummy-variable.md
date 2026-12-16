# `used-dummy-variable` (`RUF052`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF052"]
```

## Accepted dummy names

An unused target and a non-dummy variable name are accepted.

```py
def process_data():
    return 42


def test_correct_dummy_usage():
    my_list = [{"foo": 1}, {"foo": 2}]

    # Should NOT detect - dummy variable is not used
    [process_data() for _ in my_list]  # OK: `_` is ignored by rule

    # Should NOT detect - dummy variable is not used
    [item["foo"] for item in my_list]  # OK: not a dummy variable name

    # Should NOT detect - dummy variable is not used
    [42 for _unused in my_list]  # OK: `_unused` is not accessed
```

## For loops

A dummy name that is read in a loop body is reported. The unsafe fix renames its binding and uses.

```py
def test_for_loops():
    my_list = [{"foo": 1}, {"foo": 2}]

    # Should detect used dummy variable
    # snapshot: used-dummy-variable
    for _item in my_list:
        print(_item["foo"])  # RUF052: Local dummy variable `_item` is accessed

    # Should detect used dummy variable
    # snapshot: used-dummy-variable
    # error: 17 [used-dummy-variable] "Local dummy variable `_value` is accessed"
    for _index, _value in enumerate(my_list):
        # fmt: off
        result = _index + _value["foo"]  # RUF052: Both `_index` and `_value` are accessed
        # fmt: on
```

```snapshot
error[RUF052]: Local dummy variable `_item` is accessed
 --> src/mdtest_snippet.py:6:9
  |
6 |     for _item in my_list:
  |         ^^^^^
help: Remove leading underscores
  |
5 |     # snapshot: used-dummy-variable
  -     for _item in my_list:
  -         print(_item["foo"])  # RUF052: Local dummy variable `_item` is accessed
6 +     for item in my_list:
7 +         print(item["foo"])  # RUF052: Local dummy variable `_item` is accessed
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF052]: Local dummy variable `_index` is accessed
  --> src/mdtest_snippet.py:12:9
   |
12 |     for _index, _value in enumerate(my_list):
   |         ^^^^^^
help: Remove leading underscores
   |
11 |     # error: 17 [used-dummy-variable] "Local dummy variable `_value` is accessed"
   -     for _index, _value in enumerate(my_list):
12 +     for index, _value in enumerate(my_list):
13 |         # fmt: off
   -         result = _index + _value["foo"]  # RUF052: Both `_index` and `_value` are accessed
14 +         result = index + _value["foo"]  # RUF052: Both `_index` and `_value` are accessed
15 |         # fmt: on
   |
note: This is an unsafe fix and may change runtime behavior
```

## List comprehensions

Comprehensions are checked in their own scope, including nested comprehensions and filters.

```py
def test_list_comprehensions():
    my_list = [{"foo": 1}, {"foo": 2}]

    # Should detect used dummy variable
    # fmt: off
    # snapshot: used-dummy-variable
    result = [_item["foo"] for _item in my_list]  # RUF052: Local dummy variable `_item` is accessed
    # fmt: on

    # Should detect used dummy variable in nested comprehension
    # error: 33 [used-dummy-variable] "Local dummy variable `_item` is accessed"
    # error: 56 [used-dummy-variable] "Local dummy variable `_sublist` is accessed"
    nested = [[_item["foo"] for _item in _sublist] for _sublist in [my_list, my_list]]
    # RUF052: Both `_item` and `_sublist` are accessed

    # Should detect with conditions
    # snapshot: used-dummy-variable
    filtered = [_item["foo"] for _item in my_list if _item["foo"] > 0]
```

```snapshot
error[RUF052]: Local dummy variable `_item` is accessed
 --> src/mdtest_snippet.py:7:32
  |
7 |     result = [_item["foo"] for _item in my_list]  # RUF052: Local dummy variable `_item` is accessed
  |                                ^^^^^
help: Remove leading underscores
  |
6 |     # snapshot: used-dummy-variable
  -     result = [_item["foo"] for _item in my_list]  # RUF052: Local dummy variable `_item` is accessed
7 +     result = [item["foo"] for item in my_list]  # RUF052: Local dummy variable `_item` is accessed
8 |     # fmt: on
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF052]: Local dummy variable `_item` is accessed
  --> src/mdtest_snippet.py:18:34
   |
18 |     filtered = [_item["foo"] for _item in my_list if _item["foo"] > 0]
   |                                  ^^^^^
help: Remove leading underscores
   |
17 |     # snapshot: used-dummy-variable
   -     filtered = [_item["foo"] for _item in my_list if _item["foo"] > 0]
18 +     filtered = [item["foo"] for item in my_list if item["foo"] > 0]
   |
note: This is an unsafe fix and may change runtime behavior
```

## Dictionary comprehensions

Bindings used as dictionary keys or values are reported. Nested bindings are renamed in their respective scopes.

```py
def test_dict_comprehensions():
    my_list = [{"key": "a", "value": 1}, {"key": "b", "value": 2}]

    # Should detect used dummy variable
    # snapshot: used-dummy-variable
    result = {_item["key"]: _item["value"] for _item in my_list}
    # RUF052: Local dummy variable `_item` is accessed

    # Should detect with enumerate
    # error: 43 [used-dummy-variable] "Local dummy variable `_index` is accessed"
    # error: 51 [used-dummy-variable] "Local dummy variable `_item` is accessed"
    indexed = {_index: _item["value"] for _index, _item in enumerate(my_list)}
    # RUF052: Both `_index` and `_item` are accessed

    # Should detect in nested dict comprehension
    # fmt: off
    # error: 59 [used-dummy-variable] "Local dummy variable `_inner` is accessed"
    nested = {_outer: {_inner["key"]: _inner["value"] for _inner in sublist}
              # snapshot: used-dummy-variable
              for _outer, sublist in enumerate([my_list])}
    # fmt: on
```

```snapshot
error[RUF052]: Local dummy variable `_item` is accessed
 --> src/mdtest_snippet.py:6:48
  |
6 |     result = {_item["key"]: _item["value"] for _item in my_list}
  |                                                ^^^^^
help: Remove leading underscores
  |
5 |     # snapshot: used-dummy-variable
  -     result = {_item["key"]: _item["value"] for _item in my_list}
6 +     result = {item["key"]: item["value"] for item in my_list}
7 |     # RUF052: Local dummy variable `_item` is accessed
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF052]: Local dummy variable `_outer` is accessed
  --> src/mdtest_snippet.py:20:19
   |
20 |               for _outer, sublist in enumerate([my_list])}
   |                   ^^^^^^
help: Remove leading underscores
   |
17 |     # error: 59 [used-dummy-variable] "Local dummy variable `_inner` is accessed"
   -     nested = {_outer: {_inner["key"]: _inner["value"] for _inner in sublist}
18 +     nested = {outer: {_inner["key"]: _inner["value"] for _inner in sublist}
19 |               # snapshot: used-dummy-variable
   -               for _outer, sublist in enumerate([my_list])}
20 +               for outer, sublist in enumerate([my_list])}
21 |     # fmt: on
   |
note: This is an unsafe fix and may change runtime behavior
```

## Set comprehensions

The same check applies to set comprehensions and their filters.

```py
def test_set_comprehensions():
    my_list = [{"foo": 1}, {"foo": 2}, {"foo": 1}]  # Note: duplicate values

    # Should detect used dummy variable
    # error: 39 [used-dummy-variable] "Local dummy variable `_item` is accessed"
    unique_values = {_item["foo"] for _item in my_list}
    # RUF052: Local dummy variable `_item` is accessed

    # Should detect with conditions
    # snapshot: used-dummy-variable
    filtered_set = {_item["foo"] for _item in my_list if _item["foo"] > 0}
    # RUF052: Local dummy variable `_item` is accessed

    # Should detect with complex expression
    # error: 39 [used-dummy-variable] "Local dummy variable `_item` is accessed"
    processed = {_item["foo"] * 2 for _item in my_list}
```

```snapshot
error[RUF052]: Local dummy variable `_item` is accessed
  --> src/mdtest_snippet.py:11:38
   |
11 |     filtered_set = {_item["foo"] for _item in my_list if _item["foo"] > 0}
   |                                      ^^^^^
help: Remove leading underscores
   |
10 |     # snapshot: used-dummy-variable
   -     filtered_set = {_item["foo"] for _item in my_list if _item["foo"] > 0}
11 +     filtered_set = {item["foo"] for item in my_list if item["foo"] > 0}
12 |     # RUF052: Local dummy variable `_item` is accessed
   |
note: This is an unsafe fix and may change runtime behavior
```

## Generator expressions

Generator bindings are checked too. When removing a leading underscore would shadow an existing variable, the fix uses a trailing underscore instead.

```py
def test_generator_expressions():
    my_list = [{"foo": 1}, {"foo": 2}]

    # Should detect used dummy variable
    # error: 29 [used-dummy-variable] "Local dummy variable `_item` is accessed"
    gen = (_item["foo"] for _item in my_list)
    # RUF052: Local dummy variable `_item` is accessed

    # Should detect when passed to function
    # error: 34 [used-dummy-variable] "Local dummy variable `_item` is accessed"
    total = sum(_item["foo"] for _item in my_list)
    # RUF052: Local dummy variable `_item` is accessed

    # Should detect with multiple generators
    # snapshot: used-dummy-variable
    # snapshot: used-dummy-variable
    pairs = ((_x, _y) for _x in range(3) for _y in range(3) if _x != _y)
    # RUF052: Both `_x` and `_y` are accessed

    # Should detect in nested generator
    # fmt: off
    # snapshot: used-dummy-variable
    # snapshot: used-dummy-variable
    nested_gen = (sum(_inner["foo"] for _inner in sublist) for _sublist in [my_list] for sublist in _sublist)
    # fmt: on
```

```snapshot
error[RUF052]: Local dummy variable `_x` is accessed
  --> src/mdtest_snippet.py:17:27
   |
17 |     pairs = ((_x, _y) for _x in range(3) for _y in range(3) if _x != _y)
   |                           ^^
help: Remove leading underscores
   |
16 |     # snapshot: used-dummy-variable
   -     pairs = ((_x, _y) for _x in range(3) for _y in range(3) if _x != _y)
17 +     pairs = ((x, _y) for x in range(3) for _y in range(3) if x != _y)
18 |     # RUF052: Both `_x` and `_y` are accessed
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF052]: Local dummy variable `_y` is accessed
  --> src/mdtest_snippet.py:17:46
   |
17 |     pairs = ((_x, _y) for _x in range(3) for _y in range(3) if _x != _y)
   |                                              ^^
help: Remove leading underscores
   |
16 |     # snapshot: used-dummy-variable
   -     pairs = ((_x, _y) for _x in range(3) for _y in range(3) if _x != _y)
17 +     pairs = ((_x, y) for _x in range(3) for y in range(3) if _x != y)
18 |     # RUF052: Both `_x` and `_y` are accessed
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF052]: Local dummy variable `_inner` is accessed
  --> src/mdtest_snippet.py:24:41
   |
24 |     nested_gen = (sum(_inner["foo"] for _inner in sublist) for _sublist in [my_list] for sublist in _sublist)
   |                                         ^^^^^^
help: Remove leading underscores
   |
23 |     # snapshot: used-dummy-variable
   -     nested_gen = (sum(_inner["foo"] for _inner in sublist) for _sublist in [my_list] for sublist in _sublist)
24 +     nested_gen = (sum(inner["foo"] for inner in sublist) for _sublist in [my_list] for sublist in _sublist)
25 |     # fmt: on
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF052]: Local dummy variable `_sublist` is accessed
  --> src/mdtest_snippet.py:24:64
   |
24 |     nested_gen = (sum(_inner["foo"] for _inner in sublist) for _sublist in [my_list] for sublist in _sublist)
   |                                                                ^^^^^^^^
help: Prefer using trailing underscores to avoid shadowing a variable
   |
23 |     # snapshot: used-dummy-variable
   -     nested_gen = (sum(_inner["foo"] for _inner in sublist) for _sublist in [my_list] for sublist in _sublist)
24 +     nested_gen = (sum(_inner["foo"] for _inner in sublist) for sublist_ in [my_list] for sublist in sublist_)
25 |     # fmt: on
   |
note: This is an unsafe fix and may change runtime behavior
```

## Mixed comprehensions

Nested comprehensions and generators retain their separate bindings.

```py
def test_mixed_comprehensions():
    data = [{"items": [1, 2, 3]}, {"items": [4, 5, 6]}]

    # Should detect in mixed comprehensions
    result = [
        # snapshot: used-dummy-variable
        # error: 60 [used-dummy-variable] "Local dummy variable `_key` is accessed"
        {_key: [_val * 2 for _val in _record["items"]] for _key in ["doubled"]}
        # snapshot: used-dummy-variable
        for _record in data
    ]
    # RUF052: `_key`, `_val`, and `_record` are all accessed

    # Should detect in generator passed to list constructor
    # error: 43 [used-dummy-variable] "Local dummy variable `_item` is accessed"
    gen_list = list(_item["items"][0] for _item in data)
```

```snapshot
error[RUF052]: Local dummy variable `_val` is accessed
 --> src/mdtest_snippet.py:8:30
  |
8 |         {_key: [_val * 2 for _val in _record["items"]] for _key in ["doubled"]}
  |                              ^^^^
help: Remove leading underscores
  |
7 |         # error: 60 [used-dummy-variable] "Local dummy variable `_key` is accessed"
  -         {_key: [_val * 2 for _val in _record["items"]] for _key in ["doubled"]}
8 +         {_key: [val * 2 for val in _record["items"]] for _key in ["doubled"]}
9 |         # snapshot: used-dummy-variable
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF052]: Local dummy variable `_record` is accessed
  --> src/mdtest_snippet.py:10:13
   |
10 |         for _record in data
   |             ^^^^^^^
help: Remove leading underscores
   |
7  |         # error: 60 [used-dummy-variable] "Local dummy variable `_key` is accessed"
   -         {_key: [_val * 2 for _val in _record["items"]] for _key in ["doubled"]}
8  +         {_key: [_val * 2 for _val in record["items"]] for _key in ["doubled"]}
9  |         # snapshot: used-dummy-variable
   -         for _record in data
10 +         for record in data
11 |     ]
   |
note: This is an unsafe fix and may change runtime behavior
```
