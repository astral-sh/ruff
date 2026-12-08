# `unnecessary-double-cast-or-process` (`C414`)

```toml
target-version = "py315"
lint.select = ["C414"]
```

## Nested empty collection calls

An unnecessary inner collection or processing call can be removed. The unsafe edits preserve the
outer operation.

```py
# snapshot: unnecessary-double-cast-or-process
set(set())
# snapshot: unnecessary-double-cast-or-process
set(list())
# snapshot: unnecessary-double-cast-or-process
set(tuple())
# snapshot: unnecessary-double-cast-or-process
sorted(reversed())
```

```snapshot
error[C414]: Unnecessary `set()` call within `set()`
 --> src/mdtest_snippet.py:2:1
  |
2 | set(set())
  | ^^^^^^^^^^
help: Remove the inner `set()` call
  |
1 | # snapshot: unnecessary-double-cast-or-process
  - set(set())
2 + set()
3 | # snapshot: unnecessary-double-cast-or-process
  |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `list()` call within `set()`
 --> src/mdtest_snippet.py:4:1
  |
4 | set(list())
  | ^^^^^^^^^^^
help: Remove the inner `list()` call
  |
3 | # snapshot: unnecessary-double-cast-or-process
  - set(list())
4 + set()
5 | # snapshot: unnecessary-double-cast-or-process
  |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `tuple()` call within `set()`
 --> src/mdtest_snippet.py:6:1
  |
6 | set(tuple())
  | ^^^^^^^^^^^^
help: Remove the inner `tuple()` call
  |
5 | # snapshot: unnecessary-double-cast-or-process
  - set(tuple())
6 + set()
7 | # snapshot: unnecessary-double-cast-or-process
  |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `reversed()` call within `sorted()`
 --> src/mdtest_snippet.py:8:1
  |
8 | sorted(reversed())
  | ^^^^^^^^^^^^^^^^^^
help: Remove the inner `reversed()` call
  |
7 | # snapshot: unnecessary-double-cast-or-process
  - sorted(reversed())
8 + sorted()
  |
note: This is an unsafe fix and may change runtime behavior
```

## Nested conversions and processing

A nested `list` or `tuple` conversion can discard its inner conversion.

```py
x = [1, 2, 3]
# snapshot: unnecessary-double-cast-or-process
list(list(x))
# snapshot: unnecessary-double-cast-or-process
list(tuple(x))
# snapshot: unnecessary-double-cast-or-process
tuple(list(x))
# snapshot: unnecessary-double-cast-or-process
tuple(tuple(x))
```

```snapshot
error[C414]: Unnecessary `list()` call within `list()`
 --> src/mdtest_snippet.py:3:1
  |
3 | list(list(x))
  | ^^^^^^^^^^^^^
help: Remove the inner `list()` call
  |
2 | # snapshot: unnecessary-double-cast-or-process
  - list(list(x))
3 + list(x)
4 | # snapshot: unnecessary-double-cast-or-process
  |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `tuple()` call within `list()`
 --> src/mdtest_snippet.py:5:1
  |
5 | list(tuple(x))
  | ^^^^^^^^^^^^^^
help: Remove the inner `tuple()` call
  |
4 | # snapshot: unnecessary-double-cast-or-process
  - list(tuple(x))
5 + list(x)
6 | # snapshot: unnecessary-double-cast-or-process
  |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `list()` call within `tuple()`
 --> src/mdtest_snippet.py:7:1
  |
7 | tuple(list(x))
  | ^^^^^^^^^^^^^^
help: Remove the inner `list()` call
  |
6 | # snapshot: unnecessary-double-cast-or-process
  - tuple(list(x))
7 + tuple(x)
8 | # snapshot: unnecessary-double-cast-or-process
  |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `tuple()` call within `tuple()`
 --> src/mdtest_snippet.py:9:1
  |
9 | tuple(tuple(x))
  | ^^^^^^^^^^^^^^^
help: Remove the inner `tuple()` call
   |
8  | # snapshot: unnecessary-double-cast-or-process
   - tuple(tuple(x))
9  + tuple(x)
10 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior
```

The same applies to nested conversions and sorting inside `set`.

```py
# snapshot: unnecessary-double-cast-or-process
set(set(x))
# snapshot: unnecessary-double-cast-or-process
set(list(x))
# snapshot: unnecessary-double-cast-or-process
set(tuple(x))
# snapshot: unnecessary-double-cast-or-process
set(sorted(x))
# snapshot: unnecessary-double-cast-or-process
set(sorted(x, key=lambda y: y))
```

