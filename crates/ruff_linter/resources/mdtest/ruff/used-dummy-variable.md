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

## Class, function, and import bindings

Local dummy names introduced by `class`, `def`, `import`, or `from ... import` are reported when
they are used. The unsafe fix renames the binding and its uses. For an unaliased import, the fix
adds an alias rather than rewriting the imported module or member name.

```py
def test_class_binding():
    # snapshot: used-dummy-variable
    class _C:
        pass

    return _C
```

```snapshot
error[RUF052]: Local dummy variable `_C` is accessed
 --> src/mdtest_snippet.py:3:11
  |
3 |     class _C:
  |           ^^
help: Remove leading underscores
  |
2 |     # snapshot: used-dummy-variable
  -     class _C:
3 +     class C:
4 |         pass
5 |
  -     return _C
6 +     return C
7 | def test_function_binding():
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
def test_function_binding():
    # snapshot: used-dummy-variable
    def _f():
        pass

    return _f
```

```snapshot
error[RUF052]: Local dummy variable `_f` is accessed
 --> src/mdtest_snippet.py:9:9
  |
9 |     def _f():
  |         ^^
help: Remove leading underscores
   |
8  |     # snapshot: used-dummy-variable
   -     def _f():
9  +     def f():
10 |         pass
11 |
   -     return _f
12 +     return f
13 | def test_import_alias_binding():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def test_import_alias_binding():
    # snapshot: used-dummy-variable
    import rlcompleter as _rlcompleter

    return _rlcompleter
```

```snapshot
error[RUF052]: Local dummy variable `_rlcompleter` is accessed
  --> src/mdtest_snippet.py:15:27
   |
15 |     import rlcompleter as _rlcompleter
   |                           ^^^^^^^^^^^^
help: Remove leading underscores
   |
14 |     # snapshot: used-dummy-variable
   -     import rlcompleter as _rlcompleter
15 +     import rlcompleter as rlcompleter
16 |
   -     return _rlcompleter
17 +     return rlcompleter
18 | def test_from_import_alias_binding():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def test_from_import_alias_binding():
    # snapshot: used-dummy-variable
    from sys import getandroidapilevel as _getandroidapilevel

    return _getandroidapilevel
```

```snapshot
error[RUF052]: Local dummy variable `_getandroidapilevel` is accessed
  --> src/mdtest_snippet.py:20:43
   |
20 |     from sys import getandroidapilevel as _getandroidapilevel
   |                                           ^^^^^^^^^^^^^^^^^^^
help: Remove leading underscores
   |
19 |     # snapshot: used-dummy-variable
   -     from sys import getandroidapilevel as _getandroidapilevel
20 +     from sys import getandroidapilevel as getandroidapilevel
21 |
   -     return _getandroidapilevel
22 +     return getandroidapilevel
23 | def test_unaliased_dummy_import():
   |
note: This is an unsafe fix and may change runtime behavior
```

Unaliased imports whose bound name is a dummy name are reported the same way:

```py
def test_unaliased_dummy_import():
    # snapshot: used-dummy-variable
    import _thread

    return _thread
```

```snapshot
error[RUF052]: Local dummy variable `_thread` is accessed
  --> src/mdtest_snippet.py:25:12
   |
25 |     import _thread
   |            ^^^^^^^
help: Remove leading underscores
   |
24 |     # snapshot: used-dummy-variable
   -     import _thread
25 +     import _thread as thread
26 |
   -     return _thread
27 +     return thread
28 | def test_unaliased_dummy_from_import():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def test_unaliased_dummy_from_import():
    # error: [used-dummy-variable] "Local dummy variable `_helper` is accessed"
    from sys import _helper

    return _helper
```

Async functions, recursive functions, and annotation uses are reported too:

```py
def test_async_function_binding():
    # error: [used-dummy-variable] "Local dummy variable `_a` is accessed"
    async def _a():
        pass

    return _a


def test_recursive_function_binding():
    # error: [used-dummy-variable] "Local dummy variable `_g` is accessed"
    def _g(n):
        return 0 if n == 0 else _g(n - 1)

    return _g(1)


def test_class_used_in_annotation():
    # error: [used-dummy-variable] "Local dummy variable `_C` is accessed"
    class _C:
        pass

    value: _C
    return value


def test_nested_function_binding():
    def inner():
        # error: [used-dummy-variable] "Local dummy variable `_C` is accessed"
        class _C:
            pass

        return _C

    return inner
```

## Bindings that should not be reported

Unused dummy class, function, and import bindings are accepted, as are dummy names bound at module
or class scope. Dunder names, function parameters, and non-dummy import names stay ignored.

```py
class _ModuleClass:  # ok
    pass


_ModuleClass()

def _module_function():  # ok
    pass


_module_function()

import rlcompleter as _module_import  # ok

_module_import

from sys import getandroidapilevel as _module_from_import  # ok

_module_from_import


class Outer:
    class _Inner:  # ok
        pass

    value = _Inner


def unused_bindings():
    class _C:  # ok
        pass

    def _f():  # ok
        pass

    import rlcompleter as _rlcompleter  # ok
    from sys import getandroidapilevel as _getandroidapilevel  # ok
    import _thread  # ok


def dunder_bindings():
    class __C__:  # ok
        pass

    __C__

    def __f__():  # ok
        pass

    __f__


def parameter_binding(_var):  # ok
    return _var


def non_dummy_imports():
    import rlcompleter  # ok

    rlcompleter

    from sys import getandroidapilevel  # ok

    getandroidapilevel

    import os.path  # ok

    os.path
```
