## What it does

Checks for calls to `reveal_type` without importing it.

## Why is this bad?

Using `reveal_type` without importing it will raise a `NameError` at runtime.

## Examples

```python
# NameError: name 'reveal_type' is not defined
# error
reveal_type(1)  # revealed: Literal[1]
```

## Fix safety

This rule's fix imports `reveal_type` from `typing`, or from `typing_extensions` on Python versions
before 3.11 if it's installed. The fix is always marked as unsafe because it changes what the code
does at runtime: without the import, the call raises a `NameError`; with it, the call prints the
type of its argument and continues.
