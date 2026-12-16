# Undefined names in type parameters (`F821`)

```toml
target-version = "py315"
lint.select = ["F821"]
```

## Type parameter visibility

Alias type parameters are available in alias values and can use a forward-declared bound.

```py
from some_module import Bar

type Foo[T] = T  # OK
type Foo[T] = list[T]  # OK
type Foo[T: ForwardA] = T  # OK
type Foo[*Ts] = Bar[Ts]  # OK
type Foo[**P] = Bar[P]  # OK


class ForwardA: ...
```

An alias value must resolve its referenced types. The alias’s type parameters do not remain visible
afterward.

```py
# snapshot: undefined-name
type Foo = DoesNotExist
# error: 17 [undefined-name] "Undefined name `DoesNotExist`"
type Foo = list[DoesNotExist]


type Foo[T] = T
# snapshot: undefined-name
T
```

```snapshot
error[F821]: Undefined name `DoesNotExist`
  --> src/mdtest_snippet.py:12:12
   |
12 | type Foo = DoesNotExist
   |            ^^^^^^^^^^^^


error[F821]: Undefined name `T`
  --> src/mdtest_snippet.py:19:1
   |
19 | T
   | ^
```

Function type parameters are visible in annotations and the function body, including for async
functions and forward bounds.

```py
def foo[T](t: T) -> T:
    return t  # OK


async def afoo[T](t: T) -> T:
    return t  # OK


def with_forward_ref[T: ForwardB](t: T) -> T:
    return t  # OK


def can_access_inside[T](t: T) -> T:  # OK
    print(T)  # OK
    return t  # OK


class ForwardB: ...
```

The type-parameter scope does not include a decorator or the surrounding module after the function
definition.

```py
from some_library import some_decorator


# snapshot: undefined-name
@some_decorator(T)
def foo[T](t: T) -> None: ...


# error: 1 [undefined-name] "Undefined name `T`"
T
```

```snapshot
error[F821]: Undefined name `T`
  --> src/mdtest_snippet.py:42:17
   |
42 | @some_decorator(T)
   |                 ^
```

Class type parameters are visible in base classes, the body, and methods.

```py
class Foo[T](list[T]): ...  # OK


class UsesForward[T: ForwardC](list[T]): ...  # OK


class ForwardC: ...


class WithinBody[T](list[T]):  # OK
    t = T  # OK
    x: T  # OK

    def foo(self, x: T) -> T:  # OK
        return x

    def foo(self):
        T  # OK
```

A class type parameter is not available in the class decorator or after the class definition.

```py
from some_library import some_decorator


# error: 17 [undefined-name] "Undefined name `T`"
@some_decorator(T)
class Foo[T](list[T]): ...


# error: 1 [undefined-name] "Undefined name `T`"
T
```

Names used in type-parameter bounds must resolve. Each unresolved name in a tuple bound has its own
diagnostic.

```py
# snapshot: undefined-name
type Foo[T: DoesNotExist] = T


# error: 12 [undefined-name] "Undefined name `DoesNotExist`"
def foo[T: DoesNotExist](t: T) -> T:
    return t


# error: 14 [undefined-name] "Undefined name `DoesNotExist`"
class Foo[T: DoesNotExist](list[T]): ...


# snapshot: undefined-name
# snapshot: undefined-name
type Foo[T: (DoesNotExist1, DoesNotExist2)] = T


# error: 13 [undefined-name] "Undefined name `DoesNotExist1`"
# error: 28 [undefined-name] "Undefined name `DoesNotExist2`"
def foo[T: (DoesNotExist1, DoesNotExist2)](t: T) -> T:
    return t


# error: 15 [undefined-name] "Undefined name `DoesNotExist1`"
# error: 30 [undefined-name] "Undefined name `DoesNotExist2`"
class Foo[T: (DoesNotExist1, DoesNotExist2)](list[T]): ...
```

