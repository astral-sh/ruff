# Integer literals

## Literals

We can infer an integer literal type:

```py
reveal_type(1)  # revealed: Literal[1]
```

## Variable

```py
x = 1
reveal_type(x)  # revealed: Literal[1]
```

## Large integers

We display integers outside the signed 64-bit range in hexadecimal. Negating `9223372036854775808`
brings it back into range at `i64::MIN`, so we display the result in decimal.

```py
reveal_type(9223372036854775807)  # revealed: Literal[9223372036854775807]
reveal_type(9223372036854775808)  # revealed: Literal[0x8000000000000000]
reveal_type(-9223372036854775808)  # revealed: Literal[-9223372036854775808]
reveal_type(-9223372036854775809)  # revealed: Literal[-0x8000000000000001]
```

We preserve the exact integer through assignment. Python formats integers in decimal by default, so
we infer `LiteralString` for the f-string to avoid an expensive decimal conversion.

```py
x = 100_000_000_000_000_000_000
reveal_type(x)  # revealed: Literal[0x56bc75e2d63100000]
reveal_type(f"{x}")  # revealed: LiteralString
```

## Negated

```py
x = -1
y = -1234567890987654321
z = --987
reveal_type(x)  # revealed: Literal[-1]
reveal_type(y)  # revealed: Literal[-1234567890987654321]
reveal_type(z)  # revealed: Literal[987]
```

## Floats

```py
reveal_type(1.0)  # revealed: float*
```

## Complex

```py
reveal_type(2j)  # revealed: complex*
```
