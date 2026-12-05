# `unnecessary-list-comprehension-dict` (`C404`)

```toml
target-version = "py315"
lint.select = ["C404"]
```

## List comprehensions passed to dict

A list comprehension yielding key-value pairs can be rewritten as a dictionary comprehension.
Additional keywords are accepted.

```py
# snapshot: unnecessary-list-comprehension-dict
dict([(i, i) for i in range(3)])
dict([(i, i) for i in range(3)], z=4)
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:2:1
  |
2 | dict([(i, i) for i in range(3)])
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
1 | # snapshot: unnecessary-list-comprehension-dict
  - dict([(i, i) for i in range(3)])
2 + {i: i for i in range(3)}
3 | dict([(i, i) for i in range(3)], z=4)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Dictionary comprehensions in f-strings

The fixer retains the outer quote style and pads the dictionary comprehension at interpolation boundaries. Each call in a larger expression is fixed independently.

```py
def f(x):
    return x
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-dict
f'{dict([(s,s) for s in "ab"])}'
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:4:4
  |
4 | f'{dict([(s,s) for s in "ab"])}'
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
3 | # snapshot: unnecessary-list-comprehension-dict
  - f'{dict([(s,s) for s in "ab"])}'
4 + f'{ {s: s for s in "ab"} }'
5 | # snapshot: unnecessary-list-comprehension-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-list-comprehension-dict
f"{dict([(s,s) for s in 'ab'])}"
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:6:4
  |
6 | f"{dict([(s,s) for s in 'ab'])}"
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
5 | # snapshot: unnecessary-list-comprehension-dict
  - f"{dict([(s,s) for s in 'ab'])}"
6 + f"{ {s: s for s in 'ab'} }"
7 | # snapshot: unnecessary-list-comprehension-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-list-comprehension-dict
f"{dict([(s, s) for s in 'ab'])}"
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:8:4
  |
8 | f"{dict([(s, s) for s in 'ab'])}"
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
7 | # snapshot: unnecessary-list-comprehension-dict
  - f"{dict([(s, s) for s in 'ab'])}"
8 + f"{ {s: s for s in 'ab'} }"
9 | # snapshot: unnecessary-list-comprehension-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-dict
f"{dict([(s,f(s)) for s in 'ab'])}"
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:10:4
   |
10 | f"{dict([(s,f(s)) for s in 'ab'])}"
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
9  | # snapshot: unnecessary-list-comprehension-dict
   - f"{dict([(s,f(s)) for s in 'ab'])}"
10 + f"{ {s: f(s) for s in 'ab'} }"
11 | # snapshot: unnecessary-list-comprehension-dict
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-list-comprehension-dict
# snapshot: unnecessary-list-comprehension-dict
f'{dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"])}'
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:13:4
   |
13 | f'{dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"])}'
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
12 | # snapshot: unnecessary-list-comprehension-dict
   - f'{dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"])}'
13 + f'{ {s: s for s in "ab"} | dict([(s,s) for s in "ab"])}'
14 | # snapshot: unnecessary-list-comprehension-dict
   |
note: This is an unsafe fix and may change runtime behavior


error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:13:34
   |
13 | f'{dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"])}'
   |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
12 | # snapshot: unnecessary-list-comprehension-dict
   - f'{dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"])}'
13 + f'{dict([(s,s) for s in "ab"]) | {s: s for s in "ab"} }'
14 | # snapshot: unnecessary-list-comprehension-dict
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-list-comprehension-dict
# snapshot: unnecessary-list-comprehension-dict
f'{ dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"]) }'
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:16:5
   |
16 | f'{ dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"]) }'
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
15 | # snapshot: unnecessary-list-comprehension-dict
   - f'{ dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"]) }'
16 + f'{ {s: s for s in "ab"} | dict([(s,s) for s in "ab"]) }'
   |
note: This is an unsafe fix and may change runtime behavior


error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:16:35
   |
16 | f'{ dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"]) }'
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
15 | # snapshot: unnecessary-list-comprehension-dict
   - f'{ dict([(s,s) for s in "ab"]) | dict([(s,s) for s in "ab"]) }'
16 + f'{ dict([(s,s) for s in "ab"]) | {s: s for s in "ab"} }'
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Compact comprehension syntax

The fix converts a compact tuple target without changing the spacing in the remaining comprehension ([#7087](https://github.com/astral-sh/ruff/issues/7087)).

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-dict
saved.append(dict([(k, v)for k,v in list(unique_instance.__dict__.items()) if k in [f.name for f in unique_instance._meta.fields]]))
```

```snapshot
error[C404]: Unnecessary list comprehension (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:2:14
  |
2 | saved.append(dict([(k, v)for k,v in list(unique_instance.__dict__.items()) if k in [f.name for f in unique_instance._meta.fields]]))
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
1 | # snapshot: unnecessary-list-comprehension-dict
  - saved.append(dict([(k, v)for k,v in list(unique_instance.__dict__.items()) if k in [f.name for f in unique_instance._meta.fields]]))
2 + saved.append({k: v for k,v in list(unique_instance.__dict__.items()) if k in [f.name for f in unique_instance._meta.fields]})
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
