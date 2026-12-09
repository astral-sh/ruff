# `zip-without-explicit-strict` (`B905`)

```toml
target-version = "py315"
lint.select = ["B905"]
```

## Explicit strictness

A `zip` call with potentially different-length inputs needs an explicit `strict` argument. The fix
inserts `strict=False` and is unsafe because it selects a behavior the original code did not
state. Nested calls are checked independently.

```py
from itertools import count, cycle, repeat

# snapshot: zip-without-explicit-strict
zip("a", "b")
# snapshot: zip-without-explicit-strict
zip("a", "b", *zip("c"))
# snapshot: zip-without-explicit-strict
zip(zip("a", "b"), strict=False)
# snapshot: zip-without-explicit-strict
zip(zip("a", strict=True), "b")
```

```snapshot
error[B905]: `zip()` without an explicit `strict=` parameter
 --> src/mdtest_snippet.py:4:1
  |
4 | zip("a", "b")
  | ^^^^^^^^^^^^^
help: Add explicit value for parameter `strict=`
  |
3 | # snapshot: zip-without-explicit-strict
  - zip("a", "b")
4 + zip("a", "b", strict=False)
5 | # snapshot: zip-without-explicit-strict
  |
note: This is an unsafe fix and may change runtime behavior


error[B905]: `zip()` without an explicit `strict=` parameter
 --> src/mdtest_snippet.py:6:1
  |
6 | zip("a", "b", *zip("c"))
  | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit value for parameter `strict=`
  |
5 | # snapshot: zip-without-explicit-strict
  - zip("a", "b", *zip("c"))
6 + zip("a", "b", *zip("c"), strict=False)
7 | # snapshot: zip-without-explicit-strict
  |
note: This is an unsafe fix and may change runtime behavior


error[B905]: `zip()` without an explicit `strict=` parameter
 --> src/mdtest_snippet.py:8:5
  |
8 | zip(zip("a", "b"), strict=False)
  |     ^^^^^^^^^^^^^
help: Add explicit value for parameter `strict=`
  |
7 | # snapshot: zip-without-explicit-strict
  - zip(zip("a", "b"), strict=False)
8 + zip(zip("a", "b", strict=False), strict=False)
9 | # snapshot: zip-without-explicit-strict
  |
note: This is an unsafe fix and may change runtime behavior


error[B905]: `zip()` without an explicit `strict=` parameter
  --> src/mdtest_snippet.py:10:1
   |
10 | zip(zip("a", strict=True), "b")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit value for parameter `strict=`
   |
9  | # snapshot: zip-without-explicit-strict
   - zip(zip("a", strict=True), "b")
10 + zip(zip("a", strict=True), "b", strict=False)
11 | zip(range(3), strict=True)
   |
note: This is an unsafe fix and may change runtime behavior
```

An explicit `strict` argument and a known infinite iterator are not reported.

```py
zip(range(3), strict=True)
zip("a", "b", strict=False)
zip("a", "b", "c", strict=True)

# OK (infinite iterators).
zip([1, 2, 3], cycle("ABCDEF"))
zip([1, 2, 3], count())
zip([1, 2, 3], repeat(1))
zip([1, 2, 3], repeat(1, None))
zip([1, 2, 3], repeat(1, times=None))
```

A bounded `repeat` may terminate before the other input, so both positional and keyword bounds
need strictness.

```py
# snapshot: zip-without-explicit-strict
zip([1, 2, 3], repeat(1, 1))
# snapshot: zip-without-explicit-strict
zip([1, 2, 3], repeat(1, times=4))
```

```snapshot
error[B905]: `zip()` without an explicit `strict=` parameter
  --> src/mdtest_snippet.py:22:1
   |
22 | zip([1, 2, 3], repeat(1, 1))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit value for parameter `strict=`
   |
21 | # snapshot: zip-without-explicit-strict
   - zip([1, 2, 3], repeat(1, 1))
22 + zip([1, 2, 3], repeat(1, 1), strict=False)
23 | # snapshot: zip-without-explicit-strict
   |
note: This is an unsafe fix and may change runtime behavior


error[B905]: `zip()` without an explicit `strict=` parameter
  --> src/mdtest_snippet.py:24:1
   |
24 | zip([1, 2, 3], repeat(1, times=4))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit value for parameter `strict=`
   |
23 | # snapshot: zip-without-explicit-strict
   - zip([1, 2, 3], repeat(1, times=4))
24 + zip([1, 2, 3], repeat(1, times=4), strict=False)
25 | import builtins
   |
note: This is an unsafe fix and may change runtime behavior
```

The qualified `builtins.zip` call is not reported here.

```py
import builtins

builtins.zip([1, 2, 3])
```

Zero or one ordinary input cannot have unequal lengths. A starred input may expand to several
iterators and is reported. See [the argument-count
regression](https://github.com/astral-sh/ruff/issues/20997).

```py
zip()
zip(range(3))
# snapshot: zip-without-explicit-strict
zip(*lot_of_iterators)
```

```snapshot
error[B905]: `zip()` without an explicit `strict=` parameter
  --> src/mdtest_snippet.py:31:1
   |
31 | zip(*lot_of_iterators)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit value for parameter `strict=`
   |
30 | # snapshot: zip-without-explicit-strict
   - zip(*lot_of_iterators)
31 + zip(*lot_of_iterators, strict=False)
   |
note: This is an unsafe fix and may change runtime behavior
```
