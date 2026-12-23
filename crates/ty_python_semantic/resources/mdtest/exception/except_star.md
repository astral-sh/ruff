# `except*`

`except*` is only available in Python 3.11 and later:

```toml
[environment]
python-version = "3.11"
```

## `except*` with `BaseException`

```py
try:
    help()
except* BaseException as e:
    reveal_type(e)  # revealed: BaseExceptionGroup[BaseException]
```

## `except*` with specific exception

```py
try:
    help()
except* OSError as e:
    reveal_type(e)  # revealed: ExceptionGroup[OSError]
```

## `except*` with an unknown exception class

Every exception in the group is a `BaseException`, but some may fall outside `Exception`.

```toml
[rules]
unsound-assignment = "warn"
```

```py
from nonexistent_module import UnknownError  # error: [import-not-found]

try:
    help()
except* UnknownError as group:
    reveal_type(group)  # revealed: BaseExceptionGroup[BaseException & Unknown]
    caught: BaseExceptionGroup[BaseException] = group  # ok
    narrower: BaseExceptionGroup[Exception] = group  # error: [unsound-assignment]
```

## `except*` with multiple exceptions

```py
try:
    help()
except* (TypeError, AttributeError) as e:
    reveal_type(e)  # revealed: ExceptionGroup[TypeError | AttributeError]
```

## `except*` with mix of `Exception`s and `BaseException`s

```py
try:
    help()
except* (KeyboardInterrupt, AttributeError) as e:
    reveal_type(e)  # revealed: BaseExceptionGroup[KeyboardInterrupt | AttributeError]
```

## `except*` with no captured exception type

```py
try:
    help()
except* TypeError:
    pass
```

## Successive `except*` handlers

Each handler sees only the exceptions left in the group. The first handler takes all the `TypeError`
instances, so the second handler cannot run.

```py
try:
    help()
except* Exception:
    pass
except* TypeError as group:
    reveal_type(group)  # revealed: Never
    # No error because we infer that this statement is unreachable.
    x: int = "hello"
```

The first handler catches every `KeyboardInterrupt`. All remaining exceptions that match the second
handler are instances of `Exception`, so it binds an `ExceptionGroup`.

```py
try:
    help()
except* KeyboardInterrupt:
    pass
except* (KeyboardInterrupt, Exception) as group:
    reveal_type(group)  # revealed: ExceptionGroup[Exception & ~KeyboardInterrupt]
```

Different exceptions in a group can reach different handlers. The first handler can change which
class the second handler catches. If the group contains both a `ValueError` and a `TypeError`, both
handlers run.

```py
def rebind_in_handler(group: ExceptionGroup) -> None:
    cls = ValueError
    caught = False
    try:
        raise group
    except* ValueError:
        cls = TypeError
    except* cls:
        caught = True
    reveal_type(caught)  # revealed: bool
```

Even if the first handler re-raises, the second handler can still see the assignment to `cls`. The
exception propagates after the remaining handlers finish, so the final `reveal_type` only runs if
the first handler was skipped.

```py
def rebind_and_reraise() -> None:
    cls = ValueError
    try:
        help()
    except* ValueError:
        cls = TypeError
        raise
    except* cls:
        len(42)  # error: [invalid-argument-type]
    reveal_type(cls)  # revealed: <class 'ValueError'>
```

## Invalid `except*` handlers with or without a captured exception type

```py
try:
    help()
except* int:  # error: [invalid-exception-caught]
    pass

try:
    help()
except* 3 as e:  # error: [invalid-exception-caught]
    reveal_type(e)  # revealed: BaseExceptionGroup[BaseException & Unknown]

try:
    help()
except* (AttributeError, 42) as e:  # error: [invalid-exception-caught]
    reveal_type(e)  # revealed: BaseExceptionGroup[AttributeError | (BaseException & Unknown)]
```

## Mixing `except` and `except*` in one `try` statement

Python rejects this combination. During error recovery, the starred handler still binds an exception
group.

```py
try:
    help()
except ValueError as e:
    reveal_type(e)  # revealed: ValueError
except* OSError as group:  # error: [invalid-syntax]
    reveal_type(group)  # revealed: ExceptionGroup[OSError & ~ValueError]
```
