# Unary Operations

## Unary Addition

```py
reveal_type(+0)  # revealed: Literal[0]
reveal_type(+1)  # revealed: Literal[1]
reveal_type(+True)  # revealed: Literal[1]
```

## Unary Subtraction

```py
reveal_type(-0)  # revealed: Literal[0]
reveal_type(-1)  # revealed: Literal[-1]
reveal_type(-True)  # revealed: Literal[-1]

# The positive magnitude fits in a `u64`, and its negation fits in an `i64`.
reveal_type(-9223372036854775808)  # revealed: Literal[-9223372036854775808]
reveal_type(-9223372036854775809)  # revealed: int
```

## Unary Bitwise Inversion

```py
reveal_type(~0)  # revealed: Literal[-1]
reveal_type(~1)  # revealed: Literal[-2]

# `~` on a `bool` is currently deprecated in typeshed.
# error: [deprecated]
# revealed: Literal[-2]
reveal_type(~True)
```
