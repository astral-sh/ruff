# `zip-instead-of-pairwise` (`RUF007`)

```toml
target-version = "py315"
lint.select = ["RUF007"]
```

## Adjacent pairs

Different inputs, non-consecutive slices, and calls with more than two iterables are accepted.

```py
input = [1, 2, 3]
otherInput = [2, 3, 4]
foo = [1, 2, 3, 4]

zip(input, otherInput)  # different inputs
zip(input, otherInput[1:])  # different inputs
zip(input, input[2:])  # not successive
zip(input[:-1], input[2:])  # not successive
list(zip(input, otherInput))  # nested call
zip(input, input[1::2])  # not successive
zip(foo[:-1], foo[1:], foo, strict=False)  # more than 2 inputs
zip(foo[:-1], foo[1:], foo, strict=True)  # more than 2 inputs
```

A zip of consecutive slices can use `itertools.pairwise`; the unsafe fix adapts the slice bounds.

```py
# snapshot: zip-instead-of-pairwise
zip(input, input[1:])
# snapshot: zip-instead-of-pairwise
zip(input, input[1::1])
# snapshot: zip-instead-of-pairwise
zip(input[:-1], input[1:])
# snapshot: zip-instead-of-pairwise
zip(input[1:], input[2:])
# snapshot: zip-instead-of-pairwise
zip(input[1:-1], input[2:])
```

```snapshot
error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:14:1
   |
14 | zip(input, input[1:])
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
14 | # snapshot: zip-instead-of-pairwise
   - zip(input, input[1:])
15 + itertools.pairwise(input)
16 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:16:1
   |
16 | zip(input, input[1::1])
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
16 | # snapshot: zip-instead-of-pairwise
   - zip(input, input[1::1])
17 + itertools.pairwise(input)
18 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:18:1
   |
18 | zip(input[:-1], input[1:])
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
18 | # snapshot: zip-instead-of-pairwise
   - zip(input[:-1], input[1:])
19 + itertools.pairwise(input)
20 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:20:1
   |
20 | zip(input[1:], input[2:])
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
20 | # snapshot: zip-instead-of-pairwise
   - zip(input[1:], input[2:])
21 + itertools.pairwise(input)
22 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:22:1
   |
22 | zip(input[1:-1], input[2:])
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
22 | # snapshot: zip-instead-of-pairwise
   - zip(input[1:-1], input[2:])
23 + itertools.pairwise(input)
24 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior
```

The replacement also applies inside an enclosing call.

```py
# snapshot: zip-instead-of-pairwise
list(zip(input, input[1:]))
# snapshot: zip-instead-of-pairwise
list(zip(input[:-1], input[1:]))
```

```snapshot
error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:24:6
   |
24 | list(zip(input, input[1:]))
   |      ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
24 | # snapshot: zip-instead-of-pairwise
   - list(zip(input, input[1:]))
25 + list(itertools.pairwise(input))
26 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:26:6
   |
26 | list(zip(input[:-1], input[1:]))
   |      ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
26 | # snapshot: zip-instead-of-pairwise
   - list(zip(input[:-1], input[1:]))
27 + list(itertools.pairwise(input))
28 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior
```

An explicit `strict` argument is handled as part of the unsafe replacement.

```py
# snapshot: zip-instead-of-pairwise
zip(foo[:-1], foo[1:], strict=True)
# snapshot: zip-instead-of-pairwise
zip(foo[:-1], foo[1:], strict=False)
# snapshot: zip-instead-of-pairwise
zip(foo[:-1], foo[1:], strict=bool(foo))
```

```snapshot
error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:28:1
   |
28 | zip(foo[:-1], foo[1:], strict=True)
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
28 | # snapshot: zip-instead-of-pairwise
   - zip(foo[:-1], foo[1:], strict=True)
29 + itertools.pairwise(foo)
30 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:30:1
   |
30 | zip(foo[:-1], foo[1:], strict=False)
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
30 | # snapshot: zip-instead-of-pairwise
   - zip(foo[:-1], foo[1:], strict=False)
31 + itertools.pairwise(foo)
32 | # snapshot: zip-instead-of-pairwise
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF007]: Prefer `itertools.pairwise()` over `zip()` when iterating over successive pairs
  --> src/mdtest_snippet.py:32:1
   |
32 | zip(foo[:-1], foo[1:], strict=bool(foo))
   | ^^^
help: Replace `zip()` with `itertools.pairwise()`
   |
1  + import itertools
2  | input = [1, 2, 3]
--------------------------------------------------------------------------------
32 | # snapshot: zip-instead-of-pairwise
   - zip(foo[:-1], foo[1:], strict=bool(foo))
33 + itertools.pairwise(foo)
   |
note: This is an unsafe fix and may change runtime behavior
```
