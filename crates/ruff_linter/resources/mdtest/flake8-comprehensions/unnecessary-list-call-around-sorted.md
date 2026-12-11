# `unnecessary-list-call-around-sorted` (`C413`)

## Calls around `sorted` in stable mode

```toml
target-version = "py315"
lint.select = ["C413"]
lint.preview = false
```

Wrapping `sorted` in `list` is redundant and has a safe fix. Wrapping it in `reversed` is replaced
unsafely by adjusting the reverse argument.

```py
x = [2, 3, 1]
list(x)
# snapshot: unnecessary-list-call-around-sorted
list(sorted(x))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, key=lambda e: e))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=True))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, key=lambda e: e, reverse=True))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=True, key=lambda e: e))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=False))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=x))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=not x))
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:4:1
  |
4 | list(sorted(x))
  | ^^^^^^^^^^^^^^^
help: Remove unnecessary `list()` call
  |
3 | # snapshot: unnecessary-list-call-around-sorted
  - list(sorted(x))
4 + sorted(x)
5 | # snapshot: unnecessary-list-call-around-sorted
  |


error[C413]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:6:1
  |
6 | reversed(sorted(x))
  | ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
  |
5 | # snapshot: unnecessary-list-call-around-sorted
  - reversed(sorted(x))
6 + sorted(x, reverse=True)
7 | # snapshot: unnecessary-list-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:8:1
  |
8 | reversed(sorted(x, key=lambda e: e))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
  |
7 | # snapshot: unnecessary-list-call-around-sorted
  - reversed(sorted(x, key=lambda e: e))
8 + sorted(x, key=lambda e: e, reverse=True)
9 | # snapshot: unnecessary-list-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:10:1
   |
10 | reversed(sorted(x, reverse=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
9  | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=True))
10 + sorted(x, reverse=False)
11 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:12:1
   |
12 | reversed(sorted(x, key=lambda e: e, reverse=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
11 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, key=lambda e: e, reverse=True))
12 + sorted(x, key=lambda e: e, reverse=False)
13 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:14:1
   |
14 | reversed(sorted(x, reverse=True, key=lambda e: e))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
13 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=True, key=lambda e: e))
14 + sorted(x, reverse=False, key=lambda e: e)
15 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:16:1
   |
16 | reversed(sorted(x, reverse=False))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
15 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=False))
16 + sorted(x, reverse=True)
17 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:18:1
   |
18 | reversed(sorted(x, reverse=x))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
17 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=x))
18 + sorted(x, reverse=not x)
19 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:20:1
   |
20 | reversed(sorted(x, reverse=not x))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
19 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=not x))
20 + sorted(x, reverse=x)
21 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

Generator arguments remain syntactically valid after rewriting.

```py
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(i for i in range(42)))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted((i for i in range(42)), reverse=True))
```

```snapshot
error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:22:1
   |
22 | reversed(sorted(i for i in range(42)))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
21 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(i for i in range(42)))
22 + sorted((i for i in range(42)), reverse=True)
23 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:24:1
   |
24 | reversed(sorted((i for i in range(42)), reverse=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
23 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted((i for i in range(42)), reverse=True))
24 + sorted((i for i in range(42)), reverse=False)
25 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

Compound reverse expressions are preserved with parentheses as needed.

```py
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted([1, 2, 3], reverse=False or True))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted([1, 2, 3], reverse=(False or True)))
```

```snapshot
error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:26:1
   |
26 | reversed(sorted([1, 2, 3], reverse=False or True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
25 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted([1, 2, 3], reverse=False or True))
26 + sorted([1, 2, 3], reverse=not (False or True))
27 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior


error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:28:1
   |
28 | reversed(sorted([1, 2, 3], reverse=(False or True)))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
27 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted([1, 2, 3], reverse=(False or True)))
28 + sorted([1, 2, 3], reverse=not (False or True))
29 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

A line break between the function name and its call requires parentheses in the replacement.

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted
(""))
```

```snapshot
error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:30:1
   |
30 | / reversed(sorted
31 | | (""))
   | |_____^
help: Remove unnecessary `reversed()` call
   |
29 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted
   - (""))
30 + (sorted
31 + ("", reverse=True))
32 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-call-around-sorted
list(sorted
    (""))
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
  --> src/mdtest_snippet.py:33:1
   |
33 | / list(sorted
34 | |     (""))
   | |_________^
help: Remove unnecessary `list()` call
   |
32 | # snapshot: unnecessary-list-call-around-sorted
   - list(sorted
33 + (sorted
34 |     (""))
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-call-around-sorted
list(sorted
("xy"))
```

<!-- fmt:on -->

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
  --> src/mdtest_snippet.py:36:1
   |
36 | / list(sorted
37 | | ("xy"))
   | |_______^
help: Remove unnecessary `list()` call
   |
35 | # snapshot: unnecessary-list-call-around-sorted
   - list(sorted
36 + (sorted
37 | ("xy"))
   |
```

## Calls around `sorted` in preview

```toml
lint.preview = true
lint.select = ["C413", "unnecessary-reversed-call-around-sorted"]
```

In preview, `C413` only reports `list()` calls. The separate rule for `reversed()` calls
still offers the same unsafe fix.

```py
list(sorted(xs))  # error: [unnecessary-list-call-around-sorted]
reversed(sorted(xs, reverse=True))  # snapshot: unnecessary-reversed-call-around-sorted
```

```snapshot
error[unnecessary-reversed-call-around-sorted]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:2:1
  |
2 | reversed(sorted(xs, reverse=True))  # snapshot: unnecessary-reversed-call-around-sorted
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
  |
1 | list(sorted(xs))  # error: [unnecessary-list-call-around-sorted]
  - reversed(sorted(xs, reverse=True))  # snapshot: unnecessary-reversed-call-around-sorted
2 + sorted(xs, reverse=False)  # snapshot: unnecessary-reversed-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior
```
