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
    reveal_type(group)  # revealed: ExceptionGroup[OSError]
```
