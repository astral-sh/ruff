# `dict-get-with-none-default` (`SIM910`)

```toml
target-version = "py315"
lint.select = ["SIM910"]
```

## Redundant None defaults

`dict.get` returns `None` by default. In ordinary calls without comments, an explicit `None`
default can be removed safely.

```py
# snapshot: dict-get-with-none-default
{}.get(key, None)

# snapshot: dict-get-with-none-default
{}.get("key", None)

# OK
{}.get(key)

# OK
{}.get("key")

# OK
{}.get(key, False)

# OK
{}.get("key", False)
```

```snapshot
error[SIM910]: Use `{}.get(key)` instead of `{}.get(key, None)`
 --> src/mdtest_snippet.py:2:1
  |
2 | {}.get(key, None)
  | ^^^^^^^^^^^^^^^^^
help: Replace `{}.get(key, None)` with `{}.get(key)`
  |
1 | # snapshot: dict-get-with-none-default
  - {}.get(key, None)
2 + {}.get(key)
3 |
  |


error[SIM910]: Use `{}.get("key")` instead of `{}.get("key", None)`
 --> src/mdtest_snippet.py:5:1
  |
5 | {}.get("key", None)
  | ^^^^^^^^^^^^^^^^^^^
help: Replace `{}.get("key", None)` with `{}.get("key")`
  |
4 | # snapshot: dict-get-with-none-default
  - {}.get("key", None)
5 + {}.get("key")
6 |
  |
```

The same simplification applies to assignment expressions, assignments, parenthesized literals,
and a variable bound to a dictionary.

```py
# snapshot: dict-get-with-none-default
if a := {}.get(key, None):
    pass

# snapshot: dict-get-with-none-default
a = {}.get(key, None)

# snapshot: dict-get-with-none-default
({}).get(key, None)

ages = {"Tom": 23, "Maria": 23, "Dog": 11}
# snapshot: dict-get-with-none-default
age = ages.get("Cat", None)
```

```snapshot
error[SIM910]: Use `{}.get(key)` instead of `{}.get(key, None)`
  --> src/mdtest_snippet.py:19:9
   |
19 | if a := {}.get(key, None):
   |         ^^^^^^^^^^^^^^^^^
help: Replace `{}.get(key, None)` with `{}.get(key)`
   |
18 | # snapshot: dict-get-with-none-default
   - if a := {}.get(key, None):
19 + if a := {}.get(key):
20 |     pass
   |


error[SIM910]: Use `{}.get(key)` instead of `{}.get(key, None)`
  --> src/mdtest_snippet.py:23:5
   |
23 | a = {}.get(key, None)
   |     ^^^^^^^^^^^^^^^^^
help: Replace `{}.get(key, None)` with `{}.get(key)`
   |
22 | # snapshot: dict-get-with-none-default
   - a = {}.get(key, None)
23 + a = {}.get(key)
24 |
   |


error[SIM910]: Use `({}).get(key)` instead of `({}).get(key, None)`
  --> src/mdtest_snippet.py:26:1
   |
26 | ({}).get(key, None)
   | ^^^^^^^^^^^^^^^^^^^
help: Replace `({}).get(key, None)` with `({}).get(key)`
   |
25 | # snapshot: dict-get-with-none-default
   - ({}).get(key, None)
26 + ({}).get(key)
27 |
   |


error[SIM910]: Use `ages.get("Cat")` instead of `ages.get("Cat", None)`
  --> src/mdtest_snippet.py:30:7
   |
30 | age = ages.get("Cat", None)
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace `ages.get("Cat", None)` with `ages.get("Cat")`
   |
29 | # snapshot: dict-get-with-none-default
   - age = ages.get("Cat", None)
30 + age = ages.get("Cat")
31 | # OK
   |
```

