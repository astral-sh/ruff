# `unnecessary-generator-list` (`C400`)

```toml
target-version = "py315"
lint.select = ["C400"]
```

## Generators passed to list

A generator that transforms its elements can be rewritten as a list comprehension.

```py
# snapshot: unnecessary-generator-list
even_nums = list(2 * x for x in range(3))
```

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
 --> src/mdtest_snippet.py:2:13
  |
2 | even_nums = list(2 * x for x in range(3))
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a list comprehension
  |
1 | # snapshot: unnecessary-generator-list
  - even_nums = list(2 * x for x in range(3))
2 + even_nums = [2 * x for x in range(3)]
3 | # snapshot: unnecessary-generator-list
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-list
odd_nums = list(
    2 * x + 1 for x in range(3)
)
```

<!-- fmt:on -->

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
 --> src/mdtest_snippet.py:4:12
  |
4 |   odd_nums = list(
  |  ____________^
5 | |     2 * x + 1 for x in range(3)
6 | | )
  | |_^
help: Rewrite as a list comprehension
  |
3 | # snapshot: unnecessary-generator-list
  - odd_nums = list(
4 + odd_nums = [
5 |     2 * x + 1 for x in range(3)
  - )
6 + ]
7 | # snapshot: unnecessary-generator-list
  |
note: This is an unsafe fix and may change runtime behavior
```

An identity generator can instead be replaced with a direct `list` call on the iterable.

```py
# snapshot: unnecessary-generator-list
x = list(x for x in range(3))
```

```snapshot
error[C400]: Unnecessary generator (rewrite using `list()`)
 --> src/mdtest_snippet.py:8:5
  |
8 | x = list(x for x in range(3))
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `list()`
  |
7 | # snapshot: unnecessary-generator-list
  - x = list(x for x in range(3))
8 + x = list(range(3))
9 | # snapshot: unnecessary-generator-list
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-list
x = list(
    x for x in range(3)
)
```

<!-- fmt:on -->

```snapshot
error[C400]: Unnecessary generator (rewrite using `list()`)
  --> src/mdtest_snippet.py:10:5
   |
10 |   x = list(
   |  _____^
11 | |     x for x in range(3)
12 | | )
   | |_^
help: Rewrite using `list()`
   |
9  | # snapshot: unnecessary-generator-list
   - x = list(
   -     x for x in range(3)
   - )
10 + x = list(range(3))
11 | # snapshot: unnecessary-generator-list
   |
note: This is an unsafe fix and may change runtime behavior
```

Extra parentheses around the generator are removed.

```py
# snapshot: unnecessary-generator-list
list((2 * x for x in range(3)))
```

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
  --> src/mdtest_snippet.py:14:1
   |
14 | list((2 * x for x in range(3)))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a list comprehension
   |
13 | # snapshot: unnecessary-generator-list
   - list((2 * x for x in range(3)))
14 + [2 * x for x in range(3)]
15 | # snapshot: unnecessary-generator-list
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-list
list(((2 * x for x in range(3))))
```

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
  --> src/mdtest_snippet.py:16:1
   |
16 | list(((2 * x for x in range(3))))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a list comprehension
   |
15 | # snapshot: unnecessary-generator-list
   - list(((2 * x for x in range(3))))
16 + [2 * x for x in range(3)]
17 | # snapshot: unnecessary-generator-list
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-list
list((((2 * x for x in range(3)))))
```

<!-- fmt:on -->

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
  --> src/mdtest_snippet.py:18:1
   |
18 | list((((2 * x for x in range(3)))))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a list comprehension
   |
17 | # snapshot: unnecessary-generator-list
   - list((((2 * x for x in range(3)))))
18 + [2 * x for x in range(3)]
19 | # snapshot: unnecessary-generator-list
   |
note: This is an unsafe fix and may change runtime behavior
```

Trailing commas and comments around the generator receive an unsafe rewrite.

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-list
list((0 for _ in []),)
```

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
  --> src/mdtest_snippet.py:20:1
   |
20 | list((0 for _ in []),)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a list comprehension
   |
19 | # snapshot: unnecessary-generator-list
   - list((0 for _ in []),)
20 + [0 for _ in []]
21 | # snapshot: unnecessary-generator-list
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-list
list(
     (0 for _ in [])
     # some comments
     ,
     # some more
 )
```

<!-- fmt:on -->

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
  --> src/mdtest_snippet.py:22:1
   |
22 | / list(
23 | |      (0 for _ in [])
24 | |      # some comments
25 | |      ,
26 | |      # some more
27 | |  )
   | |__^
help: Rewrite as a list comprehension
   |
21 | # snapshot: unnecessary-generator-list
   - list(
   -      (0 for _ in [])
22 + [
23 +      0 for _ in []
24 |      # some comments
   -      ,
   -      # some more
   -  )
25 +      ]
26 | def list(*args, **kwargs):
   |
note: This is an unsafe fix and may change runtime behavior
```

A shadowed `list` name does not refer to the builtin and is accepted.

```py
def list(*args, **kwargs):
    return None


list(2 * x for x in range(3))
list(x for x in range(3))
```

## Unpacking generators

Python 3.15 unpacking generators are recognized too.

```py
xs = [[1], [2]]

# snapshot: unnecessary-generator-list
list(*x for x in xs)
```

```snapshot
error[C400]: Unnecessary generator (rewrite as a list comprehension)
 --> src/mdtest_snippet.py:4:1
  |
4 | list(*x for x in xs)
  | ^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a list comprehension
  |
3 | # snapshot: unnecessary-generator-list
  - list(*x for x in xs)
4 + [*x for x in xs]
  |
note: This is an unsafe fix and may change runtime behavior
```
