## What it does

Checks for implicit calls to possibly missing methods.

## Why is this bad?

Expressions such as `x[y]` and `Foo()` call methods under the hood (`__getitem__` and
`__new__`/`__init__` respectively). Calling a missing method can lead to an exception such as
`TypeError` being raised at runtime.

## Examples

```python
import datetime


class A:
    # subscripts are only allowed on Saturdays.
    if datetime.date.today().weekday() != 6:

        def __getitem__(self, v): ...


# TypeError: 'A' object is not subscriptable
A()[0]  # error
```
