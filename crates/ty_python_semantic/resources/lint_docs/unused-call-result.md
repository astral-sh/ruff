## What it does

Checks for standalone calls that discard a return value.

ty allows you to discard a result of a singleton type, such as `None` or `Literal[True]`, because
you already know which object the call will return. A call with return type `int | None` can produce
an integer, so ty reports the call if you discard its result. Calls that never return (`Never`) are
also exempt.

If `fetch` is an async function, the statement `fetch()` discards a coroutine. Only
`unused-coroutine` checks for discarded coroutines.

For `await fetch()`, this rule checks the result of `await`. If `fetch` is annotated with `-> int`,
ty reports the unused integer. For an `asyncio.Event` named `event`, ty allows `await event.wait()`
because it always returns `True` when it completes.

## Why is this bad?

It's easy to mistake a function that returns a new value for one that modifies its argument in
place. If you discard the result, later code may still use the original value.

## Example

`sorted(items)` returns a new list. The following code discards it and prints the original list,
`[3, 1, 2]`.

```python
items = [3, 1, 2]
sorted(items)  # error
print(items)
```

To print `[1, 2, 3]`, use the return value. You can also call `items.sort()`, which sorts the list
in place and returns `None`.

```python
items = [3, 1, 2]
items = sorted(items)
print(items)
```

If you only want the side effect of a call, assign its result to `_` to discard it explicitly. For
example, you might want to remove the last item from a list without using its value.

```python
items = [3, 1, 2]
_ = items.pop()
```

## Exceptions

If a function returns `Any` or `Unknown`, ty won't warn when you discard its result. An annotation
like `Any | None` suggests that the function sometimes returns a value other than `None`, so ty
warns if you discard that result.

ty skips `reveal_type` and `assert_type` calls and the final top-level expression in a notebook
cell, which the notebook can display.

## Default level

This rule is disabled by default because many calls are useful for their side effects alone.
