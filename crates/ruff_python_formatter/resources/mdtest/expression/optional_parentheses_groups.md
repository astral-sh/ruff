# Operator groups inside optional parentheses

## A break in the last operand

```toml
[[case]]
name = "width 23"
line-width = 23

[[case]]
name = "width 22"
line-width = 22
```

At width 23, the opening line fits through `check(`. Only the call needs to break.
One column less forces a break before `and`, which requires parentheses around
the condition. The comparison still fits on one line.

```py
if x + y < z and check(item): pass
```

```py {data-mdtest="snapshot"}
# --- width 23
if x + y < z and check(
    item
):
    pass

# --- width 22
if (
    x + y < z
    and check(item)
):
    pass
```

## A break in the first operand

```toml
[[case]]
name = "width 11"
line-width = 11

[[case]]
name = "width 10"
line-width = 10
```

After the list breaks, `] * size**2` fits in exactly 11 columns. Both operators
must stay on that line while the outer parentheses are absent. At width 10,
the product needs parentheses and the power also has to split.

```py
grid = [0] * size**2
```

```py {data-mdtest="snapshot"}
# --- width 11
grid = [
    0
] * size**2

# --- width 10
grid = (
    [0]
    * size
    ** 2
)
```

## Implicit string concatenation in a comparison

```toml
[[case]]
name = "width 26"
line-width = 26

[[case]]
name = "width 25"
line-width = 25
```

The two strings must stay on the same line while the comparison has no
parentheses. Once the comparison wraps, the strings can split too.

```py
if r"hi" "world" == check(item): pass
```

```py {data-mdtest="snapshot"}
# --- width 26
if r"hi" "world" == check(
    item
):
    pass

# --- width 25
if (
    r"hi"
    "world"
    == check(item)
):
    pass
```
