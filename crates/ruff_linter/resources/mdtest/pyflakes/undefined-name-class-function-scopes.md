# Names in classes and functions (`F821`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Nested scopes

A nested class can use an enclosing function’s binding, while a class-local import is not
automatically visible to methods or the enclosing module. `__class__` is available inside methods.

### Name reached outside a nested class

```py
def f():
    class C:
        # error: 15 [undefined-name] "Undefined name `foo`"
        bar = foo

    foo = 456
    return foo


f()
```

### Outer function binding in a nested class

```py
def f(foo):
    class C:
        bar = foo

        def f(self):
            return foo

    return C()


f(123).f()
```

### `__class__`: method body

```py
class Test(object):
    def __init__(self):
        print(__class__.__name__)
        self.x = 1


t = Test()
```

### `__class__`: class body

```py
class Test(object):
    # snapshot: undefined-name
    print(__class__.__name__)

    def __init__(self):
        self.x = 1


t = Test()
```

```snapshot
error[F821]: Undefined name `__class__`
 --> src/mdtest_snippet.py:3:11
  |
3 |     print(__class__.__name__)
  |           ^^^^^^^^^
```

### `__class__`: class comprehension

```py
class Test(object):
    # error: 10 [undefined-name] "Undefined name `__class__`"
    X = [__class__ for _ in range(10)]

    def __init__(self):
        self.x = 1


t = Test()
```

### `__class__`: ordinary function

```py
def f(self):
    # error: 11 [undefined-name] "Undefined name `__class__`"
    print(__class__.__name__)
    self.x = 1


f()
```

### Class-local import

```py
class bar:
    import fu
```

### Module use of the class-local import

```py
class bar:
    import fu


# error: 1 [undefined-name] "Undefined name `fu`"
fu
```

### Module import used after a nested scope

```py
import fu


def bleh():
    pass


print(fu)
```

### Imported global used in another function

```py
import foo


def f():
    global foo


def g():
    foo.is_used()
```

### Import assigned to a global

```py
def f():
    global foo
    import foo


def g():
    foo.is_used()
```

### Class import inside a method

```py
class bar:
    import fu

    def fun(self):
        # error: 9 [undefined-name] "Undefined name `fu`"
        fu
```

### Enclosing function binding

```py
def a():
    def b():
        fu

    import fu
```

### Enclosing import inside a class method

```py
def a():
    import fu

    class b:
        def c(self):
            print(fu)
```

## Arguments and defaults

Arguments and unpacking targets bind their names. A default value is resolved when the function is
defined.

### Starred arguments

```py
def f(a, *b, **c):
    print(a, b, c)
```

### Starred middle target

```py
a, *b = range(10)
print(a, b)
```

### Starred first target

```py
*a, b = range(10)
print(a, b)
```

### Starred target between two names

```py
a, *b, c = range(10)
print(a, b, c)
```

### Literal default

```py
def f(*, a, b=None):
    print(a, b)
```

### Imported default

```py
import default_b


def f(*, a, b=default_b):
    print(a, b)
```

### Unbound keyword-only default

```py
# snapshot: undefined-name
def f(*, a, b=default_c):
    print(a, b)
```

```snapshot
error[F821]: Undefined name `default_c`
 --> src/mdtest_snippet.py:2:15
  |
2 | def f(*, a, b=default_c):
  |               ^^^^^^^^^
```

### Imported annotation names

```py
from abc import note1, note2, note3, note4, note5


def func(a: note1, *args: note2, b: note3 = 12, **kw: note4) -> note5:
    pass
```

### Nested annotation expressions

```py
def func():
    d = e = 42

    def func(a: {1, d}) -> lambda c: e:
        pass
```

### Annotation on an async function

```py
class c:
    pass


async def func(c: c) -> None:
    pass
```

## Decorators and bases

Imported decorators and metaclasses resolve normally; an unbound decorator is reported.

### Imported metaclass

```py
from abc import ABCMeta


class A(metaclass=ABCMeta):
    pass
```

### Imported function decorator

```py
from interior import decorate


@decorate
def f():
    return "hello"
```

### Undefined function decorator

```py
# error: 2 [undefined-name] "Undefined name `decorate`"
@decorate
def f():
    return "hello"
```

### Imported class decorator

```py
from interior import decorate


@decorate
class foo:
    pass
```

### Called class decorator

```py
from interior import decorate


@decorate("foo")
class bar:
    pass
```

### Undefined class decorator

```py
# error: 2 [undefined-name] "Undefined name `decorate`"
@decorate
class foo:
    pass
```
