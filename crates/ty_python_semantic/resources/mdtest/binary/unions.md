# Binary operations on union types

Binary operations on union types are only available if they are supported for all possible
combinations of types:

```py
def f1(i: int, u: int | None):
    # error: [unsupported-operator] "Operator `+` is not supported between objects of type `int` and `int | None`"
    reveal_type(i + u)  # revealed: Unknown
    # error: [unsupported-operator] "Operator `+` is not supported between objects of type `int | None` and `int`"
    reveal_type(u + i)  # revealed: Unknown
```

`int` can be added to `int`, and `str` can be added to `str`, but expressions of type `int | str`
cannot be added, because that would require addition of `int` and `str` or vice versa:

```py
def f2(i: int, s: str, int_or_str: int | str):
    i + i
    s + s
    # error: [unsupported-operator] "Operator `+` is not supported between two objects of type `int | str`"
    reveal_type(int_or_str + int_or_str)  # revealed: Unknown
```

However, if an operation is supported for all possible combinations, the result will be a union of
the possible outcomes:

```py
from typing import Literal

def f3(two_or_three: Literal[2, 3], a_or_b: Literal["a", "b"]):
    reveal_type(two_or_three + two_or_three)  # revealed: Literal[4, 5, 6]
    reveal_type(two_or_three**two_or_three)  # revealed: Literal[4, 8, 9, 27]

    reveal_type(a_or_b + a_or_b)  # revealed: Literal["aa", "ab", "ba", "bb"]

    reveal_type(two_or_three * a_or_b)  # revealed: Literal["aa", "bb", "aaa", "bbb"]
```

We treat a type annotation of `float` as a union of `int` and `float`, so union handling is relevant
here:

```py
def f4(x: float, y: float):
    reveal_type(x + y)  # revealed: float
    reveal_type(x - y)  # revealed: float
    reveal_type(x * y)  # revealed: float
    reveal_type(x / y)  # revealed: float
    reveal_type(x // y)  # revealed: float
    reveal_type(x % y)  # revealed: float
```

If any of the union elements leads to a division by zero, we will report an error:

```py
def f5(m: int, n: Literal[-1, 0, 1]):
    # error: [division-by-zero] "Cannot divide object of type `int` by zero"
    return m / n
```

Binary-operator diagnostics share state across union alternatives, so several combinations that
divide by zero produce only one warning per expression. Each expression has its own state, so
repeating the operation still produces a warning:

```py
def f6(m: Literal[1, 2], n: Literal[0, 1]):
    m / n  # error: [division-by-zero]
    m / n  # error: [division-by-zero]
```

Concatenating two unions of two-digit strings produces 10,000 four-digit codes, so ty widens the
result to `str`. An unsupported operand still produces an error, even if the string alternatives
alone would widen the result.

```py
Digit = Literal["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]

def code(a: Digit, b: Digit, c: Digit, d: Digit, flag: bool):
    left = a + b
    right = c + d
    reveal_type(left + right)  # revealed: str
    (left if flag else None) + right  # error: [unsupported-operator]
    left += right
    reveal_type(left)  # revealed: str
```

The same number of pairs can yield far fewer distinct strings. Here only the total length of the
padding matters, so ty retains the literals and accepts the `LiteralString` return annotation.

```py
from typing_extensions import LiteralString

Padding = Literal["", "x", "xx", "xxx", "xxxx", "xxxxx", "xxxxxx", "xxxxxxx", "xxxxxxxx", "xxxxxxxxx"]

def padded(a: Digit, b: Digit, x: Padding, y: Padding) -> LiteralString:
    return (a + x) + (y + b)
```

The loop marks `prefix` as recursively defined. Concatenating it with `text` carries that marker
onto a `LiteralString`. When we append the suffix, the order of the two branches should have no
effect on how ty narrows the result in the falsy case.

```py
from typing_extensions import assert_type
from ty_extensions._internal import TypeOf

def label(parts: list[Literal["", "x"]], text: LiteralString, suffix: Literal["", "!"]):
    prefix = ""
    for part in parts:
        prefix = prefix or part

    plain_first = text if not prefix else prefix + text
    recursive_first = prefix + text if prefix else text
    result = plain_first + suffix
    reordered = recursive_first + suffix
    plain_first += suffix

    if not result and not reordered and not plain_first:
        assert_type(result, TypeOf[reordered])
        assert_type(plain_first, TypeOf[reordered])
```

The high and low fields below occupy disjoint bits. Each of the 10,000 pairs gives a different
result for `|` and `^`, but every pair gives zero for `&`. A user-defined operator can still
contribute another result type after the integer results widen.

```py
DecimalDigit = Literal[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]

class Other:
    def __or__(self, other: int) -> str:
        return str(other)

def pack(a: DecimalDigit, b: DecimalDigit, c: DecimalDigit, d: DecimalDigit, flag: bool):
    high = (a * 10 + b) << 8
    low = c * 10 + d
    reveal_type(high | low)  # revealed: int
    reveal_type(high & low)  # revealed: Literal[0]
    reveal_type(low << low)  # revealed: int
    reveal_type(high >> (low + 64))  # revealed: Literal[0]
    reveal_type((high if flag else Other()) | low)  # revealed: int | str
    high ^= low
    reveal_type(high)  # revealed: int
```
