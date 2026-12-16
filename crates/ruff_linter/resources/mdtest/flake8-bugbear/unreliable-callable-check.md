# `unreliable-callable-check` (`B004`)

```toml
target-version = "py315"
lint.select = ["B004"]
```

## Callable checks

Checking for a `__call__` attribute does not establish that an object is callable. `hasattr`
receives an unsafe rewrite to `callable`; `getattr` is reported without a fix.

```py
def this_is_a_bug():
    o = object()
    # snapshot: unreliable-callable-check
    if hasattr(o, "__call__"):
        print("Ooh, callable! Or is it?")
    # snapshot: unreliable-callable-check
    if getattr(o, "__call__", False):
        print("Ooh, callable! Or is it?")
```

```snapshot
error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
 --> src/mdtest_snippet.py:4:8
  |
4 |     if hasattr(o, "__call__"):
  |        ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `callable()`
  |
3 |     # snapshot: unreliable-callable-check
  -     if hasattr(o, "__call__"):
4 +     if callable(o):
5 |         print("Ooh, callable! Or is it?")
  |
note: This is an unsafe fix and may change runtime behavior


error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
 --> src/mdtest_snippet.py:7:8
  |
7 |     if getattr(o, "__call__", False):
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `callable()`
```

Qualified builtin checks are recognized as well.

```py
def still_a_bug():
    import builtins

    o = object()
    # snapshot: unreliable-callable-check
    if builtins.hasattr(o, "__call__"):
        print("B U G")
    # snapshot: unreliable-callable-check
    if builtins.getattr(o, "__call__", False):
        print("B   U   G")
```

```snapshot
error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
  --> src/mdtest_snippet.py:14:8
   |
14 |     if builtins.hasattr(o, "__call__"):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `callable()`
   |
13 |     # snapshot: unreliable-callable-check
   -     if builtins.hasattr(o, "__call__"):
14 +     if callable(o):
15 |         print("B U G")
   |
note: This is an unsafe fix and may change runtime behavior


error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
  --> src/mdtest_snippet.py:17:8
   |
17 |     if builtins.getattr(o, "__call__", False):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `callable()`
```

If the builtin `callable` is shadowed, the fix imports `builtins` at module scope and qualifies
the replacement. An existing `callable` check is left alone.

```py
def trickier_fix_for_this_one():
    o = object()

    def callable(x):
        return True

    # snapshot: unreliable-callable-check
    if hasattr(o, "__call__"):
        print("STILL a bug!")
```

```snapshot
error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
  --> src/mdtest_snippet.py:26:8
   |
26 |     if hasattr(o, "__call__"):
   |        ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `callable()`
   |
1  + import builtins
2  | def this_is_a_bug():
--------------------------------------------------------------------------------
26 |     # snapshot: unreliable-callable-check
   -     if hasattr(o, "__call__"):
27 +     if builtins.callable(o):
28 |         print("STILL a bug!")
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def this_is_fine():
    o = object()
    if callable(o):
        print("Ooh, this is actually callable.")
```

The unsafe rewrite can discard comments inside a multiline call. See [the comment-preservation
regression](https://github.com/astral-sh/ruff/issues/18741).

```py
# snapshot: unreliable-callable-check
hasattr(
    # comment 1
    obj,  # comment 2
    # comment 3
    "__call__",  # comment 4
    # comment 5
)
```

```snapshot
error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
  --> src/mdtest_snippet.py:33:1
   |
33 | / hasattr(
34 | |     # comment 1
35 | |     obj,  # comment 2
36 | |     # comment 3
37 | |     "__call__",  # comment 4
38 | |     # comment 5
39 | | )
   | |_^
help: Replace with `callable()`
   |
32 | # snapshot: unreliable-callable-check
   - hasattr(
   -     # comment 1
   -     obj,  # comment 2
   -     # comment 3
   -     "__call__",  # comment 4
   -     # comment 5
   - )
33 + callable(obj)
34 | import operator
   |
note: This is an unsafe fix and may change runtime behavior
```

The attribute can exist even on a non-callable module or an instance whose `__call__` attribute is
`None`.

```py
import operator

# snapshot: unreliable-callable-check
assert hasattr(operator, "__call__")
assert callable(operator) is False
```

```snapshot
error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
  --> src/mdtest_snippet.py:43:8
   |
43 | assert hasattr(operator, "__call__")
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `callable()`
   |
42 | # snapshot: unreliable-callable-check
   - assert hasattr(operator, "__call__")
43 + assert callable(operator)
44 | assert callable(operator) is False
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A:
    def __init__(self):
        self.__call__ = None


# snapshot: unreliable-callable-check
assert hasattr(A(), "__call__")
assert callable(A()) is False
```

```snapshot
error[B004]: Using `hasattr(x, "__call__")` to test if x is callable is unreliable. Use `callable(x)` for consistent results.
  --> src/mdtest_snippet.py:51:8
   |
51 | assert hasattr(A(), "__call__")
   |        ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `callable()`
   |
50 | # snapshot: unreliable-callable-check
   - assert hasattr(A(), "__call__")
51 + assert callable(A())
52 | assert callable(A()) is False
   |
note: This is an unsafe fix and may change runtime behavior
```

Calls with invalid argument counts, keyword arguments or unpacking are not rewritten. See [the
invalid-call regression](https://github.com/astral-sh/ruff/issues/20440).

```py
def test_invalid_hasattr_calls():
    hasattr(0, "__call__", 0)  # 3 args - invalid
    hasattr(0, "__call__", x=0)  # keyword arg - invalid
    hasattr(0, "__call__", 0, x=0)  # 3 args + keyword - invalid
    hasattr()  # no args - invalid
    hasattr(0)  # 1 arg - invalid
    hasattr(*(), "__call__", "extra")  # unpacking - invalid
    hasattr(*())  # unpacking - invalid


def test_invalid_getattr_calls():
    getattr(0, "__call__", None, "extra")  # 4 args - invalid
    getattr(0, "__call__", default=None)  # keyword arg - invalid
    getattr()  # no args - invalid
    getattr(0)  # 1 arg - invalid
    getattr(*(), "__call__", None, "extra")  # unpacking - invalid
    getattr(*())  # unpacking - invalid
```
