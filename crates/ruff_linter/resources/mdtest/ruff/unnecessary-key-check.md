# `unnecessary-key-check` (`RUF019`)

```toml
target-version = "py315"
lint.select = ["RUF019"]
```

## Boolean key checks

An explicit membership check followed by a lookup can use `dict.get`. The safe fix preserves an
enclosing negation.

```py
# snapshot: unnecessary-key-check
not ("key" in dct and dct["key"])
```

```snapshot
error[RUF019]: Unnecessary key check before dictionary access
 --> src/mdtest_snippet.py:2:6
  |
2 | not ("key" in dct and dct["key"])
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.get`
  |
1 | # snapshot: unnecessary-key-check
  - not ("key" in dct and dct["key"])
2 + not (dct.get("key"))
3 | # snapshot: unnecessary-key-check
  |
```

The same replacement applies inside an explicit `bool` conversion.

```py
# snapshot: unnecessary-key-check
bool("key" in dct and dct["key"])
```

```snapshot
error[RUF019]: Unnecessary key check before dictionary access
 --> src/mdtest_snippet.py:4:6
  |
4 | bool("key" in dct and dct["key"])
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.get`
  |
3 | # snapshot: unnecessary-key-check
  - bool("key" in dct and dct["key"])
4 + bool(dct.get("key"))
  |
```

## Keys, parentheses, and side effects

The key may be a literal or a name. Ruff preserves parentheses inside the subscription when it rewrites the check.

```py
d = {}
# error: [unnecessary-key-check]
if "k" in d and d["k"]:
    pass

k = "k"
# error: [unnecessary-key-check]
if k in d and d[k]:
    pass
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-key-check
if (k) in d and d[k]:
    pass

# snapshot: unnecessary-key-check
if k in d and d[(k)]:
    pass
```

```snapshot
error[RUF019]: Unnecessary key check before dictionary access
  --> src/mdtest_snippet.py:11:4
   |
11 | if (k) in d and d[k]:
   |    ^^^^^^^^^^^^^^^^^
help: Replace with `dict.get`
   |
10 | # snapshot: unnecessary-key-check
   - if (k) in d and d[k]:
11 + if d.get(k):
12 |     pass
   |


error[RUF019]: Unnecessary key check before dictionary access
  --> src/mdtest_snippet.py:15:4
   |
15 | if k in d and d[(k)]:
   |    ^^^^^^^^^^^^^^^^^
help: Replace with `dict.get`
   |
14 | # snapshot: unnecessary-key-check
   - if k in d and d[(k)]:
15 + if d.get((k)):
16 |     pass
   |
```

<!-- fmt:on -->

A key check used as a value, repeated calls, and assignment expressions are left unchanged.

```py
v = "k" in d and d["k"]
if f() in d and d[f()]:
    pass
if (k := "key") in d and d[(k := "key")]:
    pass
```

Removing a comment inside the condition makes the fix unsafe.

<!-- fmt:off -->

```py
if (
        # snapshot: unnecessary-key-check
        "key" in d
        and  # text
        d ["key"]
):
    ...
```

```snapshot
error[RUF019]: Unnecessary key check before dictionary access
  --> src/mdtest_snippet.py:24:9
   |
24 | /         "key" in d
25 | |         and  # text
26 | |         d ["key"]
   | |_________________^
help: Replace with `dict.get`
   |
23 |         # snapshot: unnecessary-key-check
   -         "key" in d
   -         and  # text
   -         d ["key"]
24 +         d.get("key")
25 | ):
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

An interpolated object may have a side-effecting `__str__`, so its rewrite is unsafe. Literal-only f-strings can be rewritten safely.

```py
class Formatter:
    def __str__(self):
        print("side effect!")
        return "key"


c = Formatter()
# snapshot: unnecessary-key-check
if f"{c}" in d and d[f"{c}"]:
    pass

# snapshot: unnecessary-key-check
if f"{1}" in d and d[f"{1}"]:
    pass

# snapshot: unnecessary-key-check
if f"key" in d and d[f"key"]:
    pass
```

```snapshot
error[RUF019]: Unnecessary key check before dictionary access
  --> src/mdtest_snippet.py:37:4
   |
37 | if f"{c}" in d and d[f"{c}"]:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.get`
   |
36 | # snapshot: unnecessary-key-check
   - if f"{c}" in d and d[f"{c}"]:
37 + if d.get(f"{c}"):
38 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF019]: Unnecessary key check before dictionary access
  --> src/mdtest_snippet.py:41:4
   |
41 | if f"{1}" in d and d[f"{1}"]:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.get`
   |
40 | # snapshot: unnecessary-key-check
   - if f"{1}" in d and d[f"{1}"]:
41 + if d.get(f"{1}"):
42 |     pass
   |


error[RUF019]: Unnecessary key check before dictionary access
  --> src/mdtest_snippet.py:45:4
   |
45 | if f"key" in d and d[f"key"]:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.get`
   |
44 | # snapshot: unnecessary-key-check
   - if f"key" in d and d[f"key"]:
45 + if d.get(f"key"):
46 |     pass
   |
```
