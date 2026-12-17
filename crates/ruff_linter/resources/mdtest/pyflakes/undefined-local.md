# `undefined-local` (`F823`)

```toml
[lint]
select = ["F823"]
```

## Multiple assignments

Regression tests for <https://github.com/astral-sh/ruff/issues/30224>.

```py
my_var = 0


def f():
    print(my_var)  # error: [undefined-local]
    my_var = 1
    my_var = 2


def f():
    my_var += 1  # error: [undefined-local]
    my_var += 1


# OK: the read comes after the first local binding.
def f():
    my_var = 1
    print(my_var)
    my_var = 2
```

## Local and global bindings

```toml
target-version = "py315"
lint.select = ["F823"]
```

Augmented assignment reads the local name before assigning to it.

```py
my_dict = {}
my_var = 0


def foo():
    my_var += 1  # snapshot: undefined-local
```

```snapshot
error[F823]: Local variable `my_var` referenced before assignment
 --> src/mdtest_snippet.py:6:5
  |
6 |     my_var += 1  # snapshot: undefined-local
  |     ^^^^^^
```

A `global` declaration makes these assignments refer to the module bindings.

```py
def bar():
    global my_var
    my_var += 1


def baz():
    global my_var
    global my_dict
    my_dict[my_var] += 1
```

A decorator is evaluated before the decorated function creates its own local binding.

```py
def dec(x):
    return x


@dec
def f():
    dec = 1
    return dec
```

A later local assignment prevents a method from reading the module binding first.

```py
class Class:
    def f(self):
        print(my_var)  # snapshot: undefined-local
        my_var = 1
```

```snapshot
error[F823]: Local variable `my_var` referenced before assignment
  --> src/mdtest_snippet.py:26:15
   |
26 |         print(my_var)  # snapshot: undefined-local
   |               ^^^^^^
```

A class attribute does not change name lookup inside the method.

```py
class Class:
    my_var = 0

    def f(self):
        # error: [undefined-local] "Local variable `my_var` referenced before assignment"
        print(my_var)
        my_var = 1
```

An import in an exception handler creates a local binding for the entire function.

```py
import sys


def main():
    print(sys.argv)  # snapshot: undefined-local

    try:
        3 / 0
    except ZeroDivisionError:
        import sys

        sys.exit(1)
```

```snapshot
error[F823]: Local variable `sys` referenced before assignment
  --> src/mdtest_snippet.py:39:11
   |
39 |     print(sys.argv)  # snapshot: undefined-local
   |           ^^^
```

A loop target similarly makes `sys` local before the earlier attribute access.

```py
import sys


def main():
    # error: [undefined-local] "Local variable `sys` referenced before assignment"
    print(sys.argv)

    for sys in range(5):
        pass
```

A parameter name does not interfere with a separately aliased module used in its annotation.

```py
import requests_mock as rm


def requests_mock(requests_mock: rm.Mocker):
    print(rm.ANY)
```

Imports with related package names do not make the unrelated package name local.

```py
import sklearn.base
import mlflow.sklearn


def f():
    import sklearn

    mlflow
```

## Later local binding

```toml
target-version = "py315"
lint.select = ["F"]
```

Reading an enclosing module binding before assigning to the same local name is reported.

```py
a = 1


def fun():
    a  # snapshot: undefined-local
    a = 2
    return a
```

```snapshot
error[F823]: Local variable `a` referenced before assignment
 --> src/mdtest_snippet.py:5:5
  |
5 |     a  # snapshot: undefined-local
  |     ^
```

## Nested function and global declaration

```toml
target-version = "py315"
lint.select = ["F"]
```

A `global` declaration in the outer function does not make the inner function’s assignment global.

```py
a = 1


def fun():
    global a

    def fun2():
        a  # error: [undefined-local] "Local variable `a` referenced before assignment"
        a = 2
        return a
```

## Intermediate class scope

```toml
target-version = "py315"
lint.select = ["F"]
```

A method that assigns to `x` cannot read the enclosing function’s `x` first, even through a class scope.

```py
def f():
    x = 1

    class g:
        def h(self):
            a = x  # snapshot: undefined-local
            x = None
            print(x, a)

    print(x)
```

```snapshot
error[F823]: Local variable `x` referenced before assignment
 --> src/mdtest_snippet.py:6:17
  |
6 |             a = x  # snapshot: undefined-local
  |                 ^
```

## Enclosing function binding

```toml
target-version = "py315"
lint.select = ["F"]
```

An inner function cannot read an enclosing local before assigning to its own local of the same name.

```py
def fun():
    a = 1

    def fun2():
        a  # error: [undefined-local] "Local variable `a` referenced before assignment"
        a = 1
        return a

    return a
```
