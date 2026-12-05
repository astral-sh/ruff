## What it does

Checks for binary expressions, comparisons, and unary expressions where the operands don't support
the operator.

## Why is this bad?

Attempting to use an unsupported operator will raise a `TypeError` at runtime.

## Examples

```python
class A: ...


# TypeError: unsupported operand type(s) for +: 'A' and 'A'
A() + A()  # error
```

## Fix safety

When a type union contains a quoted operand or a type alias bound to a string, ty may offer to quote
the whole union. For example, `int | "Foo"` becomes `"int | Foo"`.

The fix is unsafe because code that inspects the annotation at runtime can now see a string, and
names in the union may resolve differently when evaluated later. The fix can also remove comments
inside quoted operands.
