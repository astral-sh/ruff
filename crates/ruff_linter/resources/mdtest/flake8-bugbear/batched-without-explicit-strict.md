# `batched-without-explicit-strict` (`B911`)

```toml
target-version = "py315"
lint.select = ["B911"]
```

## Explicit batch strictness

`itertools.batched` calls with a potentially finite input should specify `strict`. The rule
reports directly imported calls, including generator and nested-call inputs.

```py
from itertools import batched, count, cycle, repeat

batched(range(3), 1)  # snapshot: batched-without-explicit-strict
# error: [batched-without-explicit-strict] "`itertools.batched()` without an explicit `strict` parameter"
batched("abc", 2)
# error: [batched-without-explicit-strict] "`itertools.batched()` without an explicit `strict` parameter"
batched([i for i in range(42)], some_n)
batched((foo for foo in cycle()))  # snapshot: batched-without-explicit-strict
# snapshot: batched-without-explicit-strict
batched(itertools.batched([1, 2, 3], strict=True))
```

```snapshot
error[B911]: `itertools.batched()` without an explicit `strict` parameter
 --> src/mdtest_snippet.py:3:1
  |
3 | batched(range(3), 1)  # snapshot: batched-without-explicit-strict
  | ^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter


error[B911]: `itertools.batched()` without an explicit `strict` parameter
 --> src/mdtest_snippet.py:8:1
  |
8 | batched((foo for foo in cycle()))  # snapshot: batched-without-explicit-strict
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter


error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:10:1
   |
10 | batched(itertools.batched([1, 2, 3], strict=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter
```

A bounded `repeat` is finite. Unpacked keywords do not establish that `strict` was supplied.

```py
batched(repeat(1, 1))  # snapshot: batched-without-explicit-strict
# error: [batched-without-explicit-strict] "`itertools.batched()` without an explicit `strict` parameter"
batched(repeat(1, times=4))
batched([], **kwargs)  # snapshot: batched-without-explicit-strict
```

```snapshot
error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:11:1
   |
11 | batched(repeat(1, 1))  # snapshot: batched-without-explicit-strict
   | ^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter


error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:14:1
   |
14 | batched([], **kwargs)  # snapshot: batched-without-explicit-strict
   | ^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter
```

A call with no arguments, an explicit `strict`, or a known infinite iterator is not reported.

```py
batched()
batched(range(3), 0, strict=True)
batched(["a", "b"], count, strict=False)
batched(("a", "b", "c"), zip(repeat()), strict=True)
batched(cycle("ABCDEF"), 3)
batched(count(), qux + lorem)
batched(repeat(1), ipsum // 19 @ 0x1)
batched(repeat(1, None))
batched(repeat(1, times=None))
```

Qualified `itertools.batched` calls follow the same rules for finite, nested and bounded inputs.

```py
import itertools

itertools.batched(range(3), 1)  # snapshot: batched-without-explicit-strict
# error: [batched-without-explicit-strict] "`itertools.batched()` without an explicit `strict` parameter"
itertools.batched("abc", 2)
# error: [batched-without-explicit-strict] "`itertools.batched()` without an explicit `strict` parameter"
itertools.batched([i for i in range(42)], some_n)
itertools.batched((foo for foo in cycle()))  # snapshot: batched-without-explicit-strict
# snapshot: batched-without-explicit-strict
itertools.batched(itertools.batched([1, 2, 3], strict=True))
```

```snapshot
error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:26:1
   |
26 | itertools.batched(range(3), 1)  # snapshot: batched-without-explicit-strict
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter


error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:31:1
   |
31 | itertools.batched((foo for foo in cycle()))  # snapshot: batched-without-explicit-strict
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter


error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:33:1
   |
33 | itertools.batched(itertools.batched([1, 2, 3], strict=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter
```

```py
itertools.batched(repeat(1, 1))  # snapshot: batched-without-explicit-strict
# error: [batched-without-explicit-strict] "`itertools.batched()` without an explicit `strict` parameter"
itertools.batched(repeat(1, times=4))
itertools.batched([], **kwargs)  # snapshot: batched-without-explicit-strict
```

```snapshot
error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:34:1
   |
34 | itertools.batched(repeat(1, 1))  # snapshot: batched-without-explicit-strict
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter


error[B911]: `itertools.batched()` without an explicit `strict` parameter
  --> src/mdtest_snippet.py:37:1
   |
37 | itertools.batched([], **kwargs)  # snapshot: batched-without-explicit-strict
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add an explicit `strict` parameter
```

The qualified forms also leave explicit strictness and infinite inputs alone.

```py
itertools.batched()
itertools.batched(range(3), 0, strict=True)
itertools.batched(["a", "b"], count, strict=False)
itertools.batched(("a", "b", "c"), zip(repeat()), strict=True)
itertools.batched(cycle("ABCDEF"), 3)
itertools.batched(count(), qux + lorem)
itertools.batched(repeat(1), ipsum // 19 @ 0x1)
itertools.batched(repeat(1, None))
itertools.batched(repeat(1, times=None))
```
