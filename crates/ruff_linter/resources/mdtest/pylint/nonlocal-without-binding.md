# `nonlocal-without-binding` (`PLE0117`)

```toml
target-version = "py315"
lint.select = ["PLE0117"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Bindings in enclosing functions

A `nonlocal` declaration inside a function must resolve to an enclosing function binding. This
check does not report a module-level `nonlocal` statement.

```py
nonlocal x


def f():
    # snapshot: nonlocal-without-binding
    nonlocal x


def f():
    # snapshot: nonlocal-without-binding
    nonlocal y
```

```snapshot
error[PLE0117]: Nonlocal name `x` found without binding
 --> src/mdtest_snippet.py:6:14
  |
6 |     nonlocal x
  |              ^


error[PLE0117]: Nonlocal name `y` found without binding
  --> src/mdtest_snippet.py:11:14
   |
11 |     nonlocal y
   |              ^
```

A nested function can select an outer local, but another undeclared name is reported.

```py
def f():
    x = 1

    def f():
        nonlocal x

    def f():
        # error: 18 [nonlocal-without-binding] "Nonlocal name `y` found without binding"
        nonlocal y
```

A binding in an enclosing function can be resolved even when it is subsequently deleted.

```py
def f():
    x = 1

    def g():
        nonlocal x

    del x


def f():
    def g():
        nonlocal x

    del x
```

An exception-handler target also binds the name in the enclosing function.

```py
def f():
    try:
        pass
    except Exception as x:
        pass

    def g():
        nonlocal x
        x = 2
```

Methods can refer to the implicit `__class__` binding.

```py
class A:
    def method(self):
        nonlocal __class__
```