```snapshot
error[C414]: Unnecessary `set()` call within `set()`
  --> src/mdtest_snippet.py:11:1
   |
11 | set(set(x))
   | ^^^^^^^^^^^
help: Remove the inner `set()` call
   |
10 | # snapshot: unnecessary-double-cast-or-process
   - set(set(x))
11 + set(x)
12 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `list()` call within `set()`
  --> src/mdtest_snippet.py:13:1
   |
13 | set(list(x))
   | ^^^^^^^^^^^^
help: Remove the inner `list()` call
   |
12 | # snapshot: unnecessary-double-cast-or-process
   - set(list(x))
13 + set(x)
14 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `tuple()` call within `set()`
  --> src/mdtest_snippet.py:15:1
   |
15 | set(tuple(x))
   | ^^^^^^^^^^^^^
help: Remove the inner `tuple()` call
   |
14 | # snapshot: unnecessary-double-cast-or-process
   - set(tuple(x))
15 + set(x)
16 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `sorted()` call within `set()`
  --> src/mdtest_snippet.py:17:1
   |
17 | set(sorted(x))
   | ^^^^^^^^^^^^^^
help: Remove the inner `sorted()` call
   |
16 | # snapshot: unnecessary-double-cast-or-process
   - set(sorted(x))
17 + set(x)
18 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `sorted()` call within `set()`
  --> src/mdtest_snippet.py:19:1
   |
19 | set(sorted(x, key=lambda y: y))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove the inner `sorted()` call
   |
18 | # snapshot: unnecessary-double-cast-or-process
   - set(sorted(x, key=lambda y: y))
19 + set(x)
20 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior
```

A reversed input or a nested conversion inside `sorted` is also reported.

```py
# snapshot: unnecessary-double-cast-or-process
set(reversed(x))
# snapshot: unnecessary-double-cast-or-process
sorted(list(x))
# snapshot: unnecessary-double-cast-or-process
sorted(tuple(x))
# snapshot: unnecessary-double-cast-or-process
sorted(sorted(x))
```

```snapshot
error[C414]: Unnecessary `reversed()` call within `set()`
  --> src/mdtest_snippet.py:21:1
   |
21 | set(reversed(x))
   | ^^^^^^^^^^^^^^^^
help: Remove the inner `reversed()` call
   |
20 | # snapshot: unnecessary-double-cast-or-process
   - set(reversed(x))
21 + set(x)
22 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `list()` call within `sorted()`
  --> src/mdtest_snippet.py:23:1
   |
23 | sorted(list(x))
   | ^^^^^^^^^^^^^^^
help: Remove the inner `list()` call
   |
22 | # snapshot: unnecessary-double-cast-or-process
   - sorted(list(x))
23 + sorted(x)
24 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `tuple()` call within `sorted()`
  --> src/mdtest_snippet.py:25:1
   |
25 | sorted(tuple(x))
   | ^^^^^^^^^^^^^^^^
help: Remove the inner `tuple()` call
   |
24 | # snapshot: unnecessary-double-cast-or-process
   - sorted(tuple(x))
25 + sorted(x)
26 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `sorted()` call within `sorted()`
  --> src/mdtest_snippet.py:27:1
   |
27 | sorted(sorted(x))
   | ^^^^^^^^^^^^^^^^^
help: Remove the inner `sorted()` call
   |
26 | # snapshot: unnecessary-double-cast-or-process
   - sorted(sorted(x))
27 + sorted(x)
28 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior
```

Nested sorts with matching options and redundant conversions inside an outer sort are reported.

```py
# snapshot: unnecessary-double-cast-or-process
sorted(sorted(x, key=foo, reverse=False), reverse=False, key=foo)
# snapshot: unnecessary-double-cast-or-process
sorted(sorted(x, reverse=True), reverse=True)
# snapshot: unnecessary-double-cast-or-process
sorted(reversed(x))
# snapshot: unnecessary-double-cast-or-process
sorted(list(x), key=lambda y: y)
```

```snapshot
error[C414]: Unnecessary `sorted()` call within `sorted()`
  --> src/mdtest_snippet.py:29:1
   |
29 | sorted(sorted(x, key=foo, reverse=False), reverse=False, key=foo)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove the inner `sorted()` call
   |
28 | # snapshot: unnecessary-double-cast-or-process
   - sorted(sorted(x, key=foo, reverse=False), reverse=False, key=foo)
29 + sorted(x, reverse=False, key=foo)
30 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `sorted()` call within `sorted()`
  --> src/mdtest_snippet.py:31:1
   |
31 | sorted(sorted(x, reverse=True), reverse=True)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove the inner `sorted()` call
   |
30 | # snapshot: unnecessary-double-cast-or-process
   - sorted(sorted(x, reverse=True), reverse=True)
31 + sorted(x, reverse=True)
32 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `reversed()` call within `sorted()`
  --> src/mdtest_snippet.py:33:1
   |
33 | sorted(reversed(x))
   | ^^^^^^^^^^^^^^^^^^^
help: Remove the inner `reversed()` call
   |
32 | # snapshot: unnecessary-double-cast-or-process
   - sorted(reversed(x))
33 + sorted(x)
34 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior


error[C414]: Unnecessary `list()` call within `sorted()`
  --> src/mdtest_snippet.py:35:1
   |
35 | sorted(list(x), key=lambda y: y)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove the inner `list()` call
   |
34 | # snapshot: unnecessary-double-cast-or-process
   - sorted(list(x), key=lambda y: y)
35 + sorted(x, key=lambda y: y)
36 | # snapshot: unnecessary-double-cast-or-process
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix preserves an explicitly continued string inside a multiline collection.

<!-- fmt:off -->

```py
# snapshot: unnecessary-double-cast-or-process
tuple(
    list(
        [x, 3, "hell"\
        "o"]
    )
)
```

<!-- fmt:on -->

```snapshot
error[C414]: Unnecessary `list()` call within `tuple()`
  --> src/mdtest_snippet.py:37:1
   |
