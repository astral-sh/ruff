## What it does

Checks for references to names that are not defined.

## Why is this bad?

Using an undefined variable will raise a `NameError` at runtime.

## Example

```python
# NameError: name 'x' is not defined
print(x)  # error
```

## Fix safety

If the name is a `typing` alias such as `List` that has a builtin equivalent, this rule's fix
replaces it with the builtin, such as `list`. The fix is always marked as unsafe because ty can't
be sure that's the name you meant, and the fixed code no longer raises a `NameError` at runtime.
