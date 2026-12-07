# `in-dict-keys` (`SIM118`)

```toml
target-version = "py315"
lint.select = ["SIM118"]
```

## Membership and iteration

Membership checks, loops, and comprehensions can use a dictionary directly instead of calling `keys()`.

```py
obj = {}

# snapshot: in-dict-keys
key in obj.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
 --> src/mdtest_snippet.py:4:1
  |
4 | key in obj.keys()  # SIM118
  | ^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
  |
3 | # snapshot: in-dict-keys
  - key in obj.keys()  # SIM118
4 + key in obj  # SIM118
5 | # snapshot: in-dict-keys
  |
```

```py
# snapshot: in-dict-keys
key not in obj.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key not in dict` instead of `key not in dict.keys()`
 --> src/mdtest_snippet.py:6:1
  |
6 | key not in obj.keys()  # SIM118
  | ^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
  |
5 | # snapshot: in-dict-keys
  - key not in obj.keys()  # SIM118
6 + key not in obj  # SIM118
7 | # snapshot: in-dict-keys
  |
```

```py
# snapshot: in-dict-keys
foo["bar"] in obj.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
 --> src/mdtest_snippet.py:8:1
  |
8 | foo["bar"] in obj.keys()  # SIM118
  | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
  |
7 | # snapshot: in-dict-keys
  - foo["bar"] in obj.keys()  # SIM118
8 + foo["bar"] in obj  # SIM118
9 | # snapshot: in-dict-keys
  |
```

```py
# snapshot: in-dict-keys
foo["bar"] not in obj.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key not in dict` instead of `key not in dict.keys()`
  --> src/mdtest_snippet.py:10:1
   |
10 | foo["bar"] not in obj.keys()  # SIM118
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
9  | # snapshot: in-dict-keys
   - foo["bar"] not in obj.keys()  # SIM118
10 + foo["bar"] not in obj  # SIM118
11 | # snapshot: in-dict-keys
   |
```

<!-- fmt:off -->

```py
# snapshot: in-dict-keys
foo['bar'] in obj.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:12:1
   |
12 | foo['bar'] in obj.keys()  # SIM118
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
11 | # snapshot: in-dict-keys
   - foo['bar'] in obj.keys()  # SIM118
12 + foo['bar'] in obj  # SIM118
13 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
foo['bar'] not in obj.keys()  # SIM118
```

<!-- fmt:on -->

```snapshot
error[SIM118]: Use `key not in dict` instead of `key not in dict.keys()`
  --> src/mdtest_snippet.py:14:1
   |
14 | foo['bar'] not in obj.keys()  # SIM118
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
13 | # snapshot: in-dict-keys
   - foo['bar'] not in obj.keys()  # SIM118
14 + foo['bar'] not in obj  # SIM118
15 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
foo() in obj.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:16:1
   |
16 | foo() in obj.keys()  # SIM118
   | ^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
15 | # snapshot: in-dict-keys
   - foo() in obj.keys()  # SIM118
16 + foo() in obj  # SIM118
17 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
foo() not in obj.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key not in dict` instead of `key not in dict.keys()`
  --> src/mdtest_snippet.py:18:1
   |
18 | foo() not in obj.keys()  # SIM118
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
17 | # snapshot: in-dict-keys
   - foo() not in obj.keys()  # SIM118
18 + foo() not in obj  # SIM118
19 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
for key in obj.keys():  # SIM118
    pass
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:20:5
   |
20 | for key in obj.keys():  # SIM118
   |     ^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
19 | # snapshot: in-dict-keys
   - for key in obj.keys():  # SIM118
20 + for key in obj:  # SIM118
21 |     pass
   |
```

Wrapping the keys in a list is left unchanged, so the loop can mutate the dictionary.

```py
for key in list(obj.keys()):
    if some_property(key):
        del obj[key]

# snapshot: in-dict-keys
[k for k in obj.keys()]  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:27:8
   |
27 | [k for k in obj.keys()]  # SIM118
   |        ^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
26 | # snapshot: in-dict-keys
   - [k for k in obj.keys()]  # SIM118
27 + [k for k in obj]  # SIM118
28 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
{k for k in obj.keys()}  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:29:8
   |
29 | {k for k in obj.keys()}  # SIM118
   |        ^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
28 | # snapshot: in-dict-keys
   - {k for k in obj.keys()}  # SIM118
29 + {k for k in obj}  # SIM118
30 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
{k: k for k in obj.keys()}  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:31:11
   |
31 | {k: k for k in obj.keys()}  # SIM118
   |           ^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
30 | # snapshot: in-dict-keys
   - {k: k for k in obj.keys()}  # SIM118
31 + {k: k for k in obj}  # SIM118
32 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
(k for k in obj.keys())  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:33:8
   |
33 | (k for k in obj.keys())  # SIM118
   |        ^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
32 | # snapshot: in-dict-keys
   - (k for k in obj.keys())  # SIM118
33 + (k for k in obj)  # SIM118
34 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
key in (obj or {}).keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:35:1
   |
35 | key in (obj or {}).keys()  # SIM118
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
34 | # snapshot: in-dict-keys
   - key in (obj or {}).keys()  # SIM118
35 + key in (obj or {})  # SIM118
36 | # snapshot: in-dict-keys
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: in-dict-keys
(key) in (obj or {}).keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:37:1
   |
37 | (key) in (obj or {}).keys()  # SIM118
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
36 | # snapshot: in-dict-keys
   - (key) in (obj or {}).keys()  # SIM118
37 + (key) in (obj or {})  # SIM118
38 | from typing import KeysView
   |
note: This is an unsafe fix and may change runtime behavior
```

An implementation of `__contains__` can inspect its own keys without recursing through itself.

```py
from typing import KeysView


class Foo:
    def keys(self) -> KeysView[object]: ...

    def __contains__(self, key: object) -> bool:
        return key in self.keys()  # OK
```

The fix inserts spacing when removing `keys()` would join tokens ([#7124](https://github.com/astral-sh/ruff/issues/7124)).

<!-- fmt:off -->

```py
# snapshot: in-dict-keys
key in obj.keys()and foo
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:47:1
   |
47 | key in obj.keys()and foo
   | ^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
46 | # snapshot: in-dict-keys
   - key in obj.keys()and foo
47 + key in obj and foo
48 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
(key in obj.keys())and foo
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:49:2
   |
49 | (key in obj.keys())and foo
   |  ^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
48 | # snapshot: in-dict-keys
   - (key in obj.keys())and foo
49 + (key in obj)and foo
50 | # snapshot: in-dict-keys
   |
```

```py
# snapshot: in-dict-keys
key in (obj.keys())and foo
```

<!-- fmt:on -->

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:51:1
   |
51 | key in (obj.keys())and foo
   | ^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
50 | # snapshot: in-dict-keys
   - key in (obj.keys())and foo
51 + key in (obj)and foo
52 | from builtins import dict as SneakyDict
   |
```

An alias imported for the built-in `dict` is recognized as well.

```py
from builtins import dict as SneakyDict
```

```py
d = SneakyDict()
# snapshot: in-dict-keys
key in d.keys()  # SIM118
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:55:1
   |
55 | key in d.keys()  # SIM118
   | ^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
54 | # snapshot: in-dict-keys
   - key in d.keys()  # SIM118
55 + key in d  # SIM118
   |
```
