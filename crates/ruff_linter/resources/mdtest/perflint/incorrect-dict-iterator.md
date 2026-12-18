# `incorrect-dict-iterator` (`PERF102`)

```toml
target-version = "py310"
lint.select = ["PERF102"]
```

## Dictionary iteration

Ruff reports iterations over `.items()` when only the key or only the value is used. The suggested replacement is unsafe because Ruff does not know whether the object implements mapping methods with the usual semantics.

```py
some_dict = {"a": 12, "b": 32, "c": 44}
```

When the key is unused, the fix iterates over `.values()` and removes the unused target.

```py
def f():
    # snapshot: incorrect-dict-iterator
    for _, value in some_dict.items():  # PERF102
        print(value)
```

```snapshot
error[PERF102]: When using only the values of a dict use the `values()` method
 --> src/mdtest_snippet.py:4:21
  |
4 |     for _, value in some_dict.items():  # PERF102
  |                     ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.values()`
  |
3 |     # snapshot: incorrect-dict-iterator
  -     for _, value in some_dict.items():  # PERF102
4 +     for value in some_dict.values():  # PERF102
5 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

When the value is unused, the fix uses `.keys()` instead.

```py
def f():
    # snapshot: incorrect-dict-iterator
    for key, _ in some_dict.items():  # PERF102
        print(key)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
 --> src/mdtest_snippet.py:8:19
  |
8 |     for key, _ in some_dict.items():  # PERF102
  |                   ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
  |
7 |     # snapshot: incorrect-dict-iterator
  -     for key, _ in some_dict.items():  # PERF102
8 +     for key in some_dict.keys():  # PERF102
9 |         print(key)
  |
note: This is an unsafe fix and may change runtime behavior
```

The used name need not be `key`, and a tuple containing only unused names is also discarded.

```py
def f():
    # error: 30 [incorrect-dict-iterator] "When using only the keys of a dict use the `keys()` method"
    for weird_arg_name, _ in some_dict.items():  # PERF102
        print(weird_arg_name)


def f():
    # snapshot: incorrect-dict-iterator
    for name, (_, _) in some_dict.items():  # PERF102
        print(name)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
  --> src/mdtest_snippet.py:18:25
   |
18 |     for name, (_, _) in some_dict.items():  # PERF102
   |                         ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
   |
17 |     # snapshot: incorrect-dict-iterator
   -     for name, (_, _) in some_dict.items():  # PERF102
18 +     for name in some_dict.keys():  # PERF102
19 |         print(name)
   |
note: This is an unsafe fix and may change runtime behavior
```

If part of each target tuple is used, both sides of `.items()` are needed. Otherwise, the fix preserves the nested target that remains in use.

```py
def f():
    for name, (value1, _) in some_dict.items():  # OK
        print(name, value1)


def f():
    # snapshot: incorrect-dict-iterator
    for (key1, _), (_, _) in some_dict.items():  # PERF102
        print(key1)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
  --> src/mdtest_snippet.py:27:30
   |
27 |     for (key1, _), (_, _) in some_dict.items():  # PERF102
   |                              ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
   |
26 |     # snapshot: incorrect-dict-iterator
   -     for (key1, _), (_, _) in some_dict.items():  # PERF102
27 +     for (key1, _) in some_dict.keys():  # PERF102
28 |         print(key1)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    # snapshot: incorrect-dict-iterator
    for (_, (_, _)), (value, _) in some_dict.items():  # PERF102
        print(value)
```

```snapshot
error[PERF102]: When using only the values of a dict use the `values()` method
  --> src/mdtest_snippet.py:31:36
   |
31 |     for (_, (_, _)), (value, _) in some_dict.items():  # PERF102
   |                                    ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.values()`
   |
30 |     # snapshot: incorrect-dict-iterator
   -     for (_, (_, _)), (value, _) in some_dict.items():  # PERF102
