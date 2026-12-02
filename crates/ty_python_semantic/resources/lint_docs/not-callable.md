## What it does

Checks for calls to non-callable objects.

## Why is this bad?

Calling a non-callable object will raise a `TypeError` at runtime.

## Example

```python
# TypeError: 'int' object is not callable
4()  # error
```

## Fix safety

If the code calls `NotImplemented`, this rule's fix replaces it with `NotImplementedError`. The fix
is always marked as unsafe because it changes what happens at runtime: calling `NotImplemented`
raises a `TypeError`, while the fixed code creates a `NotImplementedError`.

## See also

- `abstract-class-instantiation` reports attempts to instantiate a protocol class or a class with
    unimplemented abstract methods.

## Rule history

- v0.0.102: Renamed from `call-non-callable`, which remains as a deprecated alias for this rule.
