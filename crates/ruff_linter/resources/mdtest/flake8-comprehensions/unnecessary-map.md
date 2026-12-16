# `unnecessary-map` (`C417`)

```toml
target-version = "py315"
lint.select = ["C417"]
```

## Lambda rewrites

A `map` call with a suitable lambda can be rewritten as a generator expression or a collection comprehension. The fixes are unsafe.

```py
nums = [1, 2, 3]
# snapshot: unnecessary-map
map(lambda x: x + 1, nums)
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
 --> src/mdtest_snippet.py:3:1
  |
3 | map(lambda x: x + 1, nums)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
  |
2 | # snapshot: unnecessary-map
  - map(lambda x: x + 1, nums)
3 + (x + 1 for x in nums)
4 | # snapshot: unnecessary-map
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
map(lambda x: str(x), nums)
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
 --> src/mdtest_snippet.py:5:1
  |
5 | map(lambda x: str(x), nums)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
  |
4 | # snapshot: unnecessary-map
  - map(lambda x: str(x), nums)
5 + (str(x) for x in nums)
6 | # snapshot: unnecessary-map
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
list(map(lambda x: x * 2, nums))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a list comprehension)
 --> src/mdtest_snippet.py:7:1
  |
7 | list(map(lambda x: x * 2, nums))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a list comprehension
  |
6 | # snapshot: unnecessary-map
  - list(map(lambda x: x * 2, nums))
7 + [x * 2 for x in nums]
8 | # snapshot: unnecessary-map
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
set(map(lambda x: x % 2 == 0, nums))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a set comprehension)
 --> src/mdtest_snippet.py:9:1
  |
9 | set(map(lambda x: x % 2 == 0, nums))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a set comprehension
   |
8  | # snapshot: unnecessary-map
   - set(map(lambda x: x % 2 == 0, nums))
9  + {x % 2 == 0 for x in nums}
10 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
dict(map(lambda v: (v, v**2), nums))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a dict comprehension)
  --> src/mdtest_snippet.py:11:1
   |
11 | dict(map(lambda v: (v, v**2), nums))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a dict comprehension
   |
10 | # snapshot: unnecessary-map
   - dict(map(lambda v: (v, v**2), nums))
11 + {v: v**2 for v in nums}
12 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
dict(map(lambda v: [v, v**2], nums))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a dict comprehension)
  --> src/mdtest_snippet.py:13:1
   |
13 | dict(map(lambda v: [v, v**2], nums))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a dict comprehension
   |
12 | # snapshot: unnecessary-map
   - dict(map(lambda v: [v, v**2], nums))
13 + {v: v**2 for v in nums}
14 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
map(lambda _: 3.0, nums)
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:15:1
   |
15 | map(lambda _: 3.0, nums)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
14 | # snapshot: unnecessary-map
   - map(lambda _: 3.0, nums)
15 + (3.0 for _ in nums)
16 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
_ = "".join(map(lambda x: x in nums and "1" or "0", range(123)))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:17:13
   |
17 | _ = "".join(map(lambda x: x in nums and "1" or "0", range(123)))
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
16 | # snapshot: unnecessary-map
   - _ = "".join(map(lambda x: x in nums and "1" or "0", range(123)))
17 + _ = "".join((x in nums and "1" or "0" for x in range(123)))
18 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
all(map(lambda v: isinstance(v, dict), nums))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:19:5
   |
19 | all(map(lambda v: isinstance(v, dict), nums))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
18 | # snapshot: unnecessary-map
   - all(map(lambda v: isinstance(v, dict), nums))
19 + all((isinstance(v, dict) for v in nums))
20 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
filter(func, map(lambda v: v, nums))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:21:14
   |
21 | filter(func, map(lambda v: v, nums))
   |              ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
20 | # snapshot: unnecessary-map
   - filter(func, map(lambda v: v, nums))
21 + filter(func, (v for v in nums))
22 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

Inside f-strings and t-strings, a generated set or dict comprehension needs whitespace around its braces.

```py
# snapshot: unnecessary-map
_ = f"{set(map(lambda x: x % 2 == 0, nums))}"
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a set comprehension)
  --> src/mdtest_snippet.py:23:8
   |
23 | _ = f"{set(map(lambda x: x % 2 == 0, nums))}"
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a set comprehension
   |
22 | # snapshot: unnecessary-map
   - _ = f"{set(map(lambda x: x % 2 == 0, nums))}"
23 + _ = f"{ {x % 2 == 0 for x in nums} }"
24 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
_ = f"{dict(map(lambda v: (v, v**2), nums))}"
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a dict comprehension)
  --> src/mdtest_snippet.py:25:8
   |
25 | _ = f"{dict(map(lambda v: (v, v**2), nums))}"
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a dict comprehension
   |
24 | # snapshot: unnecessary-map
   - _ = f"{dict(map(lambda v: (v, v**2), nums))}"
25 + _ = f"{ {v: v**2 for v in nums} }"
26 | map(lambda x=2, y=1: x + y, nums, nums)
   |
note: This is an unsafe fix and may change runtime behavior
```

A normal callable, or a lambda with defaults, variadic arguments, or multiple input iterables, is left unchanged.

```py
map(lambda x=2, y=1: x + y, nums, nums)
set(map(lambda x, y: x, nums, nums))


def func(arg1: int, arg2: int = 4):
    return 2 * arg1 + arg2


list(map(func, nums))
```

A nested lambda that captures the outer parameter needs its original late binding. If the inner lambda shadows that parameter, rewriting is possible.

```py
map(lambda x: lambda: x, range(4))

