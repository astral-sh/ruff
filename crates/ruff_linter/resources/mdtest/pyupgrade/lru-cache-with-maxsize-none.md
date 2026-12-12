# `lru-cache-with-maxsize-none` (`UP033`)

```toml
target-version = "py315"
lint.select = ["UP033"]
```

## Qualified decorator

An unbounded `functools.lru_cache` decorator can be replaced with `functools.cache`. The fix is
safe unless the replaced expression contains comments.

```py
import functools


# snapshot: lru-cache-with-maxsize-none
@functools.lru_cache(maxsize=None)
def fixme():
    pass
```

```snapshot
error[UP033]: Use `@functools.cache` instead of `@functools.lru_cache(maxsize=None)`
 --> src/mdtest_snippet.py:5:21
  |
5 | @functools.lru_cache(maxsize=None)
  |                     ^^^^^^^^^^^^^^
help: Rewrite with `@functools.cache
  |
4 | # snapshot: lru-cache-with-maxsize-none
  - @functools.lru_cache(maxsize=None)
5 + @functools.cache
6 | def fixme():
  |
```

The same replacement applies on either side of another decorator.

```py
@other_decorator
# error: 21 [lru-cache-with-maxsize-none] "Use `@functools.cache` instead of `@functools.lru_cache(maxsize=None)`"
@functools.lru_cache(maxsize=None)
def fixme():
    pass
```

```py
# error: 21 [lru-cache-with-maxsize-none] "Use `@functools.cache` instead of `@functools.lru_cache(maxsize=None)`"
@functools.lru_cache(maxsize=None)
@other_decorator
def fixme():
    pass
```

Empty calls, bounded caches, passed functions, and a shadowed name are not reported.

```py
@functools.lru_cache()
def ok():
    pass


@functools.lru_cache(maxsize=64)
def ok():
    pass


def user_func():
    pass


@functools.lru_cache(user_func)
def ok():
    pass


def lru_cache(maxsize=None):
    pass


@lru_cache(maxsize=None)
def ok():
    pass
```

Removing a comment in a multiline decorator makes the fix unsafe.

```py
# snapshot: lru-cache-with-maxsize-none
@functools.lru_cache(
    maxsize=None,  # text
)
def fixme_unsafe():
    pass
```

```snapshot
error[UP033]: Use `@functools.cache` instead of `@functools.lru_cache(maxsize=None)`
  --> src/mdtest_snippet.py:45:21
   |
45 |   @functools.lru_cache(
   |  _____________________^
46 | |     maxsize=None,  # text
47 | | )
   | |_^
help: Rewrite with `@functools.cache
   |
44 | # snapshot: lru-cache-with-maxsize-none
   - @functools.lru_cache(
   -     maxsize=None,  # text
   - )
45 + @functools.cache
46 | def fixme_unsafe():
   |
note: This is an unsafe fix and may change runtime behavior
```

## Directly imported decorator

For an imported `lru_cache`, the safe fix adds `cache` to the import and rewrites the decorator.

```py
from functools import lru_cache


# snapshot: lru-cache-with-maxsize-none
@lru_cache(maxsize=None)
def fixme():
    pass
```

```snapshot
error[UP033]: Use `@functools.cache` instead of `@functools.lru_cache(maxsize=None)`
 --> src/mdtest_snippet.py:5:11
  |
5 | @lru_cache(maxsize=None)
  |           ^^^^^^^^^^^^^^
help: Rewrite with `@functools.cache
  |
  - from functools import lru_cache
1 + from functools import lru_cache, cache
2 |
3 |
4 | # snapshot: lru-cache-with-maxsize-none
  - @lru_cache(maxsize=None)
5 + @cache
6 | def fixme():
  |
```

Stacked decorators use the same import and replacement edits.

```py
@other_decorator
# error: 11 [lru-cache-with-maxsize-none] "Use `@functools.cache` instead of `@functools.lru_cache(maxsize=None)`"
@lru_cache(maxsize=None)
def fixme():
    pass
```

```py
# error: 11 [lru-cache-with-maxsize-none] "Use `@functools.cache` instead of `@functools.lru_cache(maxsize=None)`"
@lru_cache(maxsize=None)
@other_decorator
def fixme():
    pass
```

Explicit arguments and the later shadowed `lru_cache` are left unchanged.

```py
@lru_cache()
def ok():
    pass


@lru_cache(maxsize=64)
def ok():
    pass


def user_func():
    pass


@lru_cache(user_func)
def ok():
    pass


@lru_cache(user_func, maxsize=None)
def ok():
    pass


def lru_cache(maxsize=None):
    pass


@lru_cache(maxsize=None)
def ok():
    pass
```
