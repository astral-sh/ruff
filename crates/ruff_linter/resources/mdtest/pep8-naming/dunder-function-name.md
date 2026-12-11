# `dunder-function-name` (`N807`)

```toml
target-version = "py315"
lint.select = ["N807"]
```

## Dunder functions

A function name with double underscores at both ends is reported outside a class, even in a nested
function. Names with only a leading or trailing pair are accepted.

```py
# snapshot: dunder-function-name
def __bad__():
    pass


def __good():
    pass


def good__():
    pass


def nested():
    # snapshot: dunder-function-name
    def __bad__():
        pass

    def __good():
        pass

    def good__():
        pass
```

```snapshot
error[N807]: Function name should not start and end with `__`
 --> src/mdtest_snippet.py:2:5
  |
2 | def __bad__():
  |     ^^^^^^^


error[N807]: Function name should not start and end with `__`
  --> src/mdtest_snippet.py:16:9
   |
16 |     def __bad__():
   |         ^^^^^^^
```

Dunder methods are accepted inside classes. Module-level `__getattr__` and `__dir__` hooks are accepted
as defined by PEP 562, and module-level `__reduce_ex__` is accepted as part of the `pickle` protocol.

```py
class Class:
    def __good__(self):
        pass


def __getattr__(name):
    pass


def __dir__():
    pass


def __reduce_ex__(protocol):
    pass


# error: [dunder-function-name] "Function name should not start and end with `__`"
def __reduce__():
    pass


def nested():
    # error: [dunder-function-name] "Function name should not start and end with `__`"
    def __reduce_ex__(protocol):
        pass
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N807"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Configured patterns exempt matching dunder function names in both module and nested scopes.

```py
def __badAllowed__():
    pass


# error: [dunder-function-name] "Function name should not start and end with `__`"
def __stillBad__():
    pass


def nested():
    def __badAllowed__():
        pass

    # error: [dunder-function-name] "Function name should not start and end with `__`"
    def __stillBad__():
        pass
```