```snapshot
error[F821]: Undefined name `DoesNotExist`
  --> src/mdtest_snippet.py:77:13
   |
77 | type Foo[T: DoesNotExist] = T
   |             ^^^^^^^^^^^^


error[F821]: Undefined name `DoesNotExist1`
  --> src/mdtest_snippet.py:91:14
   |
91 | type Foo[T: (DoesNotExist1, DoesNotExist2)] = T
   |              ^^^^^^^^^^^^^


error[F821]: Undefined name `DoesNotExist2`
  --> src/mdtest_snippet.py:91:29
   |
91 | type Foo[T: (DoesNotExist1, DoesNotExist2)] = T
   |                             ^^^^^^^^^^^^^
```

Type-parameter defaults are checked in the same way, including each member of a tuple default.

```py
# snapshot: undefined-name
type Foo[T = DoesNotExist] = T


# error: 13 [undefined-name] "Undefined name `DoesNotExist`"
def foo[T = DoesNotExist](t: T) -> T:
    return t


# error: 15 [undefined-name] "Undefined name `DoesNotExist`"
class Foo[T = DoesNotExist](list[T]): ...


# snapshot: undefined-name
# snapshot: undefined-name
type Foo[T = (DoesNotExist1, DoesNotExist2)] = T


# error: 14 [undefined-name] "Undefined name `DoesNotExist1`"
# error: 29 [undefined-name] "Undefined name `DoesNotExist2`"
def foo[T = (DoesNotExist1, DoesNotExist2)](t: T) -> T:
    return t


# error: 16 [undefined-name] "Undefined name `DoesNotExist1`"
# error: 31 [undefined-name] "Undefined name `DoesNotExist2`"
class Foo[T = (DoesNotExist1, DoesNotExist2)](list[T]): ...
```

```snapshot
error[F821]: Undefined name `DoesNotExist`
   --> src/mdtest_snippet.py:104:14
    |
104 | type Foo[T = DoesNotExist] = T
    |              ^^^^^^^^^^^^


error[F821]: Undefined name `DoesNotExist1`
   --> src/mdtest_snippet.py:118:15
    |
118 | type Foo[T = (DoesNotExist1, DoesNotExist2)] = T
    |               ^^^^^^^^^^^^^


error[F821]: Undefined name `DoesNotExist2`
   --> src/mdtest_snippet.py:118:30
    |
118 | type Foo[T = (DoesNotExist1, DoesNotExist2)] = T
    |                              ^^^^^^^^^^^^^
```

A nested class can access the parent’s type parameter, but not a class attribute as a bare name in
its own method signature or body.

```py
class Parent[T]:
    t = T  # OK

    def can_use_class_variable(self, x: t) -> t:  # OK
        return x

    class Child:
        def can_access_parent_type_parameter(self, x: T) -> T:  # OK
            T  # OK
            return x

        # snapshot: undefined-name
        # snapshot: undefined-name
        def cannot_access_parent_variable(self, x: t) -> t:
            # snapshot: undefined-name
            t
            return x
```

```snapshot
error[F821]: Undefined name `t`
   --> src/mdtest_snippet.py:143:52
    |
143 |         def cannot_access_parent_variable(self, x: t) -> t:
    |                                                    ^


error[F821]: Undefined name `t`
   --> src/mdtest_snippet.py:143:58
    |
143 |         def cannot_access_parent_variable(self, x: t) -> t:
    |                                                          ^


error[F821]: Undefined name `t`
   --> src/mdtest_snippet.py:145:13
    |
145 |             t
    |             ^
```

Nested functions inherit the enclosing type-parameter scope. The outer function’s default value is
evaluated outside that scope.

```py
def can_access_inside_nested[T](t: T) -> T:  # OK
    def bar(x: T) -> T:  # OK
        T  # OK
        return x

    bar(t)


# snapshot: undefined-name
def cannot_access_in_default[T](t: T = T):
    pass
```

```snapshot
error[F821]: Undefined name `T`
   --> src/mdtest_snippet.py:156:40
    |
156 | def cannot_access_in_default[T](t: T = T):
    |                                        ^
```
