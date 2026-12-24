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

We display integer literal types in decimal, regardless of the base used in the source. Our
algorithm for converting binary, octal, or hexadecimal integers to decimal strings takes quadratic
time in the number of digits. To bound that cost, we infer `int` for values with more than 4,300
decimal digits.

```py
reveal_type(9223372036854775807)  # revealed: Literal[9223372036854775807]
reveal_type(0x8000000000000000)  # revealed: Literal[9223372036854775808]
reveal_type(-9223372036854775808)  # revealed: Literal[-9223372036854775808]
reveal_type(-9223372036854775809)  # revealed: Literal[-9223372036854775809]
binary = 0b1_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000001
reveal_type(binary)  # revealed: Literal[18446744073709551617]
reveal_type(0o7_777_777_777_777_777_777_777)  # revealed: Literal[73786976294838206463]
```

We preserve the exact integer through assignment. When an f-string formats an integer literal
outside the signed 64-bit range, we infer `LiteralString`.

```py
x = 100_000_000_000_000_000_000
reveal_type(x)  # revealed: Literal[100000000000000000000]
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