Dictionary keyword arguments, annotated dictionary parameters, and a locally named `dict` are
recognized; lists and unknown object types are not
([#18777](https://github.com/astral-sh/ruff/issues/18777)).

<!-- fmt:off -->

```py
# OK
ages = ["Tom", "Maria", "Dog"]
age = ages.get("Cat", None)


def foo(**kwargs):
    # snapshot: dict-get-with-none-default
    a = kwargs.get('a', None)


def foo(some_dict: dict):
    # snapshot: dict-get-with-none-default
    a = some_dict.get('a', None)


# OK
def foo(some_other: object):
    a = some_other.get('a', None)


# OK
def foo(some_other):
    a = some_other.get('a', None)


def foo():
    dict = {"Tom": 23, "Maria": 23, "Dog": 11}
    # snapshot: dict-get-with-none-default
    age = dict.get("Cat", None)
```

<!-- fmt:on -->

```snapshot
error[SIM910]: Use `kwargs.get('a')` instead of `kwargs.get('a', None)`
  --> src/mdtest_snippet.py:38:9
   |
38 |     a = kwargs.get('a', None)
   |         ^^^^^^^^^^^^^^^^^^^^^
help: Replace `kwargs.get('a', None)` with `kwargs.get('a')`
   |
37 |     # snapshot: dict-get-with-none-default
   -     a = kwargs.get('a', None)
38 +     a = kwargs.get('a')
39 |
   |


error[SIM910]: Use `some_dict.get('a')` instead of `some_dict.get('a', None)`
  --> src/mdtest_snippet.py:43:9
   |
43 |     a = some_dict.get('a', None)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `some_dict.get('a', None)` with `some_dict.get('a')`
   |
42 |     # snapshot: dict-get-with-none-default
   -     a = some_dict.get('a', None)
43 +     a = some_dict.get('a')
44 |
   |


error[SIM910]: Use `dict.get("Cat")` instead of `dict.get("Cat", None)`
  --> src/mdtest_snippet.py:59:11
   |
59 |     age = dict.get("Cat", None)
   |           ^^^^^^^^^^^^^^^^^^^^^
help: Replace `dict.get("Cat", None)` with `dict.get("Cat")`
   |
58 |     # snapshot: dict-get-with-none-default
   -     age = dict.get("Cat", None)
59 +     age = dict.get("Cat")
60 | ages = {"Tom": 23, "Maria": 23, "Dog": 11}
   |
```

The key can be a method call, attribute, conditional expression, or function call without changing
which argument is removed ([#20341](https://github.com/astral-sh/ruff/issues/20341)).

```py
ages = {"Tom": 23, "Maria": 23, "Dog": 11}
key_source = {"Thomas": "Tom"}
# snapshot: dict-get-with-none-default
age = ages.get(key_source.get("Thomas", "Tom"), None)


class Data:
    def __init__(self):
        self.name = "Tom"


data = Data()
ages = {"Tom": 23, "Maria": 23, "Dog": 11}
# snapshot: dict-get-with-none-default
age = ages.get(data.name, None)

ages = {"Tom": 23, "Maria": 23, "Dog": 11}
# snapshot: dict-get-with-none-default
age = ages.get("Tom" if True else "Maria", None)


def get_key():
    return "Tom"


ages = {"Tom": 23, "Maria": 23, "Dog": 11}
# snapshot: dict-get-with-none-default
age = ages.get(get_key(), None)
```

```snapshot
error[SIM910]: Use `ages.get(key_source.get("Thomas", "Tom"))` instead of `ages.get(key_source.get("Thomas", "Tom"), None)`
  --> src/mdtest_snippet.py:63:7
   |
63 | age = ages.get(key_source.get("Thomas", "Tom"), None)
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `ages.get(key_source.get("Thomas", "Tom"), None)` with `ages.get(key_source.get("Thomas", "Tom"))`
   |
62 | # snapshot: dict-get-with-none-default
   - age = ages.get(key_source.get("Thomas", "Tom"), None)
63 + age = ages.get(key_source.get("Thomas", "Tom"))
64 |
   |


error[SIM910]: Use `ages.get(data.name)` instead of `ages.get(data.name, None)`
  --> src/mdtest_snippet.py:74:7
   |
74 | age = ages.get(data.name, None)
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `ages.get(data.name, None)` with `ages.get(data.name)`
   |
73 | # snapshot: dict-get-with-none-default
   - age = ages.get(data.name, None)
74 + age = ages.get(data.name)
75 |
   |


error[SIM910]: Use `ages.get("Tom" if True else "Maria")` instead of `ages.get("Tom" if True else "Maria", None)`
  --> src/mdtest_snippet.py:78:7
   |
78 | age = ages.get("Tom" if True else "Maria", None)
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `ages.get("Tom" if True else "Maria", None)` with `ages.get("Tom" if True else "Maria")`
   |
77 | # snapshot: dict-get-with-none-default
   - age = ages.get("Tom" if True else "Maria", None)
78 + age = ages.get("Tom" if True else "Maria")
79 |
   |


error[SIM910]: Use `ages.get(get_key())` instead of `ages.get(get_key(), None)`
  --> src/mdtest_snippet.py:87:7
   |
87 | age = ages.get(get_key(), None)
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `ages.get(get_key(), None)` with `ages.get(get_key())`
   |
86 | # snapshot: dict-get-with-none-default
   - age = ages.get(get_key(), None)
87 + age = ages.get(get_key())
88 | # snapshot: dict-get-with-none-default
   |
```

An intervening comment is removed with the default argument, so that fix is unsafe.

```py
# snapshot: dict-get-with-none-default
age = ages.get(
    "Cat",
    # text
    None,
)
```

```snapshot
error[SIM910]: Use `dict.get()` without default value
  --> src/mdtest_snippet.py:89:7
   |
89 |   age = ages.get(
   |  _______^
90 | |     "Cat",
91 | |     # text
92 | |     None,
93 | | )
   | |_^
help: Remove default value
   |
88 | # snapshot: dict-get-with-none-default
   - age = ages.get(
   -     "Cat",
   -     # text
   -     None,
   - )
89 + age = ages.get("Cat")
   |
note: This is an unsafe fix and may change runtime behavior
```
