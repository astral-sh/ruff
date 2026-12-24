# Comparison: Integers

## Integer literals

```py
reveal_type(1 == 1 == True)  # revealed: Literal[True]
reveal_type(1 == 1 == 2 == 4)  # revealed: Literal[False]
reveal_type(False < True <= 2 < 3 != 6)  # revealed: Literal[True]
reveal_type(1 < 1)  # revealed: Literal[False]
reveal_type(1 > 1)  # revealed: Literal[False]
reveal_type(1 is 1)  # revealed: bool
reveal_type(1 is not 1)  # revealed: bool
reveal_type(1 is 2)  # revealed: Literal[False]
reveal_type(1 is not 7)  # revealed: Literal[True]
reveal_type(1 == "")  # revealed: Literal[False]
reveal_type(1 != "")  # revealed: Literal[True]
# error: [unsupported-operator] "Operator `<=` is not supported between objects of type `Literal[1]` and `Literal[""]`"
reveal_type(1 <= "" and 0 < 1)  # revealed: (Unknown & ~AlwaysTruthy) | Literal[True]
reveal_type(-1 < 0)  # revealed: Literal[True]
```

We can distinguish consecutive integers even when both exceed 128 bits.

```py
lower = 999999999999999999999999999999999999998
upper = 999999999999999999999999999999999999999
power_of_ten = 1000000000000000000000000000000000000000
reveal_type(-lower < 0 < upper)  # revealed: Literal[True]
reveal_type(upper > lower)  # revealed: Literal[True]
reveal_type(-power_of_ten < -upper < -lower < upper < power_of_ten)  # revealed: Literal[True]
reveal_type(upper == lower)  # revealed: Literal[False]
```

## Integer instance

```py
# TODO: implement lookup of `__eq__` on typeshed `int` stub.
def _(a: int, b: int):
    reveal_type(1 == a)  # revealed: bool
    reveal_type(9 < a)  # revealed: bool
    reveal_type(a < b)  # revealed: bool
```
