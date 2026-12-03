# `unnecessary-iterable-allocation-for-first-element` (`RUF015`)

```toml
target-version = "py315"
lint.select = ["RUF015"]
```

## Extracting the first element

Materializing an iterable only to index its first element is reported. Ruff offers an unsafe
`next` replacement.

```py
x = range(10)

# snapshot: unnecessary-iterable-allocation-for-first-element
list(x)[0]
```

```snapshot
error[RUF015]: Prefer `next(iter(x))` over single element slice
 --> src/mdtest_snippet.py:4:1
  |
4 | list(x)[0]
  | ^^^^^^^^^^
help: Replace with `next(iter(x))`
  |
3 | # snapshot: unnecessary-iterable-allocation-for-first-element
  - list(x)[0]
4 + next(iter(x))
5 | # snapshot: unnecessary-iterable-allocation-for-first-element
  |
note: This is an unsafe fix and may change runtime behavior
```

The same operation on a tuple, generator expression, or list comprehension is checked.

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
tuple(x)[0]
# snapshot: unnecessary-iterable-allocation-for-first-element
list(i for i in x)[0]
# snapshot: unnecessary-iterable-allocation-for-first-element
[i for i in x][0]
```

```snapshot
error[RUF015]: Prefer `next(iter(x))` over single element slice
 --> src/mdtest_snippet.py:6:1
  |
6 | tuple(x)[0]
  | ^^^^^^^^^^^
help: Replace with `next(iter(x))`
  |
5 | # snapshot: unnecessary-iterable-allocation-for-first-element
  - tuple(x)[0]
6 + next(iter(x))
7 | # snapshot: unnecessary-iterable-allocation-for-first-element
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x))` over single element slice
 --> src/mdtest_snippet.py:8:1
  |
8 | list(i for i in x)[0]
  | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next(iter(x))`
  |
7 | # snapshot: unnecessary-iterable-allocation-for-first-element
  - list(i for i in x)[0]
8 + next(iter(x))
9 | # snapshot: unnecessary-iterable-allocation-for-first-element
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x))` over single element slice
  --> src/mdtest_snippet.py:10:1
   |
10 | [i for i in x][0]
   | ^^^^^^^^^^^^^^^^^
help: Replace with `next(iter(x))`
   |
9  | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [i for i in x][0]
10 + next(iter(x))
11 | list(x)
   |
note: This is an unsafe fix and may change runtime behavior
```

Other indexes, slices, and allocations without first-element extraction are accepted.

```py
list(x)
list(x)[1]
list(x)[-1]
list(x)[1:]
list(x)[:3:2]
list(x)[::2]
list(x)[::]
[i for i in x]
[i for i in x][1]
[i for i in x][-1]
[i for i in x][:1]
[i for i in x][:1:1]
[i for i in x][:1:2]
[i for i in x][1:]
[i for i in x][:3:2]
[i for i in x][::2]
[i for i in x][::]
```

Comprehensions that transform or filter elements become generator expressions.

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
[i + 1 for i in x][0]
# snapshot: unnecessary-iterable-allocation-for-first-element
[i for i in x if i > 5][0]
# snapshot: unnecessary-iterable-allocation-for-first-element
[(i, i + 1) for i in x][0]
```

```snapshot
error[RUF015]: Prefer `next(i + 1 for i in x)` over single element slice
  --> src/mdtest_snippet.py:29:1
   |
29 | [i + 1 for i in x][0]
   | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next(i + 1 for i in x)`
   |
28 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [i + 1 for i in x][0]
29 + next(i + 1 for i in x)
30 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(i for i in x if i > 5)` over single element slice
  --> src/mdtest_snippet.py:31:1
   |
31 | [i for i in x if i > 5][0]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next(i for i in x if i > 5)`
   |
30 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [i for i in x if i > 5][0]
31 + next(i for i in x if i > 5)
32 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next((i, i + 1) for i in x)` over single element slice
  --> src/mdtest_snippet.py:33:1
   |
33 | [(i, i + 1) for i in x][0]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next((i, i + 1) for i in x)`
   |
32 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [(i, i + 1) for i in x][0]
33 + next((i, i + 1) for i in x)
34 | y = range(10)
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiple generators are preserved.

```py
y = range(10)
# snapshot: unnecessary-iterable-allocation-for-first-element
[i + j for i in x for j in y][0]
```

```snapshot
error[RUF015]: Prefer `next(i + j for i in x for j in y)` over single element slice
  --> src/mdtest_snippet.py:36:1
   |
