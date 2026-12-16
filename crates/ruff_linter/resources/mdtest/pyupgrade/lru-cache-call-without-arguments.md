# `lru-cache-call-without-arguments` (`UP011`)

```toml
target-version = "py315"
lint.select = ["UP011"]
```

## Decorators without arguments

Calling `functools.lru_cache` without arguments is unnecessary when it is used as a decorator. The
safe fix removes the empty parentheses.

```py
import functools
from functools import lru_cache


# snapshot: lru-cache-call-without-arguments
@functools.lru_cache()
def fixme():
    pass
```

```snapshot
error[UP011]: Unnecessary parentheses to `functools.lru_cache`
 --> src/mdtest_snippet.py:6:21
  |
6 | @functools.lru_cache()
  |                     ^^
help: Remove unnecessary parentheses
  |
5 | # snapshot: lru-cache-call-without-arguments
  - @functools.lru_cache()
6 + @functools.lru_cache
7 | def fixme():
  |
```

The same fix applies to a directly imported decorator.

```py
# snapshot: lru-cache-call-without-arguments
@lru_cache()
def fixme():
    pass
```

```snapshot
error[UP011]: Unnecessary parentheses to `functools.lru_cache`
  --> src/mdtest_snippet.py:10:11
   |
10 | @lru_cache()
   |           ^^
help: Remove unnecessary parentheses
   |
9  | # snapshot: lru-cache-call-without-arguments
   - @lru_cache()
10 + @lru_cache
11 | def fixme():
   |
```

The decorator is also checked when it appears before or after another decorator.

```py
@other_decorator
# error: 21 [lru-cache-call-without-arguments] "Unnecessary parentheses to `functools.lru_cache`"
@functools.lru_cache()
def fixme():
    pass
```

```py
# error: 21 [lru-cache-call-without-arguments] "Unnecessary parentheses to `functools.lru_cache`"
@functools.lru_cache()
@other_decorator
def fixme():
    pass
```

Decorators with explicit cache settings retain their arguments.

```py
@functools.lru_cache(maxsize=None)
def ok():
    pass


@lru_cache(maxsize=None)
def ok():
    pass


@functools.lru_cache(maxsize=64)
def ok():
    pass


@lru_cache(maxsize=64)
def ok():
    pass
```

Passing a function explicitly or using a shadowed `lru_cache` does not trigger the rule.

```py
def user_func():
    pass


@lru_cache(user_func)
def ok():
    pass


@lru_cache(user_func, maxsize=None)
def ok():
    pass
```

```py
def lru_cache(maxsize=None):
    pass


@lru_cache(maxsize=None)
def ok():
    pass
```
