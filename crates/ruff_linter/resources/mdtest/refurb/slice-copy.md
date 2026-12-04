# `slice-copy` (`FURB145`)

```toml
target-version = "py315"
lint.select = ["FURB145"]
lint.preview = true
```

## Full slice copies

A full slice of a known list can use `copy`. Partial and stepped slices are accepted.

```py
l = [1, 2, 3, 4, 5]
```

```py
# snapshot: slice-copy
a = l[:]
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
 --> src/mdtest_snippet.py:3:5
  |
3 | a = l[:]
  |     ^^^^
help: Replace with `copy()`
  |
2 | # snapshot: slice-copy
  - a = l[:]
3 + a = l.copy()
4 | # snapshot: slice-copy
  |
```

```py
# snapshot: slice-copy
b, c = 1, l[:]
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
 --> src/mdtest_snippet.py:5:11
  |
5 | b, c = 1, l[:]
  |           ^^^^
help: Replace with `copy()`
  |
4 | # snapshot: slice-copy
  - b, c = 1, l[:]
5 + b, c = 1, l.copy()
6 | # snapshot: slice-copy
  |
```

```py
# snapshot: slice-copy
d, e = l[:], 1
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
 --> src/mdtest_snippet.py:7:8
  |
7 | d, e = l[:], 1
  |        ^^^^
help: Replace with `copy()`
  |
6 | # snapshot: slice-copy
  - d, e = l[:], 1
7 + d, e = l.copy(), 1
8 | # snapshot: slice-copy
  |
```

```py
# snapshot: slice-copy
m = l[::]
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
 --> src/mdtest_snippet.py:9:5
  |
9 | m = l[::]
  |     ^^^^^
help: Replace with `copy()`
   |
8  | # snapshot: slice-copy
   - m = l[::]
9  + m = l.copy()
10 | # snapshot: slice-copy
   |
```

```py
# snapshot: slice-copy
l[:]
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
  --> src/mdtest_snippet.py:11:1
   |
11 | l[:]
   | ^^^^
help: Replace with `copy()`
   |
10 | # snapshot: slice-copy
   - l[:]
11 + l.copy()
12 | # snapshot: slice-copy
   |
```

```py
# snapshot: slice-copy
print(l[:])
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
  --> src/mdtest_snippet.py:13:7
   |
13 | print(l[:])
   |       ^^^^
help: Replace with `copy()`
   |
12 | # snapshot: slice-copy
   - print(l[:])
13 + print(l.copy())
14 | # False negatives.
   |
```

```py
# False negatives.
aa = a[:]  # Type inference.
# OK.
t = (1, 2, 3, 4, 5)
f = t[:]  # t.copy() is not supported.
g = l[1:3]
h = l[1:]
i = l[:3]
j = l[1:3:2]
k = l[::2]
```

```py
# snapshot: slice-copy
b = l[
    # text
    :
]
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
  --> src/mdtest_snippet.py:25:5
   |
25 |   b = l[
   |  _____^
26 | |     # text
27 | |     :
28 | | ]
   | |_^
help: Replace with `copy()`
   |
24 | # snapshot: slice-copy
   - b = l[
   -     # text
   -     :
   - ]
25 + b = l.copy()
   |
note: This is an unsafe fix and may change runtime behavior
```