36 | [i + j for i in x for j in y][0]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next(i + j for i in x for j in y)`
   |
35 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [i + j for i in x for j in y][0]
36 + next(i + j for i in x for j in y)
37 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior
```

Calls, attributes, and subscript operands are wrapped in `iter`.

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
list(range(10))[0]
# snapshot: unnecessary-iterable-allocation-for-first-element
list(x.y)[0]
# snapshot: unnecessary-iterable-allocation-for-first-element
list(x["y"])[0]
```

```snapshot
error[RUF015]: Prefer `next(iter(range(10)))` over single element slice
  --> src/mdtest_snippet.py:38:1
   |
38 | list(range(10))[0]
   | ^^^^^^^^^^^^^^^^^^
help: Replace with `next(iter(range(10)))`
   |
37 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - list(range(10))[0]
38 + next(iter(range(10)))
39 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x.y))` over single element slice
  --> src/mdtest_snippet.py:40:1
   |
40 | list(x.y)[0]
   | ^^^^^^^^^^^^
help: Replace with `next(iter(x.y))`
   |
39 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - list(x.y)[0]
40 + next(iter(x.y))
41 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x["y"]))` over single element slice
  --> src/mdtest_snippet.py:42:1
   |
42 | list(x["y"])[0]
   | ^^^^^^^^^^^^^^^
help: Replace with `next(iter(x["y"]))`
   |
41 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - list(x["y"])[0]
42 + next(iter(x["y"]))
43 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior
```

A list containing a single starred iterable is recognized too.

<!-- fmt:off -->

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
[*range(10)][0]
# snapshot: unnecessary-iterable-allocation-for-first-element
[*x["y"]][0]
# error: 1 [unnecessary-iterable-allocation-for-first-element] "Prefer `next(iter(x.y))` over single element slice"
[*x.y][0]
# snapshot: unnecessary-iterable-allocation-for-first-element
[* x.y][0]
```

```snapshot
error[RUF015]: Prefer `next(iter(range(10)))` over single element slice
  --> src/mdtest_snippet.py:44:1
   |
44 | [*range(10)][0]
   | ^^^^^^^^^^^^^^^
help: Replace with `next(iter(range(10)))`
   |
43 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [*range(10)][0]
44 + next(iter(range(10)))
45 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x["y"]))` over single element slice
  --> src/mdtest_snippet.py:46:1
   |
46 | [*x["y"]][0]
   | ^^^^^^^^^^^^
help: Replace with `next(iter(x["y"]))`
   |
45 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [*x["y"]][0]
46 + next(iter(x["y"]))
47 | # error: 1 [unnecessary-iterable-allocation-for-first-element] "Prefer `next(iter(x.y))` over single element slice"
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x.y))` over single element slice
  --> src/mdtest_snippet.py:50:1
   |
50 | [* x.y][0]
   | ^^^^^^^^^^
help: Replace with `next(iter(x.y))`
   |
49 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [* x.y][0]
50 + next(iter(x.y))
51 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The list may span multiple lines.

<!-- fmt:off -->

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
[
    *x.y
][0]
```

```snapshot
error[RUF015]: Prefer `next(iter(x.y))` over single element slice
  --> src/mdtest_snippet.py:52:1
   |
52 | / [
53 | |     *x.y
54 | | ][0]
   | |____^
help: Replace with `next(iter(x.y))`
   |
51 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [
   -     *x.y
   - ][0]
52 + next(iter(x.y))
53 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A multiline comprehension is rewritten as a generator expression.

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
revision_heads_map_ast = [
    a
    for a in revision_heads_map_ast_obj.body
    if isinstance(a, ast.Assign) and a.targets[0].id == "REVISION_HEADS_MAP"
][0]
```

```snapshot
error[RUF015]: Prefer `next(...)` over single element slice
  --> src/mdtest_snippet.py:56:26
   |
56 |   revision_heads_map_ast = [
   |  __________________________^
57 | |     a
58 | |     for a in revision_heads_map_ast_obj.body
59 | |     if isinstance(a, ast.Assign) and a.targets[0].id == "REVISION_HEADS_MAP"
60 | | ][0]
   | |____^
help: Replace with `next(...)`
   |
55 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - revision_heads_map_ast = [
56 + revision_heads_map_ast = next(
57 |     a
58 |     for a in revision_heads_map_ast_obj.body
59 |     if isinstance(a, ast.Assign) and a.targets[0].id == "REVISION_HEADS_MAP"
   - ][0]
60 + )
61 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior
```