# snapshot: unnecessary-map
map(lambda x: lambda x: x, range(4))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:38:1
   |
38 | map(lambda x: lambda x: x, range(4))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
37 | # snapshot: unnecessary-map
   - map(lambda x: lambda x: x, range(4))
38 + (lambda x: x for x in range(4))
39 | map(lambda x=1: x, nums)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
map(lambda x=1: x, nums)
map(lambda *args: len(args), range(4))
map(lambda **kwargs: len(kwargs), range(4))

dict(map(lambda k, v: (k, v), keys, values))
```

Conditional and tuple iterables retain the parentheses needed by the generator expression ([#7121](https://github.com/astral-sh/ruff/issues/7121)).

```py
# snapshot: unnecessary-map
map(lambda x: x, y if y else z)
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:45:1
   |
45 | map(lambda x: x, y if y else z)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
44 | # snapshot: unnecessary-map
   - map(lambda x: x, y if y else z)
45 + (x for x in (y if y else z))
46 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
map(lambda x: x, (y if y else z))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:47:1
   |
47 | map(lambda x: x, (y if y else z))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
46 | # snapshot: unnecessary-map
   - map(lambda x: x, (y if y else z))
47 + (x for x in (y if y else z))
48 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
map(lambda x: x, (x, y, z))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
  --> src/mdtest_snippet.py:49:1
   |
49 | map(lambda x: x, (x, y, z))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
   |
48 | # snapshot: unnecessary-map
   - map(lambda x: x, (x, y, z))
49 + (x for x in (x, y, z))
50 | a = [1, 2, 3]
   |
note: This is an unsafe fix and may change runtime behavior
```

Assignment expressions cannot appear in a comprehension's iterable expression, including when nested in that iterable ([#14808](https://github.com/astral-sh/ruff/issues/14808)).

```py
a = [1, 2, 3]
b = map(lambda x: x, c := a)
print(c)

map(lambda x: x, [c := a])
```

A lambda with no parameter or with more than one parameter cannot become a single-target comprehension ([#15796](https://github.com/astral-sh/ruff/issues/15796)).

```py
map(lambda: "const", nums)
list(map(lambda x, y: x * y, nums))


map(lambda: 1, "xyz")
map(lambda x, y: x, [(1, 2), (3, 4)])
list(map(lambda: 1, "xyz"))
list(map(lambda x, y: x, [(1, 2), (3, 4)]))
list(map(lambda: 1, "xyz"))
list(map(lambda x, y: x, [(1, 2), (3, 4)]))
```

Template strings need the same brace spacing as f-strings.

```py
# snapshot: unnecessary-map
_ = t"{set(map(lambda x: x % 2 == 0, nums))}"
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a set comprehension)
  --> src/mdtest_snippet.py:66:8
   |
66 | _ = t"{set(map(lambda x: x % 2 == 0, nums))}"
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a set comprehension
   |
65 | # snapshot: unnecessary-map
   - _ = t"{set(map(lambda x: x % 2 == 0, nums))}"
66 + _ = t"{ {x % 2 == 0 for x in nums} }"
67 | # snapshot: unnecessary-map
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-map
_ = t"{dict(map(lambda v: (v, v**2), nums))}"
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a dict comprehension)
  --> src/mdtest_snippet.py:68:8
   |
68 | _ = t"{dict(map(lambda v: (v, v**2), nums))}"
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a dict comprehension
   |
67 | # snapshot: unnecessary-map
   - _ = t"{dict(map(lambda v: (v, v**2), nums))}"
68 + _ = t"{ {v: v**2 for v in nums} }"
69 | map(lambda x: (yield x), [1, 2, 3])
   |
note: This is an unsafe fix and may change runtime behavior
```

A lambda containing `yield`, or one with two parameters divided by a positional-only marker, is left unchanged.

```py
map(lambda x: (yield x), [1, 2, 3])

map(lambda x, /, y: x + y, nums)
```

## Shadowed constructors and invalid inputs

When `list` is shadowed, the fix rewrites only the inner `map` as a generator expression ([#15809](https://github.com/astral-sh/ruff/issues/15809)). Invalid dictionary pair shapes, unpacked iterable arguments, and assignment expressions are left unchanged.

```py
def overshadowed_list():
    list = ...
    # snapshot: unnecessary-map
    list(map(lambda x: x, []))
```

```snapshot
error[C417]: Unnecessary `map()` usage (rewrite using a generator expression)
 --> src/mdtest_snippet.py:4:10
  |
4 |     list(map(lambda x: x, []))
  |          ^^^^^^^^^^^^^^^^^^^^
help: Replace `map()` with a generator expression
  |
3 |     # snapshot: unnecessary-map
  -     list(map(lambda x: x, []))
4 +     list((x for x in []))
5 | dict(map(lambda k: (k,), a))
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
dict(map(lambda k: (k,), a))
dict(map(lambda k: (k, v, 0), a))
dict(map(lambda k: [k], a))
dict(map(lambda k: [k, v, 0], a))
dict(map(lambda k: {k, v}, a))
dict(map(lambda k: {k: 0, v: 1}, a))

a = [(1, 2), (3, 4)]
map(lambda x: [*x, 10], *a)
map(lambda x: [*x, 10], *a, *b)
map(lambda x: [*x, 10], a, *b)


map(lambda x: x + 10, (a := []))
list(map(lambda x: x + 10, (a := [])))
set(map(lambda x: x + 10, (a := [])))
dict(map(lambda x: (x, 10), (a := [])))
```
