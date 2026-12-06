# `unnecessary-comprehension` (`C416`)

```toml
target-version = "py315"
lint.select = ["C416"]
```

## Identity comprehensions

Identity list, set, and dictionary comprehensions can be replaced by constructor calls.
Reconstructing a nested value is accepted.

```py
x = [1, 2, 3]
y = [("a", 1), ("b", 2), ("c", 3)]
z = [(1,), (2,), (3,)]
d = {"a": 1, "b": 2, "c": 3}

# snapshot: unnecessary-comprehension
[i for i in x]
# snapshot: unnecessary-comprehension
{i for i in x}
# snapshot: unnecessary-comprehension
{k: v for k, v in y}
# snapshot: unnecessary-comprehension
{k: v for k, v in d.items()}
# snapshot: unnecessary-comprehension
[(k, v) for k, v in d.items()]
# snapshot: unnecessary-comprehension
[(k, v) for [k, v] in d.items()]
{k: (a, b) for k, (a, b) in d.items()}
```

```snapshot
error[C416]: Unnecessary list comprehension (rewrite using `list()`)
 --> src/mdtest_snippet.py:7:1
  |
7 | [i for i in x]
  | ^^^^^^^^^^^^^^
help: Rewrite using `list()`
  |
6 | # snapshot: unnecessary-comprehension
  - [i for i in x]
7 + list(x)
8 | # snapshot: unnecessary-comprehension
  |
note: This is an unsafe fix and may change runtime behavior


error[C416]: Unnecessary set comprehension (rewrite using `set()`)
 --> src/mdtest_snippet.py:9:1
  |
9 | {i for i in x}
  | ^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
8  | # snapshot: unnecessary-comprehension
   - {i for i in x}
9  + set(x)
10 | # snapshot: unnecessary-comprehension
   |
note: This is an unsafe fix and may change runtime behavior


error[C416]: Unnecessary dict comprehension (rewrite using `dict()`)
  --> src/mdtest_snippet.py:11:1
   |
11 | {k: v for k, v in y}
   | ^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `dict()`
   |
10 | # snapshot: unnecessary-comprehension
   - {k: v for k, v in y}
11 + dict(y)
12 | # snapshot: unnecessary-comprehension
   |
note: This is an unsafe fix and may change runtime behavior


error[C416]: Unnecessary dict comprehension (rewrite using `dict()`)
  --> src/mdtest_snippet.py:13:1
   |
13 | {k: v for k, v in d.items()}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `dict()`
   |
12 | # snapshot: unnecessary-comprehension
   - {k: v for k, v in d.items()}
13 + dict(d.items())
14 | # snapshot: unnecessary-comprehension
   |
note: This is an unsafe fix and may change runtime behavior


error[C416]: Unnecessary list comprehension (rewrite using `list()`)
  --> src/mdtest_snippet.py:15:1
   |
15 | [(k, v) for k, v in d.items()]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `list()`
   |
14 | # snapshot: unnecessary-comprehension
   - [(k, v) for k, v in d.items()]
15 + list(d.items())
16 | # snapshot: unnecessary-comprehension
   |
note: This is an unsafe fix and may change runtime behavior


error[C416]: Unnecessary list comprehension (rewrite using `list()`)
  --> src/mdtest_snippet.py:17:1
   |
17 | [(k, v) for [k, v] in d.items()]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `list()`
   |
16 | # snapshot: unnecessary-comprehension
   - [(k, v) for [k, v] in d.items()]
17 + list(d.items())
18 | {k: (a, b) for k, (a, b) in d.items()}
   |
note: This is an unsafe fix and may change runtime behavior
```

Unpacking that changes the yielded value, filters, multiple generators, and transformed keys or values are accepted.

```py
[i for (i,) in z]
[i for i, j in y]
[i for i in x if i > 1]
[i for i in x for j in x]

{v: k for k, v in y}
{k.foo: k for k in y}
{k["foo"]: k for k in y}
{k: v if v else None for k, v in y}
```

An identity comprehension nested inside another call is still reported.

<!-- fmt:off -->

```py
# snapshot: unnecessary-comprehension
any(len(symbol_table.get_by_type(symbol_type)) > 0 for symbol_type in[t for t in SymbolType])
```

<!-- fmt:on -->

```snapshot
error[C416]: Unnecessary list comprehension (rewrite using `list()`)
  --> src/mdtest_snippet.py:29:70
   |
29 | any(len(symbol_table.get_by_type(symbol_type)) > 0 for symbol_type in[t for t in SymbolType])
   |                                                                      ^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `list()`
   |
28 | # snapshot: unnecessary-comprehension
   - any(len(symbol_table.get_by_type(symbol_type)) > 0 for symbol_type in[t for t in SymbolType])
29 + any(len(symbol_table.get_by_type(symbol_type)) > 0 for symbol_type in list(SymbolType))
30 | zz = [[1], [2], [3]]
   |
note: This is an unsafe fix and may change runtime behavior
```

Rebuilding one-element tuples differs from directly constructing a collection from the original
iterable.

```py
zz = [[1], [2], [3]]
[(i,) for (i,) in zz]  # != list(zz)
{(i,) for (i,) in zz}  # != set(zz)
```