A known `zip` iterator can be passed directly to `next`.

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
list(zip(x, y))[0]
# snapshot: unnecessary-iterable-allocation-for-first-element
[*zip(x, y)][0]
```

```snapshot
error[RUF015]: Prefer `next(zip(x, y))` over single element slice
  --> src/mdtest_snippet.py:62:1
   |
62 | list(zip(x, y))[0]
   | ^^^^^^^^^^^^^^^^^^
help: Replace with `next(zip(x, y))`
   |
61 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - list(zip(x, y))[0]
62 + next(zip(x, y))
63 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(zip(x, y))` over single element slice
  --> src/mdtest_snippet.py:64:1
   |
64 | [*zip(x, y)][0]
   | ^^^^^^^^^^^^^^^
help: Replace with `next(zip(x, y))`
   |
63 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [*zip(x, y)][0]
64 + next(zip(x, y))
65 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior
```

Calling `pop(0)` on a newly allocated collection is checked in the same way.

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
list(x).pop(0)
# snapshot: unnecessary-iterable-allocation-for-first-element
[i for i in x].pop(0)
# snapshot: unnecessary-iterable-allocation-for-first-element
list(i for i in x).pop(0)
```

```snapshot
error[RUF015]: Prefer `next(iter(x))` over single element slice
  --> src/mdtest_snippet.py:66:1
   |
66 | list(x).pop(0)
   | ^^^^^^^^^^^^^^
help: Replace with `next(iter(x))`
   |
65 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - list(x).pop(0)
66 + next(iter(x))
67 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x))` over single element slice
  --> src/mdtest_snippet.py:68:1
   |
68 | [i for i in x].pop(0)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next(iter(x))`
   |
67 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - [i for i in x].pop(0)
68 + next(iter(x))
69 | # snapshot: unnecessary-iterable-allocation-for-first-element
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF015]: Prefer `next(iter(x))` over single element slice
  --> src/mdtest_snippet.py:70:1
   |
70 | list(i for i in x).pop(0)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next(iter(x))`
   |
69 | # snapshot: unnecessary-iterable-allocation-for-first-element
   - list(i for i in x).pop(0)
70 + next(iter(x))
71 | list(x).pop(1)
   |
note: This is an unsafe fix and may change runtime behavior
```

Other methods or indexes are accepted. A shadowed `zip` is treated as an arbitrary iterable.

```py
list(x).pop(1)
list(x).remove(0)
list(x).remove(1)


def test():
    zip = list  # Overwrite the builtin zip
    # snapshot: unnecessary-iterable-allocation-for-first-element
    list(zip(x, y))[0]
```

```snapshot
error[RUF015]: Prefer `next(iter(zip(x, y)))` over single element slice
  --> src/mdtest_snippet.py:79:5
   |
79 |     list(zip(x, y))[0]
   |     ^^^^^^^^^^^^^^^^^^
help: Replace with `next(iter(zip(x, y)))`
   |
78 |     # snapshot: unnecessary-iterable-allocation-for-first-element
   -     list(zip(x, y))[0]
79 +     next(iter(zip(x, y)))
   |
note: This is an unsafe fix and may change runtime behavior
```

## Python 3.15 unpacking comprehensions

Python 3.15 unpacking comprehensions can be passed directly to `next`.

```py
xs = [[1], [2]]

# snapshot: unnecessary-iterable-allocation-for-first-element
[*x for x in xs][0]
```

```snapshot
error[RUF015]: Prefer `next(*x for x in xs)` over single element slice
 --> src/mdtest_snippet.py:4:1
  |
4 | [*x for x in xs][0]
  | ^^^^^^^^^^^^^^^^^^^
help: Replace with `next(*x for x in xs)`
  |
3 | # snapshot: unnecessary-iterable-allocation-for-first-element
  - [*x for x in xs][0]
4 + next(*x for x in xs)
5 | # snapshot: unnecessary-iterable-allocation-for-first-element
  |
note: This is an unsafe fix and may change runtime behavior
```

An unpacking generator inside `list` is handled as well.

```py
# snapshot: unnecessary-iterable-allocation-for-first-element
list(*x for x in xs)[0]
```

```snapshot
error[RUF015]: Prefer `next(*x for x in xs)` over single element slice
 --> src/mdtest_snippet.py:6:1
  |
6 | list(*x for x in xs)[0]
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `next(*x for x in xs)`
  |
5 | # snapshot: unnecessary-iterable-allocation-for-first-element
  - list(*x for x in xs)[0]
6 + next(*x for x in xs)
  |
note: This is an unsafe fix and may change runtime behavior
```
