# `falsy-dict-get-fallback` (`RUF056`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF056"]
```

## Accepted uses

A missing or truthy fallback is accepted.

```py
my_dict = {"key": "value", "other_key": "other_value"}

value = my_dict.get("key")

value = my_dict.get("key", "default")
value = my_dict.get("key", 42)
value = my_dict.get("key", [1, 2, 3])
value = my_dict.get("key", {"nested": "dict"})
value = my_dict.get("key", set([1, 2]))
value = my_dict.get("key", True)
value = my_dict.get("key", "Non-empty string")
value = my_dict.get("key", 3.14)
value = my_dict.get("key", (1, 2))  # Tuples are truthy

value1 = my_dict.get("key1", {"k": "v"}).get("subkey")
value2 = my_dict.get("key2", [1, 2, 3]).append(4)
```

A falsy fallback is also accepted outside a boolean test, including assignments, return values,
comprehension elements, and nested calls.

```py
value = my_dict.get("key", False)

value = my_dict.get("key", "")

value = my_dict.get("key", [])

value = my_dict.get("key", {})

value = my_dict.get("key", set())

value = my_dict.get("key", 0)

value = my_dict.get("key", 0.0)

value = my_dict.get("key", None)

value = my_dict.get("key", list())
value = my_dict.get("key", dict())
value = my_dict.get("key", set())


def get_value(d):
    return d.get("key", False)


value1 = my_dict.get("key1", "default")
value2 = my_dict.get("key2", 0)
value3 = my_dict.get("key3", "another default")


class MyClass:
    def method(self):
        return self.data.get("key", {})


def outer():
    def inner():
        return my_dict.get("key", "")

    return inner()


falsy_value = None
value = my_dict.get("key", falsy_value)

truthy_value = "exists"
value = my_dict.get("key", truthy_value)

value = my_dict.get("key", 0 or "default")
value = my_dict.get("key", [] if condition else {})

value = my_dict.get(key="key", default=False)
value = my_dict.get(default=[], key="key")
```

```py
dicts = [my_dict, my_dict, my_dict]

get_fallback = lambda d: d.get("key", False)

results = [d.get("key", "") for d in dicts]

results = (d.get("key", None) for d in dicts)

value = my_dict.get("key", 0) if True else "default"


value = my_dict.get(
    "key",  # comment1
    [],  # comment2
)  # comment3
```

## Boolean tests

A falsy fallback is redundant in a boolean test: `dict.get` already returns `None` for a missing key.
The safe fix removes the fallback.

```py
my_dict = {"key": "value", "other_key": "other_value"}
```

```py
# snapshot: falsy-dict-get-fallback
value = "not found" if my_dict.get("key", False) else "default"  # [RUF056]
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
 --> src/mdtest_snippet.py:3:43
  |
3 | value = "not found" if my_dict.get("key", False) else "default"  # [RUF056]
  |                                           ^^^^^
help: Remove falsy fallback from `dict.get()`
  |
2 | # snapshot: falsy-dict-get-fallback
  - value = "not found" if my_dict.get("key", False) else "default"  # [RUF056]
3 + value = "not found" if my_dict.get("key") else "default"  # [RUF056]
4 | # error: 23 [falsy-dict-get-fallback]
  |
```

```py
# error: 23 [falsy-dict-get-fallback]
if my_dict.get("key", False):  # [RUF056]
    pass

# error: 32 [falsy-dict-get-fallback]
if True and my_dict.get("key", False):  # [RUF056]
    pass

# error: 23 [falsy-dict-get-fallback]
if my_dict.get("key", False) or True:  # [RUF056]
    pass

# error: 27 [falsy-dict-get-fallback]
assert my_dict.get("key", False)  # [RUF056]

# error: 26 [falsy-dict-get-fallback]
while my_dict.get("key", False):  # [RUF056]
    pass

# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", False)  # [RUF056]
```

The same check covers each recognized falsy literal or constructor.

```py
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", False)  # [RUF056]
```

```py
# snapshot: falsy-dict-get-fallback
value = not my_dict.get("key", [])  # [RUF056]
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
  --> src/mdtest_snippet.py:28:32
   |
28 | value = not my_dict.get("key", [])  # [RUF056]
   |                                ^^
help: Remove falsy fallback from `dict.get()`
   |