31 +     for (value, _) in some_dict.values():  # PERF102
32 |         print(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    for (_, key2), (value1, _) in some_dict.items():  # OK
        print(key2, value1)
```

Parentheses around the complete loop target do not change whether its components are used. The fix drops the discarded component and retains the used tuple.

<!-- fmt:off -->

```py
def f():
    for ((_, key2), (value1, _)) in some_dict.items():  # OK
        print(key2, value1)


def f():
    # snapshot: incorrect-dict-iterator
    for ((_, key2), (_, _)) in some_dict.items():  # PERF102
        print(key2)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
  --> src/mdtest_snippet.py:43:32
   |
43 |     for ((_, key2), (_, _)) in some_dict.items():  # PERF102
   |                                ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
   |
42 |     # snapshot: incorrect-dict-iterator
   -     for ((_, key2), (_, _)) in some_dict.items():  # PERF102
43 +     for (_, key2) in some_dict.keys():  # PERF102
44 |         print(key2)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

More deeply nested targets and ordinary key-value iteration are accepted when both sides are used. Calls with positional arguments, `.keys()`, and `.values()` are also accepted.

```py
def f():
    for (_, _, _, variants), (r_language, _, _, _) in some_dict.items():  # OK
        print(variants, r_language)


def f():
    for (_, _, (_, variants)), (_, (_, (r_language, _))) in some_dict.items():  # OK
        print(variants, r_language)


def f():
    for key, value in some_dict.items():  # OK
        print(key, value)


def f():
    for _, value in some_dict.items(12):  # OK
        print(value)


def f():
    for key in some_dict.keys():  # OK
        print(key)


def f():
    for value in some_dict.values():  # OK
        print(value)
```

The fix preserves parentheses around a receiver, whether it is a call or an attribute access.

```py
def f():
    # snapshot: incorrect-dict-iterator
    for name, (_, _) in (some_function()).items():  # PERF102
        print(name)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
  --> src/mdtest_snippet.py:75:25
   |
75 |     for name, (_, _) in (some_function()).items():  # PERF102
   |                         ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
   |
74 |     # snapshot: incorrect-dict-iterator
   -     for name, (_, _) in (some_function()).items():  # PERF102
75 +     for name in (some_function()).keys():  # PERF102
76 |         print(name)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    # snapshot: incorrect-dict-iterator
    for name, (_, _) in (some_function().some_attribute).items():  # PERF102
        print(name)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
  --> src/mdtest_snippet.py:79:25
   |
79 |     for name, (_, _) in (some_function().some_attribute).items():  # PERF102
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
   |
78 |     # snapshot: incorrect-dict-iterator
   -     for name, (_, _) in (some_function().some_attribute).items():  # PERF102
79 +     for name in (some_function().some_attribute).keys():  # PERF102
80 |         print(name)
   |
note: This is an unsafe fix and may change runtime behavior
```

An unused binding can have a name other than `_`.

```py
def f():
    # snapshot: incorrect-dict-iterator
    for name, unused_value in some_dict.items():  # PERF102
        print(name)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
  --> src/mdtest_snippet.py:83:31
   |
83 |     for name, unused_value in some_dict.items():  # PERF102
   |                               ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
   |
82 |     # snapshot: incorrect-dict-iterator
   -     for name, unused_value in some_dict.items():  # PERF102
83 +     for name in some_dict.keys():  # PERF102
84 |         print(name)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    # snapshot: incorrect-dict-iterator
    for unused_name, value in some_dict.items():  # PERF102
        print(value)
```

```snapshot
error[PERF102]: When using only the values of a dict use the `values()` method
  --> src/mdtest_snippet.py:87:31
   |
87 |     for unused_name, value in some_dict.items():  # PERF102
   |                               ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.values()`
   |
86 |     # snapshot: incorrect-dict-iterator
   -     for unused_name, value in some_dict.items():  # PERF102
87 +     for value in some_dict.values():  # PERF102
88 |         print(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

A tightly spaced loop header still receives the required spaces in the replacement ([#7097](https://github.com/astral-sh/ruff/issues/7097)).

<!-- fmt:off -->

```py
def _create_context(name_to_value):
    # snapshot: incorrect-dict-iterator
    for(B,D)in A.items():
        if(C:=name_to_value.get(B.name)):A.run(B.set,C)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
  --> src/mdtest_snippet.py:91:16
   |
91 |     for(B,D)in A.items():
   |                ^^^^^^^
help: Replace `.items()` with `.keys()`
   |
90 |     # snapshot: incorrect-dict-iterator
   -     for(B,D)in A.items():
91 +     for B in A.keys():
92 |         if(C:=name_to_value.get(B.name)):A.run(B.set,C)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Comprehensions that use both bindings, keep each item intact, or use a binding in a filter are accepted.

```py
_ = [(k, v) for k, v in some_dict.items()]  # OK (both used)


_ = [item for item in some_dict.items()]  # OK (not tuple target)


_ = [k for k, v in some_dict.items() if v]  # OK (v used in condition)
```

## Stable and preview behavior

Stable mode accepts iteration over dictionary items in a comprehension; preview reports it when
only the keys are used.

```py
some_dict = {"a": 12, "b": 32, "c": 44}
_ = [key for key, _ in some_dict.items()]  # error(preview): [incorrect-dict-iterator]
```

Preview also reports set and dictionary comprehensions and generator expressions, with unsafe fixes that iterate over the keys directly.

```py
# snapshot(preview): incorrect-dict-iterator
_ = {k for k, _ in some_dict.items()}  # PERF102
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
 --> src/mdtest_snippet.py:4:20
  |
4 | _ = {k for k, _ in some_dict.items()}  # PERF102
  |                    ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
  |
3 | # snapshot(preview): incorrect-dict-iterator
  - _ = {k for k, _ in some_dict.items()}  # PERF102
4 + _ = {k for k in some_dict.keys()}  # PERF102
5 | # snapshot(preview): incorrect-dict-iterator
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot(preview): incorrect-dict-iterator
_ = {k: "v" for k, _ in some_dict.items()}  # PERF102
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
 --> src/mdtest_snippet.py:6:25
  |
6 | _ = {k: "v" for k, _ in some_dict.items()}  # PERF102
  |                         ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
  |
5 | # snapshot(preview): incorrect-dict-iterator
  - _ = {k: "v" for k, _ in some_dict.items()}  # PERF102
6 + _ = {k: "v" for k in some_dict.keys()}  # PERF102
7 | # snapshot(preview): incorrect-dict-iterator
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot(preview): incorrect-dict-iterator
_ = (k for k, _ in some_dict.items())  # PERF102
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
 --> src/mdtest_snippet.py:8:20
  |
8 | _ = (k for k, _ in some_dict.items())  # PERF102
  |                    ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
  |
7 | # snapshot(preview): incorrect-dict-iterator
  - _ = (k for k, _ in some_dict.items())  # PERF102
8 + _ = (k for k in some_dict.keys())  # PERF102
9 | # snapshot(preview): incorrect-dict-iterator
  |
note: This is an unsafe fix and may change runtime behavior
```

Preview also reports comprehensions that use only dictionary values.

```py
# snapshot(preview): incorrect-dict-iterator
_ = [v for _, v in some_dict.items()]  # PERF102
```

```snapshot
error[PERF102]: When using only the values of a dict use the `values()` method
  --> src/mdtest_snippet.py:10:20
   |
10 | _ = [v for _, v in some_dict.items()]  # PERF102
   |                    ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.values()`
   |
9  | # snapshot(preview): incorrect-dict-iterator
   - _ = [v for _, v in some_dict.items()]  # PERF102
10 + _ = [v for v in some_dict.values()]  # PERF102
   |
note: This is an unsafe fix and may change runtime behavior
```

## Comprehensions in preview

```toml
target-version = "py310"
lint.select = ["PERF102"]
lint.preview = true
```

In preview mode, the same check applies to comprehensions and generator expressions ([#6638](https://github.com/astral-sh/ruff/issues/6638)).

```py
some_dict = {"a": 12, "b": 32, "c": 44}
# snapshot: incorrect-dict-iterator
_ = [k for k, _ in some_dict.items()]  # PERF102
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
 --> src/mdtest_snippet.py:3:20
  |
3 | _ = [k for k, _ in some_dict.items()]  # PERF102
  |                    ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
  |
2 | # snapshot: incorrect-dict-iterator
  - _ = [k for k, _ in some_dict.items()]  # PERF102
3 + _ = [k for k in some_dict.keys()]  # PERF102
4 | # snapshot: incorrect-dict-iterator
  |
note: This is an unsafe fix and may change runtime behavior
```

A comprehension can discard a named binding or encounter the dictionary in a later `for` clause.

```py
# snapshot: incorrect-dict-iterator
_ = [k for k, v in some_dict.items()]  # PERF102 (v unused)
```

```snapshot
error[PERF102]: When using only the keys of a dict use the `keys()` method
 --> src/mdtest_snippet.py:5:20
  |
5 | _ = [k for k, v in some_dict.items()]  # PERF102 (v unused)
  |                    ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.keys()`
  |
4 | # snapshot: incorrect-dict-iterator
  - _ = [k for k, v in some_dict.items()]  # PERF102 (v unused)
5 + _ = [k for k in some_dict.keys()]  # PERF102 (v unused)
6 | # snapshot: incorrect-dict-iterator
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: incorrect-dict-iterator
_ = [v for x in range(1) for _, v in some_dict.items()]  # PERF102
```

```snapshot
error[PERF102]: When using only the values of a dict use the `values()` method
 --> src/mdtest_snippet.py:7:38
  |
7 | _ = [v for x in range(1) for _, v in some_dict.items()]  # PERF102
  |                                      ^^^^^^^^^^^^^^^
help: Replace `.items()` with `.values()`
  |
6 | # snapshot: incorrect-dict-iterator
  - _ = [v for x in range(1) for _, v in some_dict.items()]  # PERF102
7 + _ = [v for x in range(1) for v in some_dict.values()]  # PERF102
  |
note: This is an unsafe fix and may change runtime behavior
```
