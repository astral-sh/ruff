# `unnecessary-enumerate` (`FURB148`)

```toml
target-version = "py315"
lint.select = ["FURB148"]
lint.preview = true
```

## Unused enumerate components

When an `enumerate` loop discards either the index or value, Ruff reports the unnecessary component. The replacement depends on the iterable and start value; unsupported cases have no fix.

```py
books = ["Dune", "Foundation", "Neuromancer"]
books_and_authors = {
    "Dune": "Frank Herbert",
    "Foundation": "Isaac Asimov",
    "Neuromancer": "William Gibson",
}
books_set = {"Dune", "Foundation", "Neuromancer"}
books_tuple = ("Dune", "Foundation", "Neuromancer")
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:10:17
   |
10 | for index, _ in enumerate(books):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
   |
9  | # snapshot: unnecessary-enumerate
   - for index, _ in enumerate(books):
10 + for index in range(len(books)):
11 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books, start=0):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:13:17
   |
13 | for index, _ in enumerate(books, start=0):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
   |
12 | # snapshot: unnecessary-enumerate
   - for index, _ in enumerate(books, start=0):
13 + for index in range(len(books)):
14 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books, 0):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:16:17
   |
16 | for index, _ in enumerate(books, 0):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
   |
15 | # snapshot: unnecessary-enumerate
   - for index, _ in enumerate(books, 0):
16 + for index in range(len(books)):
17 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books, start=1):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:19:17
   |
19 | for index, _ in enumerate(books, start=1):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books, 1):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:22:17
   |
22 | for index, _ in enumerate(books, 1):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books, start=x):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:25:17
   |
25 | for index, _ in enumerate(books, start=x):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books, x):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:28:17
   |
28 | for index, _ in enumerate(books, x):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:31:16
   |
31 | for _, book in enumerate(books):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
30 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books):
31 + for book in books:
32 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books, start=0):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:34:16
   |
34 | for _, book in enumerate(books, start=0):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
33 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books, start=0):
34 + for book in books:
35 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books, 0):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:37:16
   |
37 | for _, book in enumerate(books, 0):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
36 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books, 0):
37 + for book in books:
38 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books, start=1):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:40:16
   |
40 | for _, book in enumerate(books, start=1):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
39 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books, start=1):
40 + for book in books:
41 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books, 1):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:43:16
   |
43 | for _, book in enumerate(books, 1):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
42 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books, 1):
43 + for book in books:
44 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books, start=x):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:46:16
   |
46 | for _, book in enumerate(books, start=x):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
45 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books, start=x):
46 + for book in books:
47 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books, x):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:49:16
   |
49 | for _, book in enumerate(books, x):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
48 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books, x):
49 + for book in books:
50 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for index, (_, _) in enumerate(books):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:52:22
   |
52 | for index, (_, _) in enumerate(books):
   |                      ^^^^^^^^^
help: Replace with `range(len(...))`
   |
51 | # snapshot: unnecessary-enumerate
   - for index, (_, _) in enumerate(books):
52 + for index in range(len(books)):
53 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for (_, _), book in enumerate(books):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:55:21
   |
55 | for (_, _), book in enumerate(books):
   |                     ^^^^^^^^^
help: Remove `enumerate`
   |
54 | # snapshot: unnecessary-enumerate
   - for (_, _), book in enumerate(books):
55 + for book in books:
56 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-enumerate
for(index, _)in enumerate(books):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:58:17
   |
58 | for(index, _)in enumerate(books):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
   |
57 | # snapshot: unnecessary-enumerate
   - for(index, _)in enumerate(books):
58 + for index in range(len(books)):
59 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-enumerate
for(index), _ in enumerate(books):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:61:18
   |
61 | for(index), _ in enumerate(books):
   |                  ^^^^^^^^^
help: Replace with `range(len(...))`
   |
60 | # snapshot: unnecessary-enumerate
   - for(index), _ in enumerate(books):
61 + for index in range(len(books)):
62 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books_and_authors):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:64:17
   |
64 | for index, _ in enumerate(books_and_authors):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
   |
63 | # snapshot: unnecessary-enumerate
   - for index, _ in enumerate(books_and_authors):
64 + for index in range(len(books_and_authors)):
65 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books_and_authors):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:67:16
   |
67 | for _, book in enumerate(books_and_authors):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
66 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books_and_authors):
67 + for book in books_and_authors:
68 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books_set):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:70:17
   |
70 | for index, _ in enumerate(books_set):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
   |
69 | # snapshot: unnecessary-enumerate
   - for index, _ in enumerate(books_set):
70 + for index in range(len(books_set)):
71 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books_set):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:73:16
   |
73 | for _, book in enumerate(books_set):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
72 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books_set):
73 + for book in books_set:
74 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for index, _ in enumerate(books_tuple):
    print(index)
```

```snapshot
error[FURB148]: `enumerate` value is unused, use `for x in range(len(y))` instead
  --> src/mdtest_snippet.py:76:17
   |
76 | for index, _ in enumerate(books_tuple):
   |                 ^^^^^^^^^
help: Replace with `range(len(...))`
   |
75 | # snapshot: unnecessary-enumerate
   - for index, _ in enumerate(books_tuple):
76 + for index in range(len(books_tuple)):
77 |     print(index)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-enumerate
for _, book in enumerate(books_tuple):
    print(book)
```

```snapshot
error[FURB148]: `enumerate` index is unused, use `for x in y` instead
  --> src/mdtest_snippet.py:79:16
   |
79 | for _, book in enumerate(books_tuple):
   |                ^^^^^^^^^
help: Remove `enumerate`
   |
78 | # snapshot: unnecessary-enumerate
   - for _, book in enumerate(books_tuple):
79 + for book in books_tuple:
80 |     print(book)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# OK
for index, book in enumerate(books):
    print(index, book)
for index in range(len(books)):
    print(index)
for book in books:
    print(book)
# Generators don't support the len() function.
# https://github.com/astral-sh/ruff/issues/7656
a = (b for b in range(1, 100))
for i, _ in enumerate(a):
    print(i)
```