37 | / tuple(
38 | |     list(
39 | |         [x, 3, "hell"\
40 | |         "o"]
41 | |     )
42 | | )
   | |_^
help: Remove the inner `list()` call
   |
37 | tuple(
   -     list(
   -         [x, 3, "hell"\
38 +     [x, 3, "hell"\
39 |         "o"]
   -     )
40 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

Sorts with conflicting keyword arguments are left unchanged.

```py
# Nested sorts with differing keyword arguments. Not flagged.
sorted(sorted(x, key=lambda y: y))
sorted(sorted(x, key=lambda y: y), key=lambda x: x)
sorted(sorted(x), reverse=True)
sorted(sorted(x, reverse=False), reverse=True)
```

Comments after the inner call are preserved.

```py
# Preserve trailing comments.
# snapshot: unnecessary-double-cast-or-process
xxxxxxxxxxx_xxxxx_xxxxx = sorted(
    list(x_xxxx_xxxxxxxxxxx_xxxxx.xxxx()),
    # xxxxxxxxxxx xxxxx xxxx xxx xx Nxxx, xxx xxxxxx3 xxxxxxxxx xx
    # xx xxxx xxxxxxx xxxx xxx xxxxxxxx Nxxx
    key=lambda xxxxx: xxxxx or "",
)
```

```snapshot
error[C414]: Unnecessary `list()` call within `sorted()`
  --> src/mdtest_snippet.py:50:27
   |
50 |   xxxxxxxxxxx_xxxxx_xxxxx = sorted(
   |  ___________________________^
51 | |     list(x_xxxx_xxxxxxxxxxx_xxxxx.xxxx()),
52 | |     # xxxxxxxxxxx xxxxx xxxx xxx xx Nxxx, xxx xxxxxx3 xxxxxxxxx xx
53 | |     # xx xxxx xxxxxxx xxxx xxx xxxxxxxx Nxxx
54 | |     key=lambda xxxxx: xxxxx or "",
55 | | )
   | |_^
help: Remove the inner `list()` call
   |
50 | xxxxxxxxxxx_xxxxx_xxxxx = sorted(
   -     list(x_xxxx_xxxxxxxxxxx_xxxxx.xxxx()),
51 +     x_xxxx_xxxxxxxxxxx_xxxxx.xxxx(),
52 |     # xxxxxxxxxxx xxxxx xxxx xxx xx Nxxx, xxx xxxxxx3 xxxxxxxxx xx
   |
note: This is an unsafe fix and may change runtime behavior
```

A trailing comment attached to the inner call is also preserved.

```py
# snapshot: unnecessary-double-cast-or-process
xxxxxxxxxxx_xxxxx_xxxxx = sorted(
    list(x_xxxx_xxxxxxxxxxx_xxxxx.xxxx()),  # xxxxxxxxxxx xxxxx xxxx xxx xx Nxxx
    key=lambda xxxxx: xxxxx or "",
)
```

```snapshot
error[C414]: Unnecessary `list()` call within `sorted()`
  --> src/mdtest_snippet.py:57:27
   |
57 |   xxxxxxxxxxx_xxxxx_xxxxx = sorted(
   |  ___________________________^
58 | |     list(x_xxxx_xxxxxxxxxxx_xxxxx.xxxx()),  # xxxxxxxxxxx xxxxx xxxx xxx xx Nxxx
59 | |     key=lambda xxxxx: xxxxx or "",
60 | | )
   | |_^
help: Remove the inner `list()` call
   |
57 | xxxxxxxxxxx_xxxxx_xxxxx = sorted(
   -     list(x_xxxx_xxxxxxxxxxx_xxxxx.xxxx()),  # xxxxxxxxxxx xxxxx xxxx xxx xx Nxxx
58 +     x_xxxx_xxxxxxxxxxx_xxxxx.xxxx(),  # xxxxxxxxxxx xxxxx xxxx xxx xx Nxxx
59 |     key=lambda xxxxx: xxxxx or "",
   |
note: This is an unsafe fix and may change runtime behavior
```