27 | # snapshot: falsy-dict-get-fallback
   - value = not my_dict.get("key", [])  # [RUF056]
28 + value = not my_dict.get("key")  # [RUF056]
29 | # snapshot: falsy-dict-get-fallback
   |
```

```py
# snapshot: falsy-dict-get-fallback
value = not my_dict.get("key", list())  # [RUF056]
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", {})  # [RUF056]
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", dict())  # [RUF056]
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", set())  # [RUF056]
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", None)  # [RUF056]
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", 0)  # [RUF056]
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", 0.0)  # [RUF056]
# error: 32 [falsy-dict-get-fallback]
value = not my_dict.get("key", "")  # [RUF056]
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
  --> src/mdtest_snippet.py:30:32
   |
30 | value = not my_dict.get("key", list())  # [RUF056]
   |                                ^^^^^^
help: Remove falsy fallback from `dict.get()`
   |
29 | # snapshot: falsy-dict-get-fallback
   - value = not my_dict.get("key", list())  # [RUF056]
30 + value = not my_dict.get("key")  # [RUF056]
31 | # error: 32 [falsy-dict-get-fallback]
   |
```

## Invalid arguments

Ruff still reports the fallback when the call has extra arguments or passes positional-only
arguments by keyword, but it does not offer a fix.

```py
my_dict = {"key": "value", "other_key": "other_value"}
```

```py
# snapshot: falsy-dict-get-fallback
not my_dict.get("key", False, "?!")
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
 --> src/mdtest_snippet.py:3:24
  |
3 | not my_dict.get("key", False, "?!")
  |                        ^^^^^
help: Remove falsy fallback from `dict.get()`
```

```py
# snapshot: falsy-dict-get-fallback
not my_dict.get("key", default=False)
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
 --> src/mdtest_snippet.py:5:24
  |
5 | not my_dict.get("key", default=False)
  |                        ^^^^^^^^^^^^^
help: Remove falsy fallback from `dict.get()`
```

```py
# error: 28 [falsy-dict-get-fallback]
not my_dict.get(key="key", default=False)
# error: 17 [falsy-dict-get-fallback]
not my_dict.get(default=[], key="key")
# snapshot: falsy-dict-get-fallback
not my_dict.get(default=False)
# error: 47 [falsy-dict-get-fallback]
not my_dict.get(key="key", other="something", default=False)
# error: 17 [falsy-dict-get-fallback]
not my_dict.get(default=False, other="something", key="test")
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
  --> src/mdtest_snippet.py:11:17
   |
11 | not my_dict.get(default=False)
   |                 ^^^^^^^^^^^^^
help: Remove falsy fallback from `dict.get()`
```

Comments do not make an otherwise invalid keyword call fixable.

```py
not my_dict.get(
    key="key",  # comment1
    # snapshot: falsy-dict-get-fallback
    default=False,  # comment2
)  # comment 3
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
  --> src/mdtest_snippet.py:19:5
   |
19 |     default=False,  # comment2
   |     ^^^^^^^^^^^^^
help: Remove falsy fallback from `dict.get()`
```

```py
not my_dict.get(
    # error: 5 [falsy-dict-get-fallback]
    default=[],  # comment1
    key="key",  # comment2
)  # comment 3
```

An unknown keyword also prevents the fix.

```py
# snapshot: falsy-dict-get-fallback
not my_dict.get("key", False, foo=...)
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
  --> src/mdtest_snippet.py:27:24
   |
27 | not my_dict.get("key", False, foo=...)
   |                        ^^^^^
help: Remove falsy fallback from `dict.get()`
```

## Parenthesized fallback

The safe fix removes the enclosing parentheses with the fallback.

<!-- fmt:off -->

```py
d = {}
# snapshot: falsy-dict-get-fallback
not d.get("key", (False))
```

```snapshot
error[RUF056]: Avoid providing a falsy fallback to `dict.get()` in boolean test positions. The default fallback `None` is already falsy.
 --> src/mdtest_snippet.py:3:19
  |
3 | not d.get("key", (False))
  |                   ^^^^^
help: Remove falsy fallback from `dict.get()`
  |
2 | # snapshot: falsy-dict-get-fallback
  - not d.get("key", (False))
3 + not d.get("key")
  |
```

<!-- fmt:on -->
