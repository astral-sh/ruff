# `non-lowercase-parameter-name` (`N803`)

```toml
target-version = "py315"
lint.select = ["N803"]
```

## Parameter names

Uppercase parameter names are reported in functions and methods. The conventional `setUp` name is
accepted by the default ignore settings.

```py
# snapshot: non-lowercase-parameter-name
def func(_, a, A):
    return _, a, A


class Class:
    # snapshot: non-lowercase-parameter-name
    def method(self, _, a, A):
        return _, a, A


def func(_, setUp):
    return _, setUp
```

```snapshot
error[N803]: Argument name `A` should be lowercase
 --> src/mdtest_snippet.py:2:16
  |
2 | def func(_, a, A):
  |                ^


error[N803]: Argument name `A` should be lowercase
 --> src/mdtest_snippet.py:8:28
  |
8 |     def method(self, _, a, A):
  |                            ^
```

An overridden method is exempt. Misusing `override` on a function or around a lambda does not suppress
its parameter diagnostic; ordinary lambda parameters are checked too.

```py
from typing import override


class Extended(Class):
    @override
    def method(self, _, a, A): ...


@override  # Incorrect usage
# error: [non-lowercase-parameter-name] "Argument name `A` should be lowercase"
def func(_, a, A): ...


# snapshot: non-lowercase-parameter-name
func = lambda _, a, A: ...


class Extended(Class):
    # snapshot: non-lowercase-parameter-name
    method = override(lambda self, _, a, A: ...)  # Incorrect usage
```

```snapshot
error[N803]: Argument name `A` should be lowercase
  --> src/mdtest_snippet.py:28:21
   |
28 | func = lambda _, a, A: ...
   |                     ^


error[N803]: Argument name `A` should be lowercase
  --> src/mdtest_snippet.py:33:42
   |
33 |     method = override(lambda self, _, a, A: ...)  # Incorrect usage
   |                                          ^
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N803"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

A matching ignore pattern suppresses the parameter diagnostic in either a function or a method.

```py
def func(_, a, badAllowed):
    return _, a, badAllowed


# error: [non-lowercase-parameter-name] "Argument name `stillBad` should be lowercase"
def func(_, a, stillBad):
    return _, a, stillBad


class Class:
    def method(self, _, a, badAllowed):
        return _, a, badAllowed

    # error: [non-lowercase-parameter-name] "Argument name `stillBad` should be lowercase"
    def method(self, _, a, stillBad):
        return _, a, stillBad
```
