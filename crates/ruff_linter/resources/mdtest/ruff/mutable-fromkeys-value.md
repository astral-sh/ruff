# `mutable-fromkeys-value` (`RUF024`)

```toml
target-version = "py315"
lint.select = ["RUF024"]
```

## Mutable values

`dict.fromkeys` shares one value across all keys. Ruff offers an unsafe comprehension fix when that
value is mutable.

```py
pierogi_fillings = [
    "cabbage",
    "strawberry",
    "cheese",
    "blueberry",
]

# snapshot: mutable-fromkeys-value
dict.fromkeys(pierogi_fillings, [])
# snapshot: mutable-fromkeys-value
dict.fromkeys(pierogi_fillings, list())
```

```snapshot
error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
 --> src/mdtest_snippet.py:9:1
  |
9 | dict.fromkeys(pierogi_fillings, [])
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
8  | # snapshot: mutable-fromkeys-value
   - dict.fromkeys(pierogi_fillings, [])
9  + {key: [] for key in pierogi_fillings}
10 | # snapshot: mutable-fromkeys-value
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
  --> src/mdtest_snippet.py:11:1
   |
11 | dict.fromkeys(pierogi_fillings, list())
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
10 | # snapshot: mutable-fromkeys-value
   - dict.fromkeys(pierogi_fillings, list())
11 + {key: list() for key in pierogi_fillings}
12 | # snapshot: mutable-fromkeys-value
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix preserves the chosen dictionary or set constructor and any initial contents.

```py
# snapshot: mutable-fromkeys-value
dict.fromkeys(pierogi_fillings, {})
# snapshot: mutable-fromkeys-value
dict.fromkeys(pierogi_fillings, set())
# snapshot: mutable-fromkeys-value
dict.fromkeys(pierogi_fillings, {"pre": "populated!"})
# snapshot: mutable-fromkeys-value
dict.fromkeys(pierogi_fillings, dict())
```

```snapshot
error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
  --> src/mdtest_snippet.py:13:1
   |
13 | dict.fromkeys(pierogi_fillings, {})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
12 | # snapshot: mutable-fromkeys-value
   - dict.fromkeys(pierogi_fillings, {})
13 + {key: {} for key in pierogi_fillings}
14 | # snapshot: mutable-fromkeys-value
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
  --> src/mdtest_snippet.py:15:1
   |
15 | dict.fromkeys(pierogi_fillings, set())
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
14 | # snapshot: mutable-fromkeys-value
   - dict.fromkeys(pierogi_fillings, set())
15 + {key: set() for key in pierogi_fillings}
16 | # snapshot: mutable-fromkeys-value
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
  --> src/mdtest_snippet.py:17:1
   |
17 | dict.fromkeys(pierogi_fillings, {"pre": "populated!"})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
16 | # snapshot: mutable-fromkeys-value
   - dict.fromkeys(pierogi_fillings, {"pre": "populated!"})
17 + {key: {"pre": "populated!"} for key in pierogi_fillings}
18 | # snapshot: mutable-fromkeys-value
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
  --> src/mdtest_snippet.py:19:1
   |
19 | dict.fromkeys(pierogi_fillings, dict())
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
18 | # snapshot: mutable-fromkeys-value
   - dict.fromkeys(pierogi_fillings, dict())
19 + {key: dict() for key in pierogi_fillings}
20 | import builtins
   |
note: This is an unsafe fix and may change runtime behavior
```

The qualified `builtins.dict` form is recognized too.

```py
import builtins

# snapshot: mutable-fromkeys-value
builtins.dict.fromkeys(pierogi_fillings, dict())
```

```snapshot
error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
  --> src/mdtest_snippet.py:23:1
   |
23 | builtins.dict.fromkeys(pierogi_fillings, dict())
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
22 | # snapshot: mutable-fromkeys-value
   - builtins.dict.fromkeys(pierogi_fillings, dict())
23 + {key: dict() for key in pierogi_fillings}
24 | dict.fromkeys(pierogi_fillings)
   |
note: This is an unsafe fix and may change runtime behavior
```

Omitting the value or supplying an immutable value is accepted.

```py
dict.fromkeys(pierogi_fillings)
dict.fromkeys(pierogi_fillings, None)
dict.fromkeys(pierogi_fillings, 1)
dict.fromkeys(pierogi_fillings, ("blessed", "tuples", "don't", "mutate"))
dict.fromkeys(pierogi_fillings, "neither do strings")
```

Unknown constructors, unrelated receivers, and a shadowed `dict` name are not reported.

```py
class MysteryBox: ...


dict.fromkeys(pierogi_fillings, MysteryBox)
bar.fromkeys(pierogi_fillings, [])


def bad_dict() -> None:
    dict = MysteryBox()
    dict.fromkeys(pierogi_fillings, [])
```

The comprehension chooses a fresh loop variable when `key` and `key_0` are already bound.

```py
key = "xy"
key_0 = "z"
# snapshot: mutable-fromkeys-value
dict.fromkeys("ABC", list(key))
```

```snapshot
error[RUF024]: Do not pass mutable objects as values to `dict.fromkeys`
  --> src/mdtest_snippet.py:42:1
   |
42 | dict.fromkeys("ABC", list(key))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with comprehension
   |
41 | # snapshot: mutable-fromkeys-value
   - dict.fromkeys("ABC", list(key))
42 + {key_1: list(key) for key_1 in "ABC"}
   |
note: This is an unsafe fix and may change runtime behavior
```
