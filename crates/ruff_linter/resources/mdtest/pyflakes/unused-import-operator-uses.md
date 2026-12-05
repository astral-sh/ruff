# Imported names in operators (`F401`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Operator operands

Reading an attribute of an imported module counts as using the import in each of these operator
expressions. Each example has its own module scope.

### Addition

```py
import fu

3 + fu.bar
```

### Remainder

```py
import fu

3 % fu.bar
```

### Subtraction

```py
import fu

3 - fu.bar
```

### Multiplication

```py
import fu

3 * fu.bar
```

### Exponentiation

```py
import fu

3**fu.bar
```

### Division

```py
import fu

3 / fu.bar
```

### Floor division

```py
import fu

3 // fu.bar
```

### Unary negation

```py
import fu

-fu.bar
```

### Bitwise inversion

```py
import fu

~fu.bar
```

### Equality

```py
import fu

1 == fu.bar
```

### Bitwise OR

```py
import fu

1 | fu.bar
```

### Bitwise AND

```py
import fu

1 & fu.bar
```

### Bitwise XOR

```py
import fu

1 ^ fu.bar
```

### Right shift

```py
import fu

1 >> fu.bar
```

### Left shift

```py
import fu

1 << fu.bar
```
