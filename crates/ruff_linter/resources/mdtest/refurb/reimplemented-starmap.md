# `reimplemented-starmap` (`FURB140`)

```toml
target-version = "py315"
lint.select = ["FURB140"]
lint.preview = true
```

## Starmap replacements

A comprehension that unpacks an iterable into a call can use `itertools.starmap`. The fix preserves the collection kind and handles starred arguments and comments.

```py
def zipped():
    return zip([1, 2, 3], "ABC")
```

```py
# snapshot: reimplemented-starmap
[print(x, y) for x, y in zipped()]
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
 --> src/mdtest_snippet.py:4:1
  |
4 | [print(x, y) for x, y in zipped()]
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
  |
1 + from itertools import starmap
2 | def zipped():
3 |     return zip([1, 2, 3], "ABC")
4 | # snapshot: reimplemented-starmap
  - [print(x, y) for x, y in zipped()]
5 + list(starmap(print, zipped()))
6 | # snapshot: reimplemented-starmap
  |
```

```py
# snapshot: reimplemented-starmap
(print(x, y) for x, y in zipped())
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
 --> src/mdtest_snippet.py:6:1
  |
6 | (print(x, y) for x, y in zipped())
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
  |
1 + from itertools import starmap
2 | def zipped():
--------------------------------------------------------------------------------
6 | # snapshot: reimplemented-starmap
  - (print(x, y) for x, y in zipped())
7 + starmap(print, zipped())
8 | # snapshot: reimplemented-starmap
  |
```

```py
# snapshot: reimplemented-starmap
{print(x, y) for x, y in zipped()}
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
 --> src/mdtest_snippet.py:8:1
  |
8 | {print(x, y) for x, y in zipped()}
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
   |
1  + from itertools import starmap
2  | def zipped():
--------------------------------------------------------------------------------
8  | # snapshot: reimplemented-starmap
   - {print(x, y) for x, y in zipped()}
9  + set(starmap(print, zipped()))
10 | from itertools import starmap as sm
   |
```

```py
from itertools import starmap as sm
```

```py
# snapshot: reimplemented-starmap
[print(x, y) for x, y in zipped()]
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
  --> src/mdtest_snippet.py:11:1
   |
11 | [print(x, y) for x, y in zipped()]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
   |
10 | # snapshot: reimplemented-starmap
   - [print(x, y) for x, y in zipped()]
11 + list(sm(print, zipped()))
12 | # snapshot: reimplemented-starmap
   |
```

```py
# snapshot: reimplemented-starmap
(print(x, y) for x, y in zipped())
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
  --> src/mdtest_snippet.py:13:1
   |
13 | (print(x, y) for x, y in zipped())
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
   |
12 | # snapshot: reimplemented-starmap
   - (print(x, y) for x, y in zipped())
13 + sm(print, zipped())
14 | # snapshot: reimplemented-starmap
   |
```

```py
# snapshot: reimplemented-starmap
{print(x, y) for x, y in zipped()}
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
  --> src/mdtest_snippet.py:15:1
   |
15 | {print(x, y) for x, y in zipped()}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
   |
14 | # snapshot: reimplemented-starmap
   - {print(x, y) for x, y in zipped()}
15 + set(sm(print, zipped()))
16 | # snapshot: reimplemented-starmap # See https://github.com/astral-sh/ruff/issues/7636
   |
```

Starred arguments are still reported.

```py
# snapshot: reimplemented-starmap # See https://github.com/astral-sh/ruff/issues/7636
[foo(*t) for t in [(85, 60), (100, 80)]]
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
  --> src/mdtest_snippet.py:17:1
   |
17 | [foo(*t) for t in [(85, 60), (100, 80)]]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
   |
16 | # snapshot: reimplemented-starmap # See https://github.com/astral-sh/ruff/issues/7636
   - [foo(*t) for t in [(85, 60), (100, 80)]]
17 + list(sm(foo, [(85, 60), (100, 80)]))
18 | # snapshot: reimplemented-starmap
   |
```

```py
# snapshot: reimplemented-starmap
(foo(*t) for t in [(85, 60), (100, 80)])
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
  --> src/mdtest_snippet.py:19:1
   |
19 | (foo(*t) for t in [(85, 60), (100, 80)])
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
   |
18 | # snapshot: reimplemented-starmap
   - (foo(*t) for t in [(85, 60), (100, 80)])
19 + sm(foo, [(85, 60), (100, 80)])
20 | # snapshot: reimplemented-starmap
   |
```

```py
# snapshot: reimplemented-starmap
{foo(*t) for t in [(85, 60), (100, 80)]}
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
  --> src/mdtest_snippet.py:21:1
   |
21 | {foo(*t) for t in [(85, 60), (100, 80)]}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `itertools.starmap`
   |
20 | # snapshot: reimplemented-starmap
   - {foo(*t) for t in [(85, 60), (100, 80)]}
21 + set(sm(foo, [(85, 60), (100, 80)]))
22 | [print(x, int) for x, _ in zipped()]
   |
```

Comprehensions with incompatible calls, targets, filters, or additional generators are accepted.

```py
[print(x, int) for x, _ in zipped()]
[print(x, *y) for x, y in zipped()]
[print(x, y, 1) for x, y in zipped()]
[print(y, x) for x, y in zipped()]
[print(x + 1, y) for x, y in zipped()]
[print(x) for x in range(100)]
[print() for x, y in zipped()]
[print(x, end=y) for x, y in zipped()]
[print(*x, y) for x, y in zipped()]
[print(x, *y) for x, y in zipped()]
[print(*x, *y) for x, y in zipped()]
[" ".join(x)(x, y) for x, y in zipped()]
[" ".join(x)(*x) for x in zipped()]
```

```py
all(
    # snapshot: reimplemented-starmap
    predicate(a, b)
    # text
    for a, b
    # text
    in some_iterable
)
```

```snapshot
error[FURB140]: Use `itertools.starmap` instead of the generator
  --> src/mdtest_snippet.py:37:5
   |
37 | /     predicate(a, b)
38 | |     # text
39 | |     for a, b
40 | |     # text
41 | |     in some_iterable
   | |____________________^
help: Replace with `itertools.starmap`
   |
36 |     # snapshot: reimplemented-starmap
   -     predicate(a, b)
   -     # text
   -     for a, b
   -     # text
   -     in some_iterable
37 +     sm(predicate, some_iterable)
38 | )
   |
note: This is an unsafe fix and may change runtime behavior
```
