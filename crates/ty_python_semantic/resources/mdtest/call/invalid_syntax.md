# Invalid signatures and calls

## Multiple arguments with the same name

We always map a keyword argument to the first parameter of that name.

```py
# error: [invalid-syntax] "Duplicate parameter "x""
def f(x: int, x: str) -> int:
    return 1

# error: 13 [missing-argument] "No argument provided for required parameter `x` of function `f`"
# error: 18 [parameter-already-assigned] "Multiple values provided for parameter `x` of function `f`"
reveal_type(f(1, x=2))  # revealed: int
```

In the function body, the keyword-only parameter `x` shadows the earlier `*x`.

```py
# error: [invalid-syntax] "Duplicate parameter "x""
def shadow(*x: float, x: str) -> str:
    reveal_type(x)  # revealed: str
    return x
```

A repeated parameter can also conflict with the earlier parameter's type, even in a stub body.

```py
# error: [invalid-syntax]
# error: [invalid-assignment]
def stub(x: str, x=1): ...
```

## Positional after non-positional

When parameter kinds are given in an invalid order, we emit a diagnostic and implicitly reorder them
to the valid order:

```py
# error: [invalid-syntax] "Parameter cannot follow var-keyword parameter"
def f(**kw: int, x: str) -> int:
    return 1

# error: 15 [invalid-argument-type] "Argument to function `f` is incorrect: Expected `str`, found `Literal[1]`"
reveal_type(f(1))  # revealed: int
```

The diagnostic points to `x` in the original definition even after binding `self` and moving `x`
before `**kw`.

```py
class C:
    # error: [invalid-syntax] "Parameter cannot follow var-keyword parameter"
    def method(self, **kw: int, x: str) -> None: ...

# snapshot: invalid-argument-type
C().method(1)
```

```snapshot
error[invalid-argument-type]: Argument to bound method `C.method` is incorrect
  --> src/mdtest_snippet.py:12:12
   |
12 | C().method(1)
   |            ^ Expected `str`, found `Literal[1]`
info: Method defined here
 --> src/mdtest_snippet.py:9:9
  |
9 |     def method(self, **kw: int, x: str) -> None: ...
  |         ^^^^^^                  ------ Parameter declared here
```

## Non-defaulted after defaulted

We emit a syntax diagnostic for this, but it doesn't cause any problems for binding.

```py
# error: [invalid-syntax] "Parameter without a default cannot follow a parameter with a default"
def f(x: int = 1, y: str) -> int:
    return 1

reveal_type(f(y="foo"))  # revealed: int
# error: [invalid-argument-type] "Argument to function `f` is incorrect: Expected `int`, found `Literal["foo"]`"
# error: [missing-argument] "No argument provided for required parameter `y` of function `f`"
reveal_type(f("foo"))  # revealed: int
```

## Invalid keyword argument name

We bind `x + y` to `value` as a positional argument and recover `= 1` as a keyword argument with a
missing name.

```py
from typing import Literal

def call(value: Literal[5]): ...

x, y = 2, 3
# snapshot: invalid-syntax
# snapshot: unknown-argument
call(x + y = 1)
```

```snapshot
error[invalid-syntax]: Keyword argument name must be an identifier
 --> src/mdtest_snippet.py:8:6
  |
8 | call(x + y = 1)
  |      ^^^^^

error[unknown-argument]: Argument `` does not match any known parameter of function `call`
 --> src/mdtest_snippet.py:8:12
  |
8 | call(x + y = 1)
  |            ^^^
info: Function signature here
 --> src/mdtest_snippet.py:3:5
  |
3 | def call(value: Literal[5]): ...
  |     ^^^^^^^^^^^^^^^^^^^^^^^
```
