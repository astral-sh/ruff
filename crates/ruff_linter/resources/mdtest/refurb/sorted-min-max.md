# `sorted-min-max` (`FURB192`)

```toml
target-version = "py315"
lint.select = ["FURB192"]
```

## First and last sorted elements

Retrieving the first or last element of a sorted sequence can use `min` or `max`. Every fix is
unsafe because ties or an empty input can behave differently.

```py
# snapshot: sorted-min-max
sorted(l)[0]

# snapshot: sorted-min-max
sorted(l)[-1]

# snapshot: sorted-min-max
sorted(l, reverse=False)[-1]

# snapshot: sorted-min-max
sorted(l, key=lambda x: x)[0]

# error: [sorted-min-max] "Prefer `min` over `sorted()` to compute the minimum value in a sequence"
sorted(l, key=key_fn)[0]

# error: [sorted-min-max] "Prefer `min` over `sorted()` to compute the minimum value in a sequence"
sorted([1, 2, 3])[0]
```

```snapshot
error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
 --> src/mdtest_snippet.py:2:1
  |
2 | sorted(l)[0]
  | ^^^^^^^^^^^^
help: Replace with `min`
  |
1 | # snapshot: sorted-min-max
  - sorted(l)[0]
2 + min(l)
3 |
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `max` over `sorted()` to compute the maximum value in a sequence
 --> src/mdtest_snippet.py:5:1
  |
5 | sorted(l)[-1]
  | ^^^^^^^^^^^^^
help: Replace with `max`
  |
4 | # snapshot: sorted-min-max
  - sorted(l)[-1]
5 + max(l)
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `max` over `sorted()` to compute the maximum value in a sequence
 --> src/mdtest_snippet.py:8:1
  |
8 | sorted(l, reverse=False)[-1]
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `max`
  |
7 | # snapshot: sorted-min-max
  - sorted(l, reverse=False)[-1]
8 + max(l)
9 |
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
  --> src/mdtest_snippet.py:11:1
   |
11 | sorted(l, key=lambda x: x)[0]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `min`
   |
10 | # snapshot: sorted-min-max
   - sorted(l, key=lambda x: x)[0]
11 + min(l, key=lambda x: x)
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

A literal `reverse=True` changes which builtin is appropriate, and the fix retains a key function
when present.

```py
# snapshot: sorted-min-max
sorted(l, key=key_fn, reverse=True)[-1]

# snapshot: sorted-min-max
sorted(l, reverse=True)[0]

# snapshot: sorted-min-max
sorted(l, reverse=True)[-1]
```

```snapshot
error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
  --> src/mdtest_snippet.py:19:1
   |
19 | sorted(l, key=key_fn, reverse=True)[-1]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `min`
   |
18 | # snapshot: sorted-min-max
   - sorted(l, key=key_fn, reverse=True)[-1]
19 + min(l, key=key_fn)
20 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `max` over `sorted()` to compute the maximum value in a sequence
  --> src/mdtest_snippet.py:22:1
   |
22 | sorted(l, reverse=True)[0]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `max`
   |
21 | # snapshot: sorted-min-max
   - sorted(l, reverse=True)[0]
22 + max(l)
23 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
  --> src/mdtest_snippet.py:25:1
   |
25 | sorted(l, reverse=True)[-1]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `min`
   |
24 | # snapshot: sorted-min-max
   - sorted(l, reverse=True)[-1]
25 + min(l)
26 | sorted(l, reverse=foo())[0]
   |
note: This is an unsafe fix and may change runtime behavior
```

A dynamic reverse argument, another index, invalid arguments, and a shadowed `sorted` name do not
match.

```py
sorted(l, reverse=foo())[0]

sorted(l)[1]

sorted(get_list())[1]

sorted()[0]

sorted(l)[1]

sorted(l)[-2]

b = True

sorted(l, reverse=b)[0]

sorted(l, invalid_kwarg=True)[0]


def sorted():
    pass


sorted(l)[0]
```

## Yield expressions

A `yield` expression used as a call argument must remain parenthesized. These examples run with
the builtin `sorted` available.

```py
def f(l, key_fn):
    # snapshot: sorted-min-max
    sorted((yield))[0]

    # snapshot: sorted-min-max
    sorted((yield l))[-1]

    # snapshot: sorted-min-max
    sorted((yield), key=key_fn)[0]

    # snapshot: sorted-min-max
    sorted((yield from l))[0]

    # snapshot: sorted-min-max
    sorted((yield), reverse=True)[-1]
```

```snapshot
error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
 --> src/mdtest_snippet.py:3:5
  |
3 |     sorted((yield))[0]
  |     ^^^^^^^^^^^^^^^^^^
help: Replace with `min`
  |
2 |     # snapshot: sorted-min-max
  -     sorted((yield))[0]
3 +     min((yield))
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `max` over `sorted()` to compute the maximum value in a sequence
 --> src/mdtest_snippet.py:6:5
  |
6 |     sorted((yield l))[-1]
  |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `max`
  |
5 |     # snapshot: sorted-min-max
  -     sorted((yield l))[-1]
6 +     max((yield l))
7 |
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
 --> src/mdtest_snippet.py:9:5
  |
9 |     sorted((yield), key=key_fn)[0]
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `min`
   |
8  |     # snapshot: sorted-min-max
   -     sorted((yield), key=key_fn)[0]
9  +     min((yield), key=key_fn)
10 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
  --> src/mdtest_snippet.py:12:5
   |
12 |     sorted((yield from l))[0]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `min`
   |
11 |     # snapshot: sorted-min-max
   -     sorted((yield from l))[0]
12 +     min((yield from l))
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB192]: Prefer `min` over `sorted()` to compute the minimum value in a sequence
  --> src/mdtest_snippet.py:15:5
   |
15 |     sorted((yield), reverse=True)[-1]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `min`
   |
14 |     # snapshot: sorted-min-max
   -     sorted((yield), reverse=True)[-1]
15 +     min((yield))
   |
note: This is an unsafe fix and may change runtime behavior
```
