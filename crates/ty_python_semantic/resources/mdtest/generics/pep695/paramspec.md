# PEP 695 `ParamSpec`

`ParamSpec` was introduced in Python 3.12 while the support for specifying defaults was added in
Python 3.13.

```toml
[environment]
python-version = "3.13"
```

## Definition

```py
def foo1[**P]() -> None:
    reveal_type(P)  # revealed: <ParamSpec instance 'P'>
```

## Bounds and constraints

PEP 695 syntax forbids bounds and constraints on a `ParamSpec`. After an invalid bound on `P`, both
`P` and the following type parameter `T` remain in scope.

<!-- fmt:off -->

```py
# error: [invalid-syntax] "A variadic type parameter cannot have a bound"
def foo[**P: int, T](value: T) -> None:
    reveal_type(P)  # revealed: <ParamSpec instance 'P'>
    reveal_type(value)  # revealed: T@foo
```

<!-- fmt:on -->

## Default

The default value for a `ParamSpec` can be either a list of types, `...`, or another `ParamSpec`.

```py
def foo2[**P = ...]() -> None:
    reveal_type(P)  # revealed: <ParamSpec instance 'P'>

def foo3[**P = [int, str]]() -> None:
    reveal_type(P)  # revealed: <ParamSpec instance 'P'>

def foo4[**P, **Q = P]():
    reveal_type(P)  # revealed: <ParamSpec instance 'P'>
    reveal_type(Q)  # revealed: <ParamSpec instance 'Q'>

# error: [invalid-type-form] "Bare ParamSpec `Q` is not valid in this context"
def foo5[**Q, **P = [Q]]() -> None:
    pass
```

Other values are invalid.

```py
# error: [invalid-paramspec]
def foo[**P = int]() -> None:
    pass
```

Neither `P.args` nor `P.kwargs` supplies a complete default parameter list, even when an enclosing
function binds `P`.

```py
def outer[**P]() -> None:
    Keywords = P.kwargs

    # error: [invalid-paramspec] "The default value to `ParamSpec` must be either a list of types, `ParamSpec`, or `...`"
    class Callback[**Q = Keywords]: ...

    reveal_type(Callback())  # revealed: Callback[(...)]
```

## Validating `ParamSpec` usage

`ParamSpec` is only valid as the first element to `Callable` or the final element to `Concatenate`.

```py
from typing import Any, Final, ParamSpec, Callable, Concatenate, Union, Optional, Annotated

def valid[**P](
    a1: Callable[P, int],
    a2: Callable[Concatenate[int, P], int],
    a3: Callable["P", int],
    a4: Callable[Concatenate[int, "P"], int],
) -> None: ...
def invalid[**P](
    # snapshot: invalid-type-form
    a1: P,
    # snapshot: invalid-type-form
    a3: Callable[[P], int],
    # snapshot: invalid-type-form
    a4: Callable[..., P],
    # snapshot: invalid-type-form
    a5: Callable[Concatenate[P, ...], int],
    # snapshot: invalid-type-form
    a6: P | int,
    # snapshot: invalid-type-form
    a7: Union[P, int],
    # snapshot: invalid-type-form
    a8: Optional[P],
    # snapshot: invalid-type-form
    a9: Annotated[P, "metadata"],
) -> None: ...
```

```snapshot
error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:11:9
   |
11 |     a1: P,
   |         ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:13:19
   |
13 |     a3: Callable[[P], int],
   |                   ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:15:23
   |
15 |     a4: Callable[..., P],
   |                       ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:17:30
   |
17 |     a5: Callable[Concatenate[P, ...], int],
   |                              ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:19:9
   |
19 |     a6: P | int,
   |         ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:21:15
   |
21 |     a7: Union[P, int],
   |               ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:23:18
   |
23 |     a8: Optional[P],
   |                  ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:25:19
   |
25 |     a9: Annotated[P, "metadata"],
   |                   ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class
```

```py
# snapshot: invalid-type-form
def invalid_return[**P]() -> P:
    raise NotImplementedError

# snapshot: invalid-type-form
type Alias[**P] = P
```

```snapshot
error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a return type annotation
  --> src/mdtest_snippet.py:28:30
   |
28 | def invalid_return[**P]() -> P:
   |                              ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a type alias definition
  --> src/mdtest_snippet.py:32:19
   |
32 | type Alias[**P] = P
   |                   ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class
```

```py
def invalid_variable_annotation[**P](y: Any) -> None:
    # snapshot: invalid-type-form
    x: P = y

def invalid_with_qualifier[**P](y: Any) -> None:
    # snapshot: invalid-type-form
    x: Final[P] = y
```

```snapshot
error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a type expression
  --> src/mdtest_snippet.py:35:8
   |
35 |     x: P = y
   |        ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a type expression
  --> src/mdtest_snippet.py:39:14
   |
39 |     x: Final[P] = y
   |              ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class
```

```py
# snapshot: invalid-type-form
def invalid_stringified_return[**P]() -> "P":
    raise NotImplementedError

def invalid_stringified_annotation[**P](
    # snapshot: invalid-type-form
    a: "P",
) -> None: ...
def invalid_stringified_variable_annotation[**P](y: Any) -> None:
    # snapshot: invalid-type-form
    x: "P" = y
```

```snapshot
error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a return type annotation
  --> src/mdtest_snippet.py:41:43
   |
41 | def invalid_stringified_return[**P]() -> "P":
   |                                           ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:46:9
   |
46 |     a: "P",
   |         ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `P` is not valid in this context in a type expression
  --> src/mdtest_snippet.py:50:9
   |
50 |     x: "P" = y
   |         ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class
```

```py
class InvalidSpecializationTarget[**P]:
    attr: Callable[P, None]

def invalid_specialization[**Q](
    # snapshot: invalid-type-form
    a: InvalidSpecializationTarget[[Q]],
    # snapshot: invalid-type-form
    b: InvalidSpecializationTarget[Q,],
) -> None: ...
```

```snapshot
error[invalid-type-form]: Bare ParamSpec `Q` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:56:37
   |
56 |     a: InvalidSpecializationTarget[[Q]],
   |                                     ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class

error[invalid-type-form]: Bare ParamSpec `Q` is not valid in this context in a parameter annotation
  --> src/mdtest_snippet.py:58:36
   |
58 |     b: InvalidSpecializationTarget[Q,],
   |                                    ^
info: A bare ParamSpec is only valid:
info:  - as the first argument to `Callable`
info:  - as the last argument to `Concatenate`
info:  - as the default type for another ParamSpec
info:  - as part of a type parameter list when defining a generic class
info:  - or as part of an argument list when specializing a generic class
```

## Validating `P.args` and `P.kwargs` usage

The components of `ParamSpec` i.e., `P.args` and `P.kwargs` are only valid when used as the
annotated types of `*args` and `**kwargs` respectively.

```py
from typing import Callable

def foo[**P](c: Callable[P, int]) -> None:
    def nested1(*args: P.args, **kwargs: P.kwargs) -> None: ...

    # error: [invalid-type-form] "`P.kwargs` is valid only in `**kwargs` annotation: Did you mean `P.args`?"
    # error: [invalid-type-form] "`P.args` is valid only in `*args` annotation: Did you mean `P.kwargs`?"
    def nested2(*args: P.kwargs, **kwargs: P.args) -> None: ...

    # error: [invalid-paramspec] "`*args: P.args` must be accompanied by `**kwargs: P.kwargs`"
    def nested3(*args: P.args) -> None: ...

    # error: [invalid-paramspec] "`**kwargs: P.kwargs` must be accompanied by `*args: P.args`"
    def nested4(**kwargs: P.kwargs) -> None: ...

    # error: [invalid-paramspec] "No parameters may appear between `*args: P.args` and `**kwargs: P.kwargs`"
    def nested5(*args: P.args, x: int, **kwargs: P.kwargs) -> None: ...

    # error: [invalid-paramspec] "`P.args` is only valid for annotating `*args`"
    def nested6(x: P.args) -> None: ...
    def nested7(
        *args: P.args,
        # error: [invalid-paramspec] "`*args: P.args` must be accompanied by `**kwargs: P.kwargs`"
        **kwargs: int,
    ) -> None: ...
```

And, they need to be used together.

```py
def foo[**P](c: Callable[P, int]) -> None:
    # error: [invalid-paramspec] "`*args: P.args` must be accompanied by `**kwargs: P.kwargs`"
    def nested1(*args: P.args) -> None: ...

    # error: [invalid-paramspec] "`**kwargs: P.kwargs` must be accompanied by `*args: P.args`"
    def nested2(**kwargs: P.kwargs) -> None: ...
```

The components cannot annotate class attributes, even through a string annotation or another name
for the same component.

```py
class Foo[**P]:
    Keywords = P.kwargs

    # error: [invalid-paramspec] "`P.args` is only valid for annotating `*args` function parameters"
    args: "P.args"

    # error: [invalid-paramspec] "`P.kwargs` is only valid for annotating `**kwargs` function parameters"
    kwargs: P.kwargs

    # error: [invalid-paramspec] "`P.kwargs` is only valid for annotating `**kwargs` function parameters"
    other: Keywords
```

Neither `P.args` nor `P.kwargs` can replace `P` in `Callable[P, None]` or `Concatenate[int, P]`,
even if we give the component another name.

```py
from typing import Concatenate

def invalid[**P](
    f: Callable[P.args, None],  # error: [invalid-type-form]
    # error: [invalid-type-arguments] "Got `<ParamSpecKwargs instance 'P.kwargs'>`"
    g: Callable[Concatenate[int, P.kwargs], None],
) -> None:
    Args = P.args
    Keywords = P.kwargs

    def nested(
        f: Callable[Args, None],  # error: [invalid-type-form]
        g: Callable[Concatenate[int, Keywords], None],  # error: [invalid-type-arguments]
    ) -> None: ...
```

A component can annotate a variadic parameter through a string or `Annotated`. It cannot be the
return type or a tuple element type, even when the tuple annotates `*args`.

```py
from typing import Annotated

def outer[**P](f: Callable[P, None]) -> None:
    Args = P.args
    Keywords = P.kwargs

    def return_kwargs(
        *args: Annotated[Args, "positional"],
        **kwargs: "Keywords",
    ) -> Keywords:  # error: [invalid-paramspec] "`P.kwargs` is only valid for annotating `**kwargs`"
        f(*args, **kwargs)
        return kwargs

    reveal_type(return_kwargs)  # revealed: def return_kwargs(**P@outer) -> Unknown

    # error: [invalid-paramspec] "`P.args` is only valid for annotating `*args`"
    def nested(*args: tuple[Annotated[P.args, "positional"]]) -> None: ...
```

A `cast` in `Annotated` metadata has its own target type. In `Callable[Annotated[P.args, 1], None]`,
the `Annotated` expression appears where `Callable` expects its parameter list. Neither use of
`P.args` directly annotates a variadic parameter.

```py
from typing import cast

def metadata[**P](
    *args: Annotated[int, cast(P.args, ())],  # error: [invalid-paramspec]
    **kwargs: Annotated[int, cast(P.args, ())],  # error: [invalid-paramspec]
) -> None: ...

# error: [invalid-paramspec] "`P.args` is only valid for annotating `*args`"
def nested_callable[**P](*args: Callable[Annotated[P.args, 1], None]) -> None: ...
```

`Wrapper` can be `Annotated` or a value of type `Any`. When it's `Annotated`, `P.args` and
`P.kwargs` directly annotate the variadic parameters. In the signature of `forward`, ty displays
`*args: P.args | Any` and `**kwargs: P.kwargs | Any`.

```py
from typing import Any

def choose_wrapper(use_builtin: bool, custom: Any) -> None:
    if use_builtin:
        Wrapper = Annotated
    else:
        Wrapper = custom

    def forward[**P](f: Callable[P, None], *args: Wrapper[P.args, 1], **kwargs: Wrapper[P.kwargs, 2]) -> None:
        f(*args, **kwargs)

    # revealed: def forward[**P](f: (**P) -> None, *args: P.args | Any, **kwargs: P.kwargs | Any) -> None
    reveal_type(forward)
```

The name of these parameters does not need to be `args` or `kwargs`, it's the annotated type to the
respective variadic parameter that matters.

```py
class Foo3[**P]:
    def method1(self, *paramspec_args: P.args, **paramspec_kwargs: P.kwargs) -> None: ...
    def method2(
        self,
        # error: [invalid-type-form] "`P.kwargs` is valid only in `**kwargs` annotation: Did you mean `P.args`?"
        *paramspec_args: P.kwargs,
        # error: [invalid-type-form] "`P.args` is valid only in `*args` annotation: Did you mean `P.kwargs`?"
        **paramspec_kwargs: P.args,
    ) -> None: ...
```

Error messages for `invalid-paramspec` also use the actual parameter names:

```py
def bar[**P](c: Callable[P, int]) -> None:
    # error: [invalid-paramspec] "`*my_args: P.args` must be accompanied by `**my_kwargs: P.kwargs`"
    def f1(*my_args: P.args, **my_kwargs: int) -> None: ...

    # error: [invalid-paramspec] "`*positional: P.args` must be accompanied by `**kwargs: P.kwargs`"
    def f2(*positional: P.args) -> None: ...

    # error: [invalid-paramspec] "`**keyword: P.kwargs` must be accompanied by `*args: P.args`"
    def f3(**keyword: P.kwargs) -> None: ...

    # error: [invalid-paramspec] "No parameters may appear between `*a: P.args` and `**kw: P.kwargs`"
    def f4(*a: P.args, x: int, **kw: P.kwargs) -> None: ...
```

It isn't allowed to annotate an instance attribute either:

```py
class Foo4[**P]:
    def __init__(self, fn: Callable[P, int], *args: P.args, **kwargs: P.kwargs) -> None:
        self.fn = fn
        # error: [invalid-paramspec] "`P.args` is only valid for annotating `*args` function parameters"
        self.args: P.args = args
        # error: [invalid-paramspec] "`P.kwargs` is only valid for annotating `**kwargs` function parameters"
        self.kwargs: P.kwargs = kwargs
```

## Class `ParamSpec` bindings remain visible in nested classes

A PEP 695 `ParamSpec` remains bound to the class that declares it when referenced in a nested
class's method. Both callable annotations and forwarded arguments use the outer class's binding.

```py
from typing import Callable

class Outer[**P]:
    class Inner:
        def method(self, callback: Callable[P, int], *args: P.args, **kwargs: P.kwargs) -> int:
            return callback(*args, **kwargs)

# revealed: def method(self, callback: (**P@Outer) -> int, *args: P@Outer.args, **kwargs: P@Outer.kwargs) -> int
reveal_type(Outer.Inner.method)
```

## Class `ParamSpec` bindings across intervening methods

A PEP 695 `ParamSpec` binding remains visible through an intervening method that captures it through
its components.

```py
class Outer[**P]:
    def method(self, *args: P.args, **kwargs: P.kwargs) -> None:
        class Inner:
            def nested(self, *args: P.args, **kwargs: P.kwargs) -> None: ...

        # revealed: def nested(self, *args: P@Outer.args, **kwargs: P@Outer.kwargs) -> None
        reveal_type(Inner.nested)
```

## Semantics of `P.args` and `P.kwargs`

The type of `args` and `kwargs` inside the function is `P.args` and `P.kwargs` respectively instead
of `tuple[P.args, ...]` and `dict[str, P.kwargs]`.

### Passing `*args` and `**kwargs` to a callable

We can unpack the arguments received by the function. We can't unpack `P.args` and `P.kwargs`
themselves, since they're objects used for runtime introspection.

```py
from typing import Callable

def f[**P](func: Callable[P, int]) -> Callable[P, None]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> None:
        reveal_type(args)  # revealed: P@f.args
        reveal_type(kwargs)  # revealed: P@f.kwargs
        reveal_type(func(*args, **kwargs))  # revealed: int

        # error: [not-iterable] "Object of type `<ParamSpecArgs instance 'P.args'>` is not iterable"
        # error: [invalid-argument-type] "Argument expression after ** must be a mapping type: Found `<ParamSpecKwargs instance 'P.kwargs'>`"
        func(*P.args, **P.kwargs)

        # error: [invalid-argument-type] "Argument is incorrect: Expected `P@f.args`, found `P@f.kwargs`"
        # error: [invalid-argument-type] "Argument is incorrect: Expected `P@f.kwargs`, found `P@f.args`"
        reveal_type(func(*kwargs, **args))  # revealed: int

        # error: [invalid-argument-type] "Argument is incorrect: Expected `P@f.args`, found `P@f.kwargs`"
        # error: [missing-argument]
        reveal_type(func(args, kwargs))  # revealed: int

        # Both parameters are required
        # error: [missing-argument]
        reveal_type(func())  # revealed: int
        # error: [missing-argument]
        reveal_type(func(*args))  # revealed: int
        # error: [missing-argument]
        reveal_type(func(**kwargs))  # revealed: int
    return wrapper
```

### Component objects in a tuple

The component objects retain their types inside a tuple, even when the tuple is used in an invalid
type expression.

```py
def components[**P]() -> None:
    parts: object = (P.args, P.kwargs)
    reveal_type(parts)  # revealed: tuple[<ParamSpecArgs instance 'P.args'>, <ParamSpecKwargs instance 'P.kwargs'>]
    # error: [invalid-type-form] "Invalid subscript of object of type `tuple[<ParamSpecArgs instance 'P.args'>, <ParamSpecKwargs instance 'P.kwargs'>]`"
    v: parts[int]
```

### `ParamSpec` objects in mutable collections

ty distinguishes `P.args` from `Q.args` in a union. A list initialized with `P.args` can later
contain `Q.args`, so ty infers `list[ParamSpecArgs]` for `[P.args]`.

```py
from typing import ParamSpecArgs

def consume(items: list[ParamSpecArgs]) -> None: ...
def collect[**P, **Q](flag: bool) -> None:
    reveal_type(P.args if flag else Q.args)  # revealed: <ParamSpecArgs instance 'P.args'> | <ParamSpecArgs instance 'Q.args'>

    items = [P.args]
    reveal_type(items)  # revealed: list[ParamSpecArgs]
    consume(items)  # ok

    reveal_type([P])  # revealed: list[ParamSpec]
    reveal_type([P.kwargs])  # revealed: list[ParamSpecKwargs]
    reveal_type({"args": P.args})  # revealed: dict[str, ParamSpecArgs]
```

### Using captured arguments as annotations

We can forward the arguments after saving them on an object. Even if the attributes are named `args`
and `kwargs`, their values are still a tuple and a dictionary, so we can't use them as annotations.

```py
from typing import Callable

def outer[**P](f: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> None:
    class Saved:
        def __init__(self):
            self.args = args
            self.kwargs = kwargs
            self.value = args

    saved = Saved()
    f(*saved.args, **saved.kwargs)  # ok

    def valid(*a: P.args, **kw: P.kwargs) -> None: ...
    def invalid(
        *a: saved.args,  # error: [invalid-type-form]
        **kw: saved.kwargs,  # error: [invalid-type-form]
    ) -> None: ...

    # error: [invalid-type-form]
    # error: [invalid-paramspec] "`**kw: P.kwargs` must be accompanied by `*a: P.args`"
    def mixed(*a: saved.value, **kw: P.kwargs) -> None: ...
```

### Referring to `ParamSpec` components indirectly

We can store an annotation for the captured arguments and use it on another variadic parameter.
`Box(args).Form` denotes `P.args` because ty substitutes the type of `args` for `T` in
`Form = Annotated[T, 0]`. Storing this annotation in a second `Box` preserves its binding to
`outer`. It can still only annotate `*args`, just as `Box(kwargs).Form` can only annotate
`**kwargs`.

```py
from typing import Annotated, Final
from typing_extensions import TypeForm

class Box[T]:
    Form = Annotated[T, 0]

    def __init__(self, value: T):
        self.value: Final[T] = value

def outer[**P](*args: P.args, **kwargs: P.kwargs) -> None:
    positional = Box(Box(args).Form)
    keywords = Box(Box(kwargs).Form)

    def valid(*a: positional.value, **kw: keywords.value) -> None: ...
    reveal_type(valid)  # revealed: def valid(**P@outer) -> None

    # Passing `P.args` to `Box` instead of `args` makes `T` the type of the annotation object.
    # We can use that type on an ordinary parameter.
    objects = Box(Box(P.args).Form)

    def accepts_objects(component: objects.value, components: list[objects.value]) -> None:
        reveal_type(component)  # revealed: <ParamSpecArgs instance 'P.args'>
        reveal_type(components)  # revealed: list[<ParamSpecArgs instance 'P.args'>]

    saved: positional.value = args  # error: [invalid-paramspec] "`P.args` is only valid for annotating `*args`"

    class Fields:
        saved: keywords.value  # error: [invalid-paramspec] "`P.kwargs` is only valid for annotating `**kwargs`"

    # The value of `Annotated[T, 0]` is already a type form. Calling `TypeForm` explicitly
    # checks whether we can use `positional.value` itself as a standalone type expression.
    form: TypeForm = positional.value  # ok
    TypeForm(positional.value)  # error: [invalid-paramspec] "`P.args` is only valid for annotating `*args`"

    def ordinary(
        a: positional.value,  # error: [invalid-paramspec] "`P.args` is only valid for annotating `*args` function parameters"
    ) -> keywords.value:  # error: [invalid-paramspec] "`P.kwargs` is only valid for annotating `**kwargs`"
        return kwargs

    # Even when the annotations are swapped, `a` receives a tuple and `kw` a dictionary.
    def swapped(
        *a: keywords.value,  # error: [invalid-type-form] "`P.kwargs` is valid only in `**kwargs` annotation"
        **kw: positional.value,  # error: [invalid-type-form] "`P.args` is valid only in `*args` annotation"
    ) -> None:
        a.update({})  # error: [missing-attribute] "Object of type `tuple[Unknown, ...]` has no attribute `update`"
        reveal_type(kw)  # revealed: dict[str, Unknown]

    reveal_type(swapped)  # revealed: def swapped(...) -> None
```

### Operations on captured arguments

Inside the function, `args` is a tuple and `kwargs` is a dictionary. We model their types as type
variables with upper bounds of `tuple[object, ...]` and `Top[dict[str, Any]]`, respectively.

```py
from typing import Callable, Any

def f[**P](func: Callable[P, int], *args: P.args, **kwargs: P.kwargs) -> None:
    reveal_type(args + ("extra",))  # revealed: tuple[object, ...]
    reveal_type(args + (1, 2, 3))  # revealed: tuple[object, ...]
    reveal_type(args[0])  # revealed: object

    reveal_type("key" in kwargs)  # revealed: bool
    reveal_type(kwargs.get("key"))  # revealed: object
    reveal_type(kwargs["key"])  # revealed: object
```

## Specializing generic classes explicitly

```py
from typing import Any, Callable, ParamSpec

class OnlyParamSpec[**P1]:
    attr: Callable[P1, None]

class TwoParamSpec[**P1, **P2]:
    attr1: Callable[P1, None]
    attr2: Callable[P2, None]

class TypeVarAndParamSpec[T1, **P1]:
    attr: Callable[P1, T1]

class ParamSpecAndTypeVar[**P1, T1]:
    attr: Callable[P1, T1]
```

Explicit specialization of a generic class involving `ParamSpec` is done by providing either a list
of types, `...`, or another in-scope `ParamSpec`.

```py
reveal_type(OnlyParamSpec[[]]().attr)  # revealed: () -> None
reveal_type(OnlyParamSpec[[int, str]]().attr)  # revealed: (int, str, /) -> None
reveal_type(OnlyParamSpec[...]().attr)  # revealed: (...) -> None

def func[**P2](
    c: Callable[P2, None],
    quoted: OnlyParamSpec["P2"],
    # We can omit the brackets around the parameter list `[OnlyParamSpec["P2"]]`.
    nested: OnlyParamSpec[OnlyParamSpec["P2"]],  # ok
):
    reveal_type(OnlyParamSpec[P2]().attr)  # revealed: (**P2@func) -> None
    reveal_type(quoted.attr)  # revealed: (**P2@func) -> None

P2 = ParamSpec("P2")

# error: [unbound-type-variable] "Type variable `P2` is not bound to any outer generic context"
reveal_type(OnlyParamSpec[P2]().attr)  # revealed: (...) -> None

# error: [invalid-type-arguments] "No type argument provided for required type variable `P1` of class `OnlyParamSpec`"
reveal_type(OnlyParamSpec[()]().attr)  # revealed: (...) -> None
```

We can forward a `ParamSpec` as a whole. Neither `Q.args` nor `Q.kwargs` can stand in for `Q`.

```py
def components[**Q](
    a: OnlyParamSpec[Q.args],  # error: [invalid-type-arguments]
    b: OnlyParamSpec[Q.kwargs],  # error: [invalid-type-arguments]
) -> None: ...
```

For a class with a single `ParamSpec`, we can omit the brackets around the parameter list.
`OnlyParamSpec[tuple[int, ...]]` describes a single parameter of tuple type. Neither a bare
`ParamSpec` nor one of its components can be the tuple's element type.

```py
def tuples[**Q](
    valid: OnlyParamSpec[tuple[int, ...]],  # ok
    bare: OnlyParamSpec[tuple[Q, ...]],  # error: [invalid-type-form] "Bare ParamSpec `Q` is not valid"
    component: OnlyParamSpec[tuple[Q.args, ...]],  # error: [invalid-paramspec]
) -> None: ...
```

Specializing a union of generic classes supports the same `ParamSpec` argument forms.

```py
if input():
    class ConditionalParamSpec[**P]:
        attr: Callable[P, None]

else:
    class ConditionalParamSpec[**P]:
        attr: Callable[P, None]

def conditional_class_paramspec[**P](_: ConditionalParamSpec[P]) -> None: ...
def conditional_class_paramspec_list(_: ConditionalParamSpec[[int, str]]) -> None: ...
```

An explicit tuple expression (unlike an implicit one that omits the parentheses) is also accepted
when the `ParamSpec` is the only type variable. But, this isn't recommended is mainly a fallout of
it having the same AST as the one without the parentheses. Both mypy and Pyright also allow this.

```py
reveal_type(OnlyParamSpec[(int, str)]().attr)  # revealed: (int, str, /) -> None
```

<!-- fmt:off -->

```py
# error: [invalid-syntax]
reveal_type(OnlyParamSpec[]().attr)  # revealed: (...) -> None
```

<!-- fmt:on -->

The square brackets can be omitted when `ParamSpec` is the only type variable

```py
reveal_type(OnlyParamSpec[int, str]().attr)  # revealed: (int, str, /) -> None
reveal_type(OnlyParamSpec[int,]().attr)  # revealed: (int, /) -> None

# Even when there is only one element
reveal_type(OnlyParamSpec[Any]().attr)  # revealed: (Any, /) -> None
reveal_type(OnlyParamSpec[object]().attr)  # revealed: (object, /) -> None
reveal_type(OnlyParamSpec[int]().attr)  # revealed: (int, /) -> None
```

But, they cannot be omitted when there are multiple type variables.

```py
reveal_type(TypeVarAndParamSpec[int, []]().attr)  # revealed: () -> int
reveal_type(TypeVarAndParamSpec[int, [int, str]]().attr)  # revealed: (int, str, /) -> int
reveal_type(TypeVarAndParamSpec[int, [str]]().attr)  # revealed: (str, /) -> int
reveal_type(TypeVarAndParamSpec[int, ...]().attr)  # revealed: (...) -> int
reveal_type(ParamSpecAndTypeVar[[int, str], str]().attr)  # revealed: (int, str, /) -> str

# error: [unbound-type-variable] "Type variable `P2` is not bound to any outer generic context"
reveal_type(TypeVarAndParamSpec[int, P2]().attr)  # revealed: (...) -> int
# error: [invalid-type-arguments] "Type argument for `ParamSpec` must be"
reveal_type(TypeVarAndParamSpec[int, int]().attr)  # revealed: (...) -> int
# error: [invalid-type-arguments] "Type argument for `ParamSpec` must be"
reveal_type(TypeVarAndParamSpec[int, ()]().attr)  # revealed: (...) -> int
# error: [invalid-type-arguments] "Type argument for `ParamSpec` must be"
reveal_type(TypeVarAndParamSpec[int, (int, str)]().attr)  # revealed: (...) -> int
```

Nor can they be omitted when there are more than one `ParamSpec`.

```py
p = TwoParamSpec[[int, str], [int]]()
reveal_type(p.attr1)  # revealed: (int, str, /) -> None
reveal_type(p.attr2)  # revealed: (int, /) -> None

# error: [invalid-type-arguments] "Type argument for `ParamSpec` must be either a list of types, `ParamSpec`, `Concatenate`, or `...`"
# error: [invalid-type-arguments] "Type argument for `ParamSpec` must be either a list of types, `ParamSpec`, `Concatenate`, or `...`"
TwoParamSpec[int, str]
```

Specializing `ParamSpec` type variable using `typing.Any` isn't explicitly allowed by the spec but
both mypy and Pyright allow this and there are usages of this in the wild e.g.,
`staticmethod[Any, Any]`.

```py
reveal_type(TypeVarAndParamSpec[int, Any]().attr)  # revealed: (...) -> int
```

`...` has the same gradual behavior when used as a `ParamSpec` argument in a generic class,
regardless of the variance of the `ParamSpec`.

```py
from typing import Callable

class Command[**P]:
    callback: Callable[P, None]

# confirm that Command is invariant in P
def _(of_int: Command[int], of_bool: Command[bool]) -> None:
    a: Command[int] = of_bool  # error: [invalid-assignment]
    b: Command[bool] = of_int  # error: [invalid-assignment]

# but gradual signature is still assignable in both directions
def _(concrete: Command[[str]], gradual: Command[...]) -> None:
    a: Command[...] = concrete
    b: Command[[str]] = gradual
```

`ParamSpec` specializations in generic classes are compared using the callable parameter relation.
This avoids rejecting wrappers around callbacks that are safe to use with a positional-only callback
protocol.

```py
from collections.abc import Callable
from typing import Final

class Job[**P]:
    target: Final[Callable[P, None]]

    def __init__(self, target: Callable[P, None]) -> None:
        self.target = target

def named(x: int) -> None:
    pass

def defaulted(x: int | None = None) -> None:
    pass

def wrong(x: str) -> None:
    pass

named_job = Job(named)
defaulted_job = Job(defaulted)
wrong_job = Job(wrong)

def takes_int_job(job: Job[[int]]) -> None:
    pass

takes_int_job(named_job)
takes_int_job(defaulted_job)
takes_int_job(wrong_job)  # error: [invalid-argument-type]
```

A fixed `ParamSpec` can contain required parameters. A wrapper around such a callback cannot be used
as a wrapper around a callback that accepts no arguments.

```py
def erase_parameters[**P](job: Job[P]) -> Job[[]]:
    return job  # error: [invalid-explicit-return]
```

The same restriction applies in the other direction when a class consumes callbacks. A consumer of
callbacks with no parameters cannot accept a callback with arbitrary required parameters.

```py
class CallbackConsumer[**P]:
    def consume(self, callback: Callable[P, None]) -> None: ...

def broaden_parameters[**P](consumer: CallbackConsumer[[]]) -> CallbackConsumer[P]:
    return consumer  # error: [invalid-explicit-return]
```

Depending on `Q`, callers of `job.target` may pass `flag="yes"` or omit `flag` entirely. An optional
keyword-only parameter of type `object` or `Any` accepts both calls.

```py
from typing import Any
from ty_extensions._internal import TypeOf

def reserved(*args: Any, flag: bool = False, **kwargs: Any) -> None: ...
def required(*args: Any, flag: Any, **kwargs: Any) -> None: ...
def accepts_object(*args: Any, flag: object = False, **kwargs: Any) -> None: ...
def accepts_any(*args: Any, flag: Any = False, **kwargs: Any) -> None: ...
def check[**Q](job: Job[Q]) -> None:
    reserved_job = Job(reserved)
    a: Job[Q] = reserved_job  # error: [invalid-assignment]
    b: Job[Q] = Job(required)  # error: [invalid-assignment]
    c: Job[Q] = Job(accepts_object)  # ok
    d: Job[Q] = Job(accepts_any)  # ok
    # Q might exclude the flag keyword altogether.
    e: TypeOf[reserved_job] = job  # error: [invalid-assignment]
```

## A reserved keyword in an overload implementation

The first overload forwards `P`, which could accept `return_state="yes"`. The implementation
reserves that keyword for a `bool`.

```py
from typing import Any, overload

class Task[**P]:
    @overload
    # error: [inconsistent-overload-implementation]
    def submit(self: "Task[P]", *args: P.args, **kwargs: P.kwargs) -> None: ...
    @overload
    def submit(self: "Task[P]", *, return_state: bool) -> None: ...
    def submit(self: "Task[P]", *args: Any, return_state: bool = False, **kwargs: Any) -> None: ...
```

## `ParamSpec` cannot specialize a `TypeVar`, and vice versa

A `ParamSpec` is not a valid type argument for a regular `TypeVar`, and vice versa.

```py
from typing import Callable

class OnlyTypeVar[T]:
    attr: T

class TypeVarAndParamSpec[T, **P]:
    attr: Callable[P, T]

def f[**P, T]():
    # snapshot: invalid-type-arguments
    a: OnlyTypeVar[P]

    # snapshot: invalid-type-arguments
    b: TypeVarAndParamSpec[P, [int]]
```

```snapshot
error[invalid-type-arguments]: ParamSpec `P` cannot be used to specialize type variable `T`
  --> src/mdtest_snippet.py:11:20
   |
 9 | def f[**P, T]():
   |         - ParamSpec `P` defined here
10 |     # snapshot: invalid-type-arguments
11 |     a: OnlyTypeVar[P]
   |                    ^
   |
  ::: src/mdtest_snippet.py:3:19
   |
 3 | class OnlyTypeVar[T]:
   |                   - Type variable `T` defined here

error[invalid-type-arguments]: ParamSpec `P` cannot be used to specialize type variable `T`
  --> src/mdtest_snippet.py:14:28
   |
14 |     b: TypeVarAndParamSpec[P, [int]]
   |                            ^
   |
  ::: src/mdtest_snippet.py:6:27
   |
 6 | class TypeVarAndParamSpec[T, **P]:
   |                           - Type variable `T` defined here
 7 |     attr: Callable[P, T]
 8 |
 9 | def f[**P, T]():
   |         - ParamSpec `P` defined here
```

```py
class OnlyParamSpec[**P]:
    attr: Callable[P, None]

# This is fine due to the special case whereby `OnlyParamSpec[T]` is interpreted the same as
# `OnlyParamSpec[[T]]`, due to the fact that `OnlyParamSpec` is only generic over a single
# `ParamSpec` and no other type variables.
def func2[T](c: OnlyParamSpec[T], other: T):
    reveal_type(c.attr)  # revealed: (T@func2, /) -> None

class ParamSpecAndTypeVar[**P, T]:
    attr: Callable[P, T]

# snapshot: invalid-type-arguments
def func3[T](c: ParamSpecAndTypeVar[T, int], other: T): ...
```

```snapshot
error[invalid-type-arguments]: Type argument for `ParamSpec` must be either a list of types, `ParamSpec`, `Concatenate`, or `...`
  --> src/mdtest_snippet.py:28:37
   |
28 | def func3[T](c: ParamSpecAndTypeVar[T, int], other: T): ...
   |                                     ^
```

A `ParamSpec` component cannot specialize a regular `TypeVar`, even when accessed through an alias.

```py
def components[**P]() -> None:
    Args = P.args
    # error: [invalid-type-arguments] "ParamSpec component `P.args` cannot be used to specialize type variable `T`"
    a: OnlyTypeVar[Args]
    # error: [invalid-type-arguments] "ParamSpec component `P.kwargs` cannot be used to specialize type variable `T`"
    b: OnlyTypeVar[P.kwargs]
    # error: [invalid-type-arguments] "ParamSpec component `P.args` cannot be used to specialize type variable `T`"
    c: OnlyTypeVar["P.args"]
```

## Specialization when defaults are involved

```py
from typing import Callable, ParamSpec

class ParamSpecWithDefault1[**P1 = [int, str]]:
    attr: Callable[P1, None]

reveal_type(ParamSpecWithDefault1().attr)  # revealed: (int, str, /) -> None
reveal_type(ParamSpecWithDefault1[int]().attr)  # revealed: (int, /) -> None
```

```py
class ParamSpecWithDefault2[**P1 = ...]:
    attr: Callable[P1, None]

reveal_type(ParamSpecWithDefault2().attr)  # revealed: (...) -> None
reveal_type(ParamSpecWithDefault2[int, str]().attr)  # revealed: (int, str, /) -> None
```

```py
class ParamSpecWithDefault3[**P1, **P2 = P1]:
    attr1: Callable[P1, None]
    attr2: Callable[P2, None]

# `P1` hasn't been specialized, so it defaults to `...` gradual form
p1 = ParamSpecWithDefault3()
reveal_type(p1.attr1)  # revealed: (...) -> None
reveal_type(p1.attr2)  # revealed: (...) -> None

p2 = ParamSpecWithDefault3[[int, str]]()
reveal_type(p2.attr1)  # revealed: (int, str, /) -> None
reveal_type(p2.attr2)  # revealed: (int, str, /) -> None

p3 = ParamSpecWithDefault3[[int], [str]]()
reveal_type(p3.attr1)  # revealed: (int, /) -> None
reveal_type(p3.attr2)  # revealed: (str, /) -> None

class ParamSpecWithDefault4[**P1 = [int, str], **P2 = P1]:
    attr1: Callable[P1, None]
    attr2: Callable[P2, None]

p1 = ParamSpecWithDefault4()
reveal_type(p1.attr1)  # revealed: (int, str, /) -> None
reveal_type(p1.attr2)  # revealed: (int, str, /) -> None

p2 = ParamSpecWithDefault4[[int]]()
reveal_type(p2.attr1)  # revealed: (int, /) -> None
reveal_type(p2.attr2)  # revealed: (int, /) -> None

p3 = ParamSpecWithDefault4[[int], [str]]()
reveal_type(p3.attr1)  # revealed: (int, /) -> None
reveal_type(p3.attr2)  # revealed: (str, /) -> None

P2 = ParamSpec("P2")

# error: [invalid-generic-class] "Default of `P1` cannot reference out-of-scope type variable `P2`"
class ParamSpecWithDefault5[**P1 = P2]:
    attr: Callable[P1, None]
```

## Semantics

Most of these test cases are adopted from the
[typing documentation on `ParamSpec` semantics](https://typing.python.org/en/latest/spec/generics.html#semantics).

### Parameter lists inferred from consumers

A consumer of a callback supplies an upper bound on the callback's parameter list.

```py
from typing import Callable

def from_consumer[**P](consumer: Callable[[Callable[P, None]], None]) -> Callable[P, None]:
    raise NotImplementedError

def consume(callback: Callable[[int], None]) -> None: ...

reveal_type(from_consumer(consume))  # revealed: (int, /) -> None
```

A callback and a consumer can bound the same parameter list from opposite directions.

```py
def between[**P](callback: Callable[P, None], consumer: Callable[[Callable[P, None]], None]) -> Callable[P, None]:
    return callback

def accepts_object(value: object, /) -> None: ...
def accepts_str(value: str, /) -> None: ...

reveal_type(between(accepts_object, consume))  # revealed: (value: object, /) -> None
between(accepts_str, consume)  # error: [invalid-argument-type]

def consumer_first[**P](consumer: Callable[[Callable[P, None]], None], callback: Callable[P, None]) -> Callable[P, None]:
    return callback

reveal_type(consumer_first(consume, accepts_object))  # revealed: (value: object, /) -> None
```

Consumers of different signatures produce a callback that supports calls using either signature.

```py
from typing import Concatenate

def combine[**P](left: Callable[[Callable[P, None]], None], right: Callable[[Callable[P, None]], None]) -> Callable[P, bytes]:
    raise NotImplementedError

def text(callback: Callable[[str], None]) -> None: ...
def empty(callback: Callable[[], None]) -> None: ...

callback = combine(consume, text)
reveal_type(callback(1))  # revealed: bytes
reveal_type(callback("text"))  # revealed: bytes
# error: [invalid-argument-type]
# error: [invalid-argument-type]
callback(None)

with_empty = combine(consume, empty)
reveal_type(with_empty())  # revealed: bytes
reveal_type(with_empty(1))  # revealed: bytes
```

A `ParamSpec` wrapper preserves the combined callable's supported signatures.

```py
def preserve[**P](callback: Callable[P, bytes]) -> Callable[P, bytes]:
    return callback

reveal_type(callback)  # revealed: ((int, /) -> bytes) & ((str, /) -> bytes)
preserved = preserve(callback)
reveal_type(preserved)  # revealed: ((int, /) -> bytes) & ((str, /) -> bytes)
preserved(1)
preserved("text")
```

`twice` returns a function that ignores its arguments and returns the original callback.

```py
def twice[**P](f: Callable[P, bytes]) -> Callable[P, Callable[P, bytes]]:
    return lambda *args, **kwargs: f

g = twice(callback)
reveal_type(g(1)(2))  # revealed: bytes
reveal_type(g("a")("b"))  # revealed: bytes

# TODO: The returned callback should accept either argument type regardless of the first call.
g(1)("b")  # error: [invalid-argument-type]
g("a")(2)  # error: [invalid-argument-type]
```

A `Concatenate` prefix is required for every signature in the result.

```py
def prefixed[**P](
    left: Callable[[Callable[P, None]], None], right: Callable[[Callable[P, None]], None]
) -> Callable[Concatenate[bytes, P], str]:
    raise NotImplementedError

callback = prefixed(consume, text)
reveal_type(callback(b"prefix", 1))  # revealed: str
reveal_type(callback(b"prefix", "text"))  # revealed: str
# error: [invalid-argument-type]
# error: [invalid-argument-type]
# error: [invalid-argument-type]
callback(None, 1)
```

A callback in a `Concatenate` prefix must accept calls from both consumers.

```py
def with_callback[**P](
    left: Callable[[Callable[P, None]], None], right: Callable[[Callable[P, None]], None]
) -> Callable[Concatenate[Callable[P, None], P], None]:
    def run(callback: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> None:
        left(callback)
        right(callback)
    return run

run = with_callback(consume, text)
run(accepts_object, 1)  # ok
# error: [invalid-argument-type] "Argument is incorrect: Expected `((int, /) -> None) & ((str, /) -> None)`, found `def accepts_str(value: str, /) -> None`"
# error: [invalid-argument-type] "Argument is incorrect: Expected `((int, /) -> None) & ((str, /) -> None)`, found `def accepts_str(value: str, /) -> None`"
# error: [invalid-argument-type] "Argument is incorrect: Expected `int`, found `Literal["text"]`"
run(accepts_str, "text")
```

When we infer `P` from both consumers, the inner and outer calls can use different signatures.

```py
def nested[**P](
    left: Callable[[Callable[P, None]], None], right: Callable[[Callable[P, None]], None]
) -> Callable[P, Callable[P, None]]:
    raise NotImplementedError

inner = nested(consume, text)(1)
reveal_type(inner)  # revealed: ((int, /) -> None) & ((str, /) -> None)
inner("text")  # ok
```

### Type variable variance alongside a parameter list

A captured parameter list does not change how other type variables follow variance.

```py
from typing import Callable

class Consumer[V]:
    def consume(self, value: V) -> None: ...

def use[**P, T](shape: Callable[P, None], consumer: Consumer[Callable[[T], None]], value: T) -> T:
    return value

def empty() -> None: ...
def _(consumer: Consumer[Callable[[object], None]]):
    reveal_type(use(empty, consumer, 1))  # revealed: object
```

### Return context respects a callback's parameter type

The declared result allows `list[object]`, but the callback only accepts `int`.

```py
from typing import Callable, Concatenate, Sequence

def f[T, U, **P](callback: Callable[Concatenate[T, P], None], x: U) -> tuple[list[T], list[U]]:
    raise NotImplementedError

def takes_int(x: int) -> None: ...

result: tuple[list[object] | list[int], list[str] | Sequence[int]] = f(takes_int, 0)
reveal_type(result)  # revealed: tuple[list[int], list[int]]
```

### Parameter lists inferred from callback collections

Callbacks in one iterable must share a parameter list.

TODO: We reject incomparable signatures until we can construct their common parameter list.

When no common signature is inferred, the first parameter list supplies the result type.

```py
from typing import Callable, Iterable

def combine[**P](callbacks: Iterable[Callable[P, int]]) -> Callable[P, list[int]]:
    def both(*args: P.args, **kwargs: P.kwargs) -> list[int]:
        return [callback(*args, **kwargs) for callback in callbacks]
    return both

def left(x: int, y: object, /) -> int:
    return x

def right(x: object, y: int, /) -> int:
    return y

combine([left, right])  # error: [invalid-argument-type]
combine([right, left])  # error: [invalid-argument-type]
reveal_type(combine([left, left]))  # revealed: (x: int, y: object, /) -> list[int]
```

### Inferring a parameter list from one arm of a union

The callable arm determines the parameter list. The `int` arm places no constraints on it.

```py
from typing import Callable

def require_callback[**P, R](value: Callable[P, R] | int) -> Callable[P, R]:
    if isinstance(value, int):
        raise TypeError
    return value

def check[**P](concrete: Callable[[str], bool] | int, forwarded: Callable[P, bool] | int):
    callback = require_callback(concrete)
    reveal_type(callback)  # revealed: (str, /) -> bool
    callback(1)  # error: [invalid-argument-type]
    reveal_type(require_callback(forwarded))  # revealed: (**P@check) -> bool
```

### Inferring a shared parameter list in a type guard

Both arms of the union share `P`. Preserving it lets `TypeIs` distinguish the callable with the
extra parameter in both branches.

```py
from typing import Callable, Concatenate, TypeIs

def has_int[**P](
    f: Callable[Concatenate[int, P], bool] | Callable[P, bool],
) -> TypeIs[Callable[Concatenate[int, P], bool]]:
    raise NotImplementedError

def check[**P](f: Callable[Concatenate[int, P], bool] | Callable[P, bool]):
    if has_int(f):
        reveal_type(f)  # revealed: (int, /, *args: P@check.args, **kwargs: P@check.kwargs) -> bool
    else:
        # revealed: ((**P@check) -> bool) & ~((int, /, *args: P@check.args, **kwargs: P@check.kwargs) -> bool)
        reveal_type(f)
```

### Repeated parameter lists retain outer variables

A concrete parameter list cannot satisfy an arbitrary enclosing `ParamSpec`.

The first parameter list is retained here too, including an enclosing `ParamSpec`.

```py
from typing import Callable

def combine[**P](left: Callable[P, None], right: Callable[P, None]) -> Callable[P, None]:
    return left

def integer(value: int, /) -> None: ...
def generic[**Q](callback: Callable[Q, None]):
    # error: [invalid-argument-type]
    # revealed: (**Q@generic) -> None
    reveal_type(combine(callback, integer))
    # error: [invalid-argument-type]
    # revealed: (value: int, /) -> None
    reveal_type(combine(integer, callback))
```

Argument checking reports both the incompatible callback and the invalid forwarded argument.

```py
def forward[**P](left: Callable[P, None], right: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> None:
    left(*args, **kwargs)
    right(*args, **kwargs)

def generic[**Q](callback: Callable[Q, None]):
    # TODO: The `Q@generic.args` diagnostic selects the wrong callable (`integer`).
    # This requirement comes from `callback`.
    # snapshot: invalid-argument-type
    # error: [missing-argument]
    # snapshot: invalid-argument-type
    forward(callback, integer, "foo")
```

```snapshot
error[invalid-argument-type]: Argument to function `forward` is incorrect
  --> src/mdtest_snippet.py:24:23
   |
24 |     forward(callback, integer, "foo")
   |                       ^^^^^^^ Expected `(**Q@generic) -> None`, found `def integer(value: int, /) -> None`
info: Function defined here
  --> src/mdtest_snippet.py:14:5
   |
14 | def forward[**P](left: Callable[P, None], right: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> None:
   |     ^^^^^^^                               ------------------------ Parameter declared here

error[invalid-argument-type]: Argument to function `forward` is incorrect
  --> src/mdtest_snippet.py:24:32
   |
24 |     forward(callback, integer, "foo")
   |                                ^^^^^ Expected `Q@generic.args`, found `Literal["foo"]`
info: Function defined here
 --> src/mdtest_snippet.py:6:5
  |
6 | def integer(value: int, /) -> None: ...
  |     ^^^^^^^ ---------- Parameter declared here
```

### Repeated parameter lists in forwarded calls

Incomparable callbacks are rejected even when the forwarded arguments satisfy both signatures.

```py
from typing import Callable

def forward[**P](left: Callable[P, None], right: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> None:
    left(*args, **kwargs)
    right(*args, **kwargs)

def left(x: int, y: object, /) -> None: ...
def right(x: object, y: int, /) -> None: ...

# TODO: no error as the common parameter list would be `(int, int, /)`.
forward(left, right, 1, 1)  # error: [invalid-argument-type]
# TODO: no error as the common parameter list would be `(int, int, /)`.
forward(right, left, 1, 1)  # error: [invalid-argument-type]
forward(left, right, 1, "bad")  # error: [invalid-argument-type]
# error: [invalid-argument-type]
forward(left, right, "bad", 1)  # error: [invalid-argument-type]
# error: [invalid-argument-type]
# error: [missing-argument]
forward(left, right, 1)
```

Optional keyword parameters still require a common parameter list to be inferred.

```py
def left(*, value: int | str = 0) -> None: ...
def right(*, value: int | bytes = 0) -> None: ...

# TODO: no error as the common parameter list would be `(*, value: int = 0)`.
forward(left, right)  # error: [invalid-argument-type]
# TODO: no error as the common parameter list would be `(*, value: int = 0)`.
forward(left, right, value=1)  # error: [invalid-argument-type]
forward(left, right, value="bad")  # error: [invalid-argument-type]
# error: [invalid-argument-type]
forward(left, right, value=b"bad")  # error: [invalid-argument-type]
```

### Deferring a call to an overloaded callback

Without a default, only the overload that can return `None` applies to the deferred lookup.

```py
from typing import Callable, Concatenate, overload

@overload
def lookup(key: str, /) -> str | None: ...
@overload
def lookup(key: str, default: str, /) -> str: ...
def lookup(key: str, default: str | None = None, /) -> str | None:
    return default

def defer[**P, R](fn: Callable[Concatenate[str, P], R], /, *args: P.args, **kwargs: P.kwargs) -> Callable[[], R]:
    return lambda: fn("missing", *args, **kwargs)

reveal_type(defer(lookup)())  # revealed: str | None
```

The same applies to a bound method such as `dict.get`.

```py
values: dict[str, str] = {}
reveal_type(defer(values.get)())  # revealed: str | None
```

### Binding a prefix of an overloaded callback

After binding `n`, the callback still accepts `x` when its type is `Any` or omitted.

```py
from typing import Any, Callable, Concatenate, overload

def bind[**P](f: Callable[Concatenate[int, P], None]) -> Callable[P, None]:
    return lambda *args, **kwargs: f(0, *args, **kwargs)

@overload
def explicit(n: int, x: Any, /) -> None: ...
@overload
def explicit(n: int, /) -> None: ...
def explicit(n: int, x: object = None, /) -> None: ...

bind(explicit)(1)  # ok

@overload
def unannotated(n: int, x, /) -> None: ...
@overload
def unannotated(n: int, /) -> None: ...
def unannotated(n: int, x: object = None, /) -> None: ...

bind(unannotated)(1)  # ok
```

With `object`, both signatures are preserved.

```py
@overload
def concrete(n: int, x: object, /) -> None: ...
@overload
def concrete(n: int, /) -> None: ...
def concrete(n: int, x: object = None, /) -> None: ...

bound = bind(concrete)
bound()  # ok
bound(1)  # ok
```

### Combined parameter lists with gradual forwarding

A gradual second callback preserves the first callback's requirements and supplies the return type.

```py
from typing import Callable

def forward[**P, R](left: Callable[P, None], right: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    left(*args, **kwargs)
    return right(*args, **kwargs)

def integer(value: int, /) -> None: ...
def check(gradual: Callable[..., str]) -> None:
    reveal_type(forward(integer, gradual, 1))  # revealed: str
    forward(integer, gradual, "bad")  # error: [invalid-argument-type]
    forward(integer, gradual)  # error: [missing-argument]
```

### Shared parameter lists provide argument context

Comparable signatures provide a shared parameter list and context for a forwarded container literal.

```py
from typing import Callable, TypedDict

class Item(TypedDict):
    name: str

def forward[**P](left: Callable[P, None], right: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> None:
    left(*args, **kwargs)
    right(*args, **kwargs)

def left(items: list[Item], kind: int | str, /) -> None: ...
def right(items: list[Item], kind: int, /) -> None: ...

forward(left, right, [{"name": "item"}], 1)
forward(right, left, [{"name": "item"}], 1)
```

### Combined parameter lists in partial applications

Partial application does not yet preserve intersected parameter lists inferred from callback
consumers.

```py
from functools import partial
from typing import Callable

def invoke[**P](
    left: Callable[[Callable[P, None]], None],
    right: Callable[[Callable[P, None]], None],
    /,
    *args: P.args,
    **kwargs: P.kwargs,
) -> None: ...
def integer(callback: Callable[[int], None]) -> None: ...
def text(callback: Callable[[str], None]) -> None: ...

callback = partial(invoke, integer, text)
# TODO: Preserve both captured parameter lists in the partial.
reveal_type(callback)  # revealed: partial[Unknown]
callback(1)  # ok
callback("text")  # ok
# TODO: error: [invalid-argument-type]
callback(None)
```

### Repeated parameter lists from generic instances

Inference from concrete and gradual parameter lists currently falls back to the first one.

A concrete callable followed by a gradual instance keeps its own parameter list.

```py
from typing import Callable

class Callback[**P]:
    def __call__(self, *args: P.args, **kwargs: P.kwargs) -> None: ...

def instances[**P](left: Callback[P], right: Callback[P]) -> Callback[P]:
    return left

def instance_first[**P](left: Callback[P], right: Callable[P, None]) -> Callback[P]:
    return left

def callable_first[**P](left: Callable[P, None], right: Callback[P]) -> Callable[P, None]:
    return left

def integer(value: int, /) -> None: ...
def anything(value: object, /) -> None: ...
def _(concrete: Callback[[int]], gradual: Callback[...]) -> None:
    callback = instances(concrete, gradual)
    reveal_type(callback)  # revealed: Callback[(int, /)]
    callback(1)  # ok
    callback("bad")  # error: [invalid-argument-type]

    callback = instances(gradual, concrete)
    # TODO: Callback[(int, /)]
    reveal_type(callback)  # revealed: Callback[(...)]
    callback(1)  # ok
    # TODO: error: [invalid-argument-type]
    callback("bad")  # ok

    reveal_type(instance_first(concrete, anything))  # revealed: Callback[(int, /)]
    # revealed: (value: int, /) -> None
    reveal_type(callable_first(integer, gradual))
```

### Empty parameter lists override defaults

A missing callback uses the default parameter list. An explicit empty parameter list remains empty.

```py
from typing import Callable

class OptionalCallback[**P = [int]]:
    callback: Callable[P, None]

    def __init__(self, callback: Callable[P, None] | None = None) -> None: ...

def empty() -> None: ...

reveal_type(OptionalCallback().callback)  # revealed: (int, /) -> None
reveal_type(OptionalCallback(empty).callback)  # revealed: () -> None
OptionalCallback(empty).callback()
OptionalCallback(empty).callback(1)  # error: [too-many-positional-arguments]
```

### Return type change using `ParamSpec` once

```py
from typing import Callable

def converter[**P](func: Callable[P, int]) -> Callable[P, bool]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> bool:
        func(*args, **kwargs)
        return True
    return wrapper

def f1(x: int, y: str) -> int:
    return 1

# This should preserve all the information about the parameters of `f1`
f2 = converter(f1)

reveal_type(f2)  # revealed: (x: int, y: str) -> bool

reveal_type(f1(1, "a"))  # revealed: int
reveal_type(f2(1, "a"))  # revealed: bool

# As it preserves the parameter kinds, the following should work as well
reveal_type(f2(1, y="a"))  # revealed: bool
reveal_type(f2(x=1, y="a"))  # revealed: bool
reveal_type(f2(y="a", x=1))  # revealed: bool

# error: [missing-argument] "No argument provided for required parameter `y`"
f2(1)
# error: [invalid-argument-type] "Argument is incorrect: Expected `int`, found `Literal["a"]`"
f2("a", "b")
```

The `converter` function act as a decorator here:

```py
@converter
def f3(x: int, y: str) -> int:
    return 1

reveal_type(f3)  # revealed: (x: int, y: str) -> bool

reveal_type(f3(1, "a"))  # revealed: bool
reveal_type(f3(x=1, y="a"))  # revealed: bool
reveal_type(f3(1, y="a"))  # revealed: bool
reveal_type(f3(y="a", x=1))  # revealed: bool

# error: [missing-argument] "No argument provided for required parameter `y`"
f3(1)
# error: [invalid-argument-type] "Argument is incorrect: Expected `int`, found `Literal["a"]`"
f3("a", "b")
```

Parameter kinds, defaults, and variadic annotations survive return-type changes.

```py
def shaped(value: int, /, label: str = "x", *, enabled: bool = False) -> int:
    return value

def variadic(*args: int, **kwargs: str) -> int:
    return 1

reveal_type(converter(variadic))  # revealed: (*args: int, **kwargs: str) -> bool

wrapped = converter(shaped)
# revealed: (value: int, /, label: str = "x", *, enabled: bool = False) -> bool
reveal_type(wrapped)
wrapped(1)
wrapped(1, label="label", enabled=True)
wrapped(1, enabled="yes")  # error: [invalid-argument-type]
wrapped()  # error: [missing-argument]
```

### Prefer the declared parameter list

We prefer the declared parameter list of a `ParamSpec` when it is compatible with the callback's
inferred parameter list:

```py
from typing import Callable

class Callback[**P]:
    def __init__(self, callback: Callable[P, None]) -> None: ...

def accepts_object(value: object, /) -> None: ...

x1 = Callback(accepts_object)
reveal_type(x1)  # revealed: Callback[(value: object, /)]

x2: Callback[[int]] = Callback(accepts_object)
reveal_type(x2)  # revealed: Callback[(int, /)]
```

If the parameter lists are incompatible, we ignore the declared type in the invalid assignment
diagnostic:

```py
def no_args() -> None: ...

# error: [invalid-assignment] "Object of type `Callback[()]` is not assignable to `Callback[(int, /)]`"
x3: Callback[[int]] = Callback(no_args)
reveal_type(x3)  # revealed: Callback[(int, /)]
```

When no argument constrains the `ParamSpec`, the declared type supplies its parameter list:

```py
def make[**P]() -> Callback[P]:
    raise NotImplementedError

reveal_type(make())  # revealed: Callback[(...)]

x4: Callback[[int, str]] = make()
reveal_type(x4)  # revealed: Callback[(int, str, /)]
```

### Preserve callback parameters in nested calls

The outer call checks forwarded arguments against the inferred parameter list of the wrapped
callback:

```py
from typing import Callable

def wrap[**P](callback: Callable[P, None]) -> Callable[P, None]:
    return callback

def accept[**P](callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> None: ...
def no_args() -> None: ...

reveal_type(wrap(no_args))  # revealed: () -> None

accept(wrap(no_args))  # ok
accept(wrap(no_args), 1)  # error: [too-many-positional-arguments]
```

Keyword-only parameters are also preserved:

```py
def keyword_only(*, value: int) -> None: ...

accept(wrap(keyword_only), value=1)
accept(wrap(keyword_only), value="incorrect")  # error: [invalid-argument-type]
```

### Inferring lambda parameters through nested calls

When the outer call leaves the callback's parameter list unspecified, the lambda parameter remains
unknown.

```py
from typing import Callable, Concatenate

def wrap[**P](callback: Callable[P, object]) -> Callable[P, object]:
    return callback

def register[**P](callback: Callable[P, object]) -> None: ...

register(wrap(lambda x: chr(reveal_type(x))))  # revealed: Unknown
```

A fixed prefix still supplies types for the corresponding lambda parameters.

```py
def register_prefixed[**P](callback: Callable[Concatenate[int, P], object]) -> None: ...

# revealed: tuple[int, Unknown, Unknown]
register_prefixed(wrap(lambda x, y, z: reveal_type((x, y, z))))
```

### Immediate literal forwarding

A literal unpack can supply several arguments to a forwarded `ParamSpec`. The wrapped callable
checks their individual types and argument count.

```py
from typing import Callable

def forward[**P, R](callback: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return callback(*args, **kwargs)

def target(x: int, y: int) -> int:
    return x + y

reveal_type(forward(target, *[1, 2]))  # revealed: int
reveal_type(forward(target, **{"x": 1, "y": 2}))  # revealed: int
forward(target, *[1])  # error: [missing-argument]
forward(target, **{"x": 1, "y": "wrong"})  # error: [invalid-argument-type]
```

A positional unpack can supply the callback and some or all of its arguments.

```py
def write(x: int, y: str) -> None: ...

forward(*(write, 1, "ok"))  # ok
forward(*(write, 1), "ok")  # ok
forward(*[write, 1, "ok"])  # ok
forward(*(write, 1, 2))  # error: 9 [invalid-argument-type] "Expected `str`"
forward(*(write, 1), 2)  # snapshot: invalid-argument-type
```

```snapshot
error[invalid-argument-type]: Argument to function `forward` is incorrect
  --> src/mdtest_snippet.py:19:22
   |
19 | forward(*(write, 1), 2)  # snapshot: invalid-argument-type
   |                      ^ Expected `str`, found `Literal[2]`
info: Function defined here
  --> src/mdtest_snippet.py:13:5
   |
13 | def write(x: int, y: str) -> None: ...
   |     ^^^^^         ------ Parameter declared here
```

When a variable-length segment follows the callback, we check its element type and any fixed
arguments after it.

```py
def check_words(words: tuple[str, ...]):
    forward(*(write, *words))  # error: [invalid-argument-type] "Expected `int`, found `str`"

def check_parts[*Ts](callback: Callable[[*Ts, str], None], values: tuple[*Ts]):
    forward(*(callback, *values, "ok"))  # ok
    forward(*(callback, *values, 2))  # error: [invalid-argument-type] "Expected `str`"
```

Here `0` is either the callback or an argument to a callback that takes none.

```py
def check_callbacks(callbacks: tuple[Callable[[], None], ...]):
    forward(*(*callbacks, 0))  # error: [invalid-argument-type]
```

A dictionary can supply both a wrapper parameter and arguments to forward. The wrapper checks its
own parameter and forwards only the remaining keys.

```py
def forward_prefix[**P, R](callback: Callable[P, R], prefix: int, *args: P.args, **kwargs: P.kwargs) -> R:
    return callback(*args, **kwargs)

reveal_type(forward_prefix(target, **{"prefix": 0, "x": 1, "y": 2}))  # revealed: int
reveal_type(forward_prefix(target, **{"prefix": 0, "x": 1}, y=2))  # revealed: int
forward_prefix(target, **{"prefix": "wrong", "x": 1, "y": 2})  # error: [invalid-argument-type]
forward_prefix(target, **{"prefix": 0, "x": 1, "y": "wrong"})  # error: [invalid-argument-type]
```

### Forwarding part of an unpacked tuple from a method

The bound method takes the callback and tag from the tuple. The remaining value fills the callback's
first parameter, so its second parameter provides the type context for the list.

```py
from typing import Callable

class Runner:
    def run[**P](self, callback: Callable[P, None], tag: object, /, *args: P.args, **kwargs: P.kwargs) -> None:
        callback(*args, **kwargs)

def consume(value: int, items: list[object]) -> None: ...

Runner().run(*(consume, None, 1), reveal_type([1]))  # revealed: list[object]
```

Each tuple must supply arguments that match an overload after the method takes its tag. A trailing
argument can fill a different parameter for each tuple length.

```py
from typing import overload

@overload
def pair(x: int, y: int = 0) -> None: ...
@overload
def pair(x: str, y: str) -> None: ...
def pair(x, y=0) -> None: ...
def check(
    matching: tuple[None, int, int] | tuple[None, str, str],
    mixed: tuple[None, int, int] | tuple[None, str, int],
    varying: tuple[None] | tuple[None, int],
):
    Runner().run(pair, *matching)  # ok
    Runner().run(pair, *mixed)  # error: 24 [invalid-argument-type]
    Runner().run(pair, *varying)  # error: [missing-argument]
    Runner().run(pair, *varying, 1)  # ok
    Runner().run(pair, *varying, "bad")  # error: 34 [invalid-argument-type]
```

### Preserve an unpacked required suffix

A `ParamSpec` preserves a named positional prefix and the required suffix of an unpacked variadic
parameter when inferring a callback signature.

```py
from typing import Callable

def preserve[**P](callback: Callable[P, None]) -> Callable[P, None]:
    return callback

def named_prefix_and_suffix(name: int, *args: *tuple[*tuple[int, ...], int]) -> None: ...

# TODO: Preserve the unpacked tuple instead of exposing synthetic comparison parameters.
# Should reveal `(name: int, *args: *tuple[*tuple[int, ...], int]) -> None`.
reveal_type(preserve(named_prefix_and_suffix))  # revealed: (name: int, *args: int, int, /) -> None
```

### Return type change using the same `ParamSpec` multiple times

A wrapper that calls both callbacks accepts only arguments valid for both and returns `bool`.

```py
from typing import Callable

def multiple[**P](func1: Callable[P, int], func2: Callable[P, int]) -> Callable[P, bool]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> bool:
        func1(*args, **kwargs)
        func2(*args, **kwargs)
        return True
    return wrapper
```

As per the spec,

> A user may include the same `ParamSpec` multiple times in the arguments of the same function, to
> indicate a dependency between multiple arguments. In these cases a type checker may choose to
> solve to a common behavioral supertype (i.e. a set of parameters for which all of the valid calls
> are valid in both of the subtypes), but is not obligated to do so.

Callbacks with no common valid call are rejected.

We also reject some callbacks with shared valid calls when we cannot infer their common signature.

Callbacks with differently named positional-or-keyword parameters can still share positional calls.

Both callbacks accept `(1, "text")`, so their common parameter list is `(int, str, /)`.

```py
def xy(x: int, y: str) -> int:
    return 1

def yx(y: int, x: str) -> int:
    return 2

reveal_type(multiple(xy, xy))  # revealed: (x: int, y: str) -> bool

# TODO: Accept this call and reveal `(int, str, /) -> bool`.
# error: [invalid-argument-type]
# revealed: (x: int, y: str) -> bool
reveal_type(multiple(xy, yx))
```

We cannot yet infer the empty common signature of these optional keyword-only parameter lists.

```py
def keyword_only_with_default_1(*, x: int = 42) -> int:
    return 1

def keyword_only_with_default_2(*, y: int = 42) -> int:
    return 2

# TODO: Accept this call and reveal `() -> bool`.
# error: [invalid-argument-type]
# revealed: (*, x: int = 42) -> bool
reveal_type(multiple(keyword_only_with_default_1, keyword_only_with_default_2))
```

Different required keyword-only parameters have no common valid call and are rejected.

```py
def keyword_only1(*, x: int) -> int:
    return 1

def keyword_only2(*, y: int) -> int:
    return 2

# error: [invalid-argument-type]
# revealed: (*, x: int) -> bool
reveal_type(multiple(keyword_only1, keyword_only2))
```

Both callbacks constrain `P`. Comparable signatures simplify regardless of argument order.

Incompatible parameter kinds are rejected.

```py
def integer(value: int, /) -> int:
    return value

def anything(value: object, /) -> int:
    return 1

def keyword(*, value: int) -> int:
    return value

reveal_type(multiple(integer, anything))  # revealed: (value: int, /) -> bool
reveal_type(multiple(anything, integer))  # revealed: (value: int, /) -> bool
# error: [invalid-argument-type]
# revealed: (value: int, /) -> bool
reveal_type(multiple(integer, keyword))
```

Return types are inferred independently of the combined parameter-list constraints.

```py
def returning[**P, R](left: Callable[P, int], right: Callable[P, R]) -> Callable[P, R]:
    return right

def returns_str(value: object, /) -> str:
    return ""

reveal_type(returning(integer, returns_str))  # revealed: (value: int, /) -> str
```

### Constructors of user-defined generic class on `ParamSpec`

```py
from typing import Callable

class C[**P]:
    f: Callable[P, int]

    def __init__(self, f: Callable[P, int]) -> None:
        self.f = f

# Note that the return type must match exactly, since C is invariant on the return type of C.f.
def f(x: int, y: str) -> int:
    return True

c = C(f)
reveal_type(c.f)  # revealed: (x: int, y: str) -> int
```

### Generic constructors with bounded return types

A class object can be passed as a callable that constructs instances. `Factory` takes no constructor
arguments, but its instances have a generic, writable `value` attribute:

```py
class Factory[T]:
    value: T
```

The `construct` helper captures a callable's parameters in `P`, forwards its arguments, and returns
the resulting instance. The bound on `R` requires that instance to be assignable to
`Factory[object]`:

```py
from typing import Callable

def construct[**P, R: Factory[object]](factory: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return factory(*args, **kwargs)
```

`P` captures an empty parameter list, so the forwarded call supplies no information for `T`.

```py
# `R` is bounded by `Factory[object]`, and since `Factory` is invariant, no other fully static
# specialization of `Factory` can satisfy that bound.
reveal_type(construct(Factory))  # revealed: Factory[object]
```

Two arguments can capture the same generic constructor with different return bounds:

```py
def pair[**P, **Q, First: Factory[int], Second: Factory[str]](
    first: Callable[P, First], second: Callable[Q, Second]
) -> tuple[First, Second]:
    raise NotImplementedError

reveal_type(pair(Factory, Factory))  # revealed: tuple[Factory[int], Factory[str]]
```

### Class method with a generic callable receiver

A class method's receiver can be a generic callable whose parameters are captured by a `ParamSpec`.

```py
from typing import Callable

class Protocol: ...

class Factory[P: Protocol]:
    @classmethod
    def for_protocol[**Params, R: "Factory[Protocol]"](cls: Callable[Params, R], protocol: Callable[[], P]) -> "Factory[P]":
        raise NotImplementedError

Factory.for_protocol(Protocol)  # ok
```

### Inferring the result of a callback that forwards arguments

`run` passes a function returning `int` to its callback. The callback's own return type determines
the result of `run`, even when the function's parameter list is gradual.

```py
from typing import Callable

def run[R](callback: Callable[[Callable[..., int]], R]) -> R:
    return callback(lambda: 1)

def stringify[**P](fn: Callable[P, int], /, *args: P.args, **kwargs: P.kwargs) -> str:
    return str(fn(*args, **kwargs))

reveal_type(run(stringify))  # revealed: str
```

When the callback returns the function's result directly, `T` specializes to `int`.

```py
def invoke[**P, T](fn: Callable[P, T], /, *args: P.args, **kwargs: P.kwargs) -> T:
    return fn(*args, **kwargs)

reveal_type(run(invoke))  # revealed: int
```

### A factory and its callbacks share a parameter list

`register` requires the factory and its callbacks to accept the same arguments. Since `empty` takes
no arguments, `P` is empty and `T` specializes to `Callable[[], int]`.

```py
from typing import Callable

type Factory[**P] = Callable[P, list[Callable[P, int]]]

def register[**P](factory: Factory[P]) -> Factory[P]:
    return factory

@register
def empty[T]() -> list[T]:
    return []

reveal_type(empty())  # revealed: list[() -> int]
```

For a factory with a required generic parameter, the argument determines the parameter type of each
returned callback.

```py
@register
def empty_for[K, T](key: K) -> list[T]:
    return []

reveal_type(empty_for(1))  # revealed: list[(key: int) -> int]
empty_for()  # error: [missing-argument]
```

### A decorator's unsolved parameter list

The parameter list of `identity` is local to that function. When there is no callback to specialize
it, ty infers `Unknown` for the result of `return_type_of(identity)`.

```py
from typing import Callable

def identity[**P](f: Callable[P, str]) -> Callable[P, str]:
    return f

def return_type_of[R](f: Callable[..., R]) -> R:
    raise NotImplementedError

reveal_type(return_type_of(identity))  # revealed: Unknown
```

Since `Word` always denotes `str`, its parameter list has no effect on the result.

```py
type Word[**P] = str

def word[**P](f: Callable[P, str]) -> Word[P]:
    return "word"

reveal_type(return_type_of(word))  # revealed: str
```

### Returning the result of a forwarded generic call

The forwarded argument specializes the identity function's `T`. The result keeps its type when
stored in a local variable.

```py
from collections.abc import Callable

def invoke[**P, R](fn: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return fn(*args, **kwargs)

def identity[T](x: T) -> T:
    return x

items: list[int] = [invoke(identity, 1)]  # ok
value = invoke(identity, 1)
reveal_type(value)  # revealed: Literal[1]
good: int = value  # ok
bad: str = invoke(identity, 1)  # error: [invalid-assignment]
wrong: list[str] = [value]  # error: [invalid-assignment]
```

When `T` occurs in an invariant position, the forwarded call promotes the literal just like a direct
call.

```py
def boxed[T](x: T) -> list[T]:
    return [x]

reveal_type(invoke(boxed, 1))  # revealed: list[int]
nested: list[list[int]] = [invoke(boxed, 1)]  # ok
wide: list[object] = invoke(boxed, 1)  # ok
```

If the wrapper also returns the callback, it remains generic.

```py
def both[**P, R](fn: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> tuple[Callable[P, R], R]:
    return fn, fn(*args, **kwargs)

kept, _ = both(identity, 1)
reveal_type(kept("ok"))  # revealed: Literal["ok"]
```

A variable-length unpack can be empty, in which case `first` returns the trailing string.

```py
def first[T](x: T, *rest: object) -> T:
    return x

def unpack(xs: tuple[int, ...]):
    n: int = invoke(first, *xs, "fallback")  # error: [invalid-assignment]
```

### Forwarding a recursive call

Passing `x` back to the same function preserves the caller's `T`. Passing an unrelated argument does
not justify returning the result as `T`.

```py
from collections.abc import Callable

def invoke[**P, R](fn: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return fn(*args, **kwargs)

def once[T](x: T, repeat: bool = True) -> T:
    if repeat:
        return invoke(once, x, False)  # ok
    return x

def changed[T](x: T, repeat: bool = True) -> T:
    if repeat:
        return invoke(changed, 1, False)  # error: [invalid-explicit-return]
    return x
```

### Nested parameter captures in a decorator

`run` calls the decorated identity with an `int`. Matching its required callable signature
specializes the identity's `T` to `int` and gives `X` the same type.

```py
from typing import Callable, Protocol

class Identity(Protocol):
    def __call__[T](self, value: T, /) -> T: ...

identity: Identity = lambda value: value

def decorate[**P, R](fn: Callable[P, R]) -> Callable[P, R]:
    return fn

def run[X](decorator: Callable[[Identity], Callable[[int], X]]) -> X:
    return decorator(identity)(1)

# TODO: Accept the signature-preserving decorator as an argument to run.
result = run(decorate)  # error: [invalid-argument-type]
reveal_type(result)  # revealed: int
```

In `invoke`, `Q` captures the signature of `decorate`, including `P`, which in turn captures `T`
from `Identity.__call__`. The returned `Identity` specializes `T` when called.

```py
def invoke[**Q](decorator: Callable[Q, Identity], *args: Q.args, **kwargs: Q.kwargs) -> Identity:
    return decorator(*args, **kwargs)

reveal_type(invoke(decorate, identity)(1))  # revealed: Literal[1]

def decorate_twice(fn: Identity) -> None:
    reveal_type(decorate(decorate(fn))(1))  # revealed: Literal[1]
```

`keep` carries the decorated function's parameter list into its return type through `Q`. The
returned callable stays generic in the identity's `T`.

```py
def keep[**Q, X](decorator: Callable[[Identity], Callable[Q, X]]) -> Callable[Q, X]:
    return decorator(identity)

# TODO: Accept the signature-preserving decorator as an argument to keep.
wrapped = keep(decorate)  # error: [invalid-argument-type]
reveal_type(wrapped)  # revealed: [T](value: T, /) -> T
```

A decorator generic over the entire function also preserves the relationship between the parameter
and return types of `Identity.__call__`.

```py
def passthrough[F](fn: F) -> F:
    return fn

reveal_type(keep(passthrough))  # revealed: [T](value: T, /) -> T
```

`passthrough` also preserves a type variable used only in the return type. When `P` captures the
parameter list of `empty`, its `T` stays in scope as `R` specializes to `list[T]`.

```py
def empty[T]() -> list[T]:
    return []

def decorate_with[**P, R, X](fn: Callable[P, R], decorator: Callable[[Callable[P, R]], X]) -> X:
    return decorator(fn)

reveal_type(decorate_with(empty, passthrough))  # revealed: [T]() -> list[T]
```

### A transform that returns a generic callback

`accept` requires the result of `replace` to be usable as its input. Comparing the two signatures
relates `list[T]` to `list[R]`, where `T` belongs to the returned callback and `R` to `replace`.

```py
from typing import Callable

def replace[**P, R, T](fn: Callable[P, list[R]]) -> Callable[[T, Callable[P, T]], list[T]]:
    return lambda value, _: [value]

def accept[F](transform: Callable[[F], F]) -> None: ...

accept(replace)  # ok
```

`apply` calls `run` with just `fn`, so `P` specializes to an empty parameter list. Checking the `F`
arm of `F | R` compares the returned callback, which binds its own `T`, with `fn`.

```py
def run[**P, T](fn: Callable[P, int], /, *args: P.args, **kwargs: P.kwargs) -> Callable[P, int | T]:
    fn(*args, **kwargs)
    return fn

def apply[F, R](transform: Callable[[F], F | R], fn: F) -> F | R:
    return transform(fn)

apply(run, lambda *args, **kwargs: 1)  # ok
```

### Result types of captured overloads

Although `log` accepts any `int`, the wrapped one-argument overload preserves the literal type of
its argument.

```pyi
from collections.abc import Callable
from typing import overload

type Flag = bool

def wrap[**P, R](f: Callable[P, R], observe: Callable[[R], object]) -> Callable[P, R]: ...
@overload
def echo[V: (int, bool)](value: V, flag: Flag) -> V: ...
@overload
def echo[U: int](value: U) -> U: ...
def log(value: int) -> None: ...

reveal_type(wrap(echo, log)(True))  # revealed: Literal[True]
```

### A fixed type variable in the callback's parameter and return types

The callback can return `None`, but it only accepts `T` as an argument. Capturing its parameter list
preserves that distinction.

```py
from typing import Callable

def keep[**P, R](callback: Callable[P, R]) -> Callable[P, R]:
    return callback

def outer[T](callback: Callable[[T], T | None]) -> None:
    reveal_type(keep(callback))  # revealed: (T@outer, /) -> T@outer | None
```

`functools.wraps` preserves separate parameter lists for the wrapped function and its wrapper. The
wrapper can accept `None` elements and filter them out before calling the wrapped function.

```py
from collections.abc import Iterable
from functools import wraps

def decorate[T](wrapped: Callable[[Iterable[T]], T | None]) -> Callable[[Iterable[T | None]], T | None]:
    @wraps(wrapped)
    def wrapper(items: Iterable[T | None]) -> T | None:
        return wrapped(item for item in items if item is not None)

    return wrapper
```

### Captured and fixed variables in a return type

Capturing a callable's type variable does not permit a second, enclosing variable in its return type
to violate a bound. An enclosing variable whose bound already satisfies the return bound is
accepted.

```py
from typing import Callable

def forward[**P, R: tuple[object, str]](factory: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return factory(*args, **kwargs)

def unrestricted[S](fixed: S) -> None:
    def make[T](value: T) -> tuple[T, S]:
        return value, fixed

    forward(make, 1)  # error: [invalid-argument-type]

def non_generic[S](fixed: S) -> None:
    def make(value: int) -> tuple[int, S]:
        return value, fixed

    forward(make, 1)  # error: [invalid-argument-type]

def bounded[S: str](fixed: S) -> None:
    def make[T](value: T) -> tuple[T, S]:
        return value, fixed

    forward(make, 1)  # ok
```

### Specializing a captured variable to satisfy a return bound

The callable can be specialized with `T = str` to accept `"text"` and satisfy the return bound. The
call with `1` is invalid even after specializing `T` to match the argument.

```py
from typing import Callable

def forward[**P, R: tuple[str, str]](factory: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return factory(*args, **kwargs)

def outer[S: str](fixed: S) -> None:
    def make[T](value: T) -> tuple[T, S]:
        return value, fixed

    forward(make, "text")  # ok
    # TODO: Reject this call because `T` cannot satisfy both the argument and the return bound.
    forward(make, 1)  # ok
```

### `ParamSpec` in prepended positional parameters

> If one of these prepended positional parameters contains a free `ParamSpec`, we consider that
> variable in scope for the purposes of extracting the components of that `ParamSpec`.

```py
from typing import Callable

def foo1[**P1](func: Callable[P1, int], *args: P1.args, **kwargs: P1.kwargs) -> int:
    return func(*args, **kwargs)

def foo1_with_extra_arg[**P1](func: Callable[P1, int], extra: str, *args: P1.args, **kwargs: P1.kwargs) -> int:
    return func(*args, **kwargs)

def foo2[**P2](func: Callable[P2, int], *args: P2.args, **kwargs: P2.kwargs) -> None:
    foo1(func, *args, **kwargs)

    # error: [invalid-argument-type] "Argument to function `foo1` is incorrect: Expected `P2@foo2.args`, found `Literal[1]`"
    foo1(func, 1, *args, **kwargs)

    # error: [invalid-argument-type] "Argument to function `foo1_with_extra_arg` is incorrect: Expected `str`, found `P2@foo2.args`"
    foo1_with_extra_arg(func, *args, **kwargs)

    foo1_with_extra_arg(func, "extra", *args, **kwargs)
```

Here, the first argument to `f` can specialize `P` to the parameters of the callable passed to it
which is then used to type the `ParamSpec` components used in `*args` and `**kwargs`.

```py
def f1(x: int, y: str) -> int:
    return 1

foo1(f1, 1, "a")
foo1(f1, x=1, y="a")
foo1(f1, 1, y="a")

# error: [missing-argument] "No arguments provided for required parameters `x`, `y` of function `foo1`"
foo1(f1)

# error: [missing-argument] "No argument provided for required parameter `y` of function `foo1`"
foo1(f1, 1)

# error: [invalid-argument-type] "Argument to function `foo1` is incorrect: Expected `str`, found `Literal[2]`"
foo1(f1, 1, 2)

# error: [too-many-positional-arguments] "Too many positional arguments to function `foo1`: expected 2, got 3"
foo1(f1, 1, "a", "b")

# error: [missing-argument] "No argument provided for required parameter `y` of function `foo1`"
# error: [unknown-argument] "Argument `z` does not match any known parameter of function `foo1`"
foo1(f1, x=1, z="a")
```

Inline literals passed through `ParamSpec` components should be inferred using the specialized
parameter types of the callable argument. This mirrors wrappers like `asyncio.to_thread` around
clients that expose large `Unpack[TypedDict]` keyword signatures, but also applies to other
context-sensitive literals.

```py
from typing import Callable, TypedDict, Unpack, overload

class Tag(TypedDict):
    Key: str
    Value: str

class PutObjectRequest(TypedDict):
    TagSet: list[Tag]

def put_tags(tags: list[Tag], /) -> None: ...
def put_object(**kwargs: Unpack[PutObjectRequest]) -> None: ...
def put_int_list(values: list[int], /) -> None: ...
def put_int_tuple(values: tuple[int, ...], /) -> None: ...
def put_int_tuples(values: list[tuple[int, ...]], /) -> None: ...
def to_thread_like[**P, R](func: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return func(*args, **kwargs)

def to_thread_like_keyword[**P, R](func: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
    return func(*args, **kwargs)

to_thread_like(put_tags, reveal_type([{"Key": "k", "Value": "v"}]))  # revealed: list[Tag]
to_thread_like(put_object, TagSet=reveal_type([{"Key": "k", "Value": "v"}]))  # revealed: list[Tag]
to_thread_like(put_int_list, reveal_type([1, 2]))  # revealed: list[int]
to_thread_like(put_int_tuple, reveal_type((1, 2)))  # revealed: tuple[Literal[1], Literal[2]]
to_thread_like(put_int_tuples, reveal_type([(1, 2)]))  # revealed: list[tuple[int, ...]]
to_thread_like_keyword(func=put_object, TagSet=reveal_type([{"Key": "k", "Value": "v"}]))  # revealed: list[Tag]
to_thread_like_keyword(TagSet=reveal_type([{"Key": "k", "Value": "v"}]), func=put_object)  # revealed: list[Tag]

class ThreadRunner:
    def run[**P, R](self, func: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)

class ClassThreadRunner:
    @classmethod
    def run[**P, R](cls, func: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)

runner = ThreadRunner()
runner.run(put_tags, reveal_type([{"Key": "k", "Value": "v"}]))  # revealed: list[Tag]
runner.run(put_object, TagSet=reveal_type([{"Key": "k", "Value": "v"}]))  # revealed: list[Tag]
runner.run(put_int_list, reveal_type([1, 2]))  # revealed: list[int]
runner.run(put_int_tuple, reveal_type((1, 2)))  # revealed: tuple[Literal[1], Literal[2]]
runner.run(put_int_tuples, reveal_type([(1, 2)]))  # revealed: list[tuple[int, ...]]
ClassThreadRunner.run(put_int_list, reveal_type([1, 2]))  # revealed: list[int]
ClassThreadRunner.run(put_int_tuple, reveal_type((1, 2)))  # revealed: tuple[Literal[1], Literal[2]]
ClassThreadRunner.run(put_int_tuples, reveal_type([(1, 2)]))  # revealed: list[tuple[int, ...]]

def requires_x(*, x: int) -> str:
    return ""

def with_flag[**P, R](func: Callable[P, R], flag: int, *args: P.args, **kwargs: P.kwargs) -> R:
    return func(*args, **kwargs)

with_flag(x=1, func=requires_x, flag=1)
with_flag(x=1, func=requires_x, flag="bad")  # error: [invalid-argument-type]

@overload
def overloaded_put_object(*, TagSet: list[Tag]) -> None: ...
@overload
def overloaded_put_object(*, func: object, TagSet: list[int]) -> None: ...
def overloaded_put_object(*, TagSet: object, func: object = None) -> None: ...

to_thread_like_keyword(TagSet=reveal_type([{"Key": "k", "Value": "v"}]), func=overloaded_put_object)  # revealed: list[Tag]
```

Generic callable arguments participate in fixpoint inference, allowing the inferred type of sibling
`ParamSpec` arguments to constrain the type of the callable.

```py
from typing import Callable

def generic_pair[T](x: list[T], y: list[T], /) -> T:
    return x[0] if x else y[0]

def generic_pair_with_container[T](x: T, y: list[T], /) -> None: ...
def generic_identity_list[T](x: list[T], /) -> list[T]:
    raise NotImplementedError

def to_thread_like[**P, R](func: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    return func(*args, **kwargs)

# TODO: This should not error once the call-expression type context specializes the generic
# wrapped callable before we infer forwarded `ParamSpec` arguments.
# error: [invalid-assignment]
union_list_result: list[int | str] = to_thread_like(
    generic_identity_list,
    reveal_type([1]),  # revealed: list[int]
)

# TODO: These should not error once we infer a shared forwarded specialization during fixpoint inference.
pair_result = to_thread_like(
    generic_pair,
    # error: [invalid-argument-type]
    reveal_type([1]),  # revealed: list[int]
    # error: [invalid-argument-type]
    reveal_type([""]),  # revealed: list[str]
)
# TODO: This should reveal `int | str`.
reveal_type(pair_result)  # revealed: T@generic_pair

to_thread_like(
    generic_pair_with_container,
    1,
    # error: [invalid-argument-type]
    reveal_type([""]),  # revealed: list[str]
)
```

This also applies when the parameter type is a bare type variable:

```py
from ty_extensions._internal import Unknown

class Payload(TypedDict):
    x: int

def forward[**P](function: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> None:
    function(*args, **kwargs)

def pair[T](first: T, second: T) -> None: ...
def _(payload: Payload):
    forward(pair, reveal_type({"x": 1}), payload)  # revealed: Payload
    forward(pair, payload, reveal_type({"x": 1}))  # revealed: Payload

def triple[T](first: T, second: T, third: T) -> None: ...
def _(payload: Payload, unknown: Unknown):
    forward(triple, reveal_type({"x": 1}), payload, unknown)  # revealed: Payload
```

We use a type-variable default as type context when the forwarded arguments do not otherwise
constrain it:

```py
def default[T = Callable[[int], int]](callback: T) -> None: ...

forward(default, lambda x: reveal_type(x))  # revealed: int
```

### Forwarded arguments with type-variable bounds

When a type variable is bounded by `LiteralString`, string literals are not promoted to `str` when
providing context for other arguments. This applies to ordinary calls and calls forwarded through a
`ParamSpec`.

```py
from typing import Any, Callable, LiteralString

def forward[**P](function: Callable[P, Any], /, *args: P.args, **kwargs: P.kwargs): ...
def target[T: LiteralString](first: T, values: list[T]) -> None: ...

target("a", ["a"])
forward(target, "a", ["a"])
```

### Forwarded arguments with type-variable constraints

A constrained generic callback can receive an argument matching any of its constraints. Capturing
its parameters in a `ParamSpec` does not restrict the callback to its first constraint:

```py
from collections.abc import Callable

def forward[**P](function: Callable[P, object], *args: P.args, **kwargs: P.kwargs) -> None: ...
def identity[T: (str, bytes)](value: T) -> T:
    return value

forward(identity, b"text")  # ok
```

### Forwarded callbacks with gradual types

A callback forwarded through a `ParamSpec` receives its own parameter type as context, including
when its return type is `Any`. Earlier arguments to the wrapped function do not affect the
callback's parameter types.

```py
from typing import Any, Callable

def forward[**P](function: Callable[P, Any], /, *args: P.args, **kwargs: P.kwargs): ...
def target(name: str, callback: Callable[[int], Any]): ...

forward(target, "name", lambda value: reveal_type(value))  # revealed: int
forward(target, name="name", callback=lambda value: reveal_type(value))  # revealed: int
```

Gradual parameter types are also preserved alongside concrete parameter types:

```py
def gradual(name: str, callback: Callable[[Any, int], Any]): ...

forward(gradual, "name", lambda value, count: reveal_type((value, count)))  # revealed: tuple[Any, int]
```

A gradual parameter list gives each callback parameter the type `Any`:

```py
def gradual_list(name: str, callback: Callable[..., Any]): ...

gradual_list("name", lambda first, second: reveal_type((first, second)))  # revealed: tuple[Any, Any]
forward(gradual_list, "name", lambda first, second: reveal_type((first, second)))  # revealed: tuple[Any, Any]
```

Concrete parameter types also provide context when a callback's return type is unknown:

```py
from ty_extensions._internal import Unknown

def unknown_return(name: str, callback: Callable[[int], Unknown]): ...

forward(unknown_return, "name", lambda value: reveal_type(value))  # revealed: int
```

### Forwarded callbacks with unsolved type variables

An unsolved type variable in a callback's return type does not prevent its parameter types from
providing context.

```py
from typing import Any, Callable

def forward[**P](function: Callable[P, Any], /, *args: P.args, **kwargs: P.kwargs): ...
def target[T](name: str, callback: Callable[[int], T]): ...

forward(target, "name", lambda value: reveal_type(value))  # revealed: int
```

An unsolved callback parameter remains unknown when the other arguments do not constrain it:

```py
def unsolved[T](name: str, callback: Callable[[T], Any]): ...

forward(unsolved, "name", lambda value: reveal_type(value))  # revealed: Unknown
```

### Forwarded callbacks in invalid calls

Omitting `name` reports a missing argument without an additional argument-type error for the
callback.

```py
from typing import Any, Callable

def forward[**P](function: Callable[P, Any], /, *args: P.args, **kwargs: P.kwargs): ...
def target(name: str, callback: Callable[[int], Any]): ...

forward(target, callback=lambda value: value)  # error: [missing-argument]
```

### Specializing `ParamSpec` with another `ParamSpec`

```py
class Foo[**P]:
    def __init__(self, *args: P.args, **kwargs: P.kwargs) -> None:
        self.args = args
        self.kwargs = kwargs

def bar[**P](foo: Foo[P]) -> None:
    reveal_type(foo)  # revealed: Foo[P@bar]
    reveal_type(foo.args)  # revealed: P@bar.args
    reveal_type(foo.kwargs)  # revealed: P@bar.kwargs
```

ty will check whether the argument after `**` is a mapping type, but the inferred attribute type
preserves the parameter pack here, so it shouldn't error.

```py
from typing import Callable

def baz[**P](fn: Callable[P, None], foo: Foo[P]) -> None:
    fn(*foo.args, **foo.kwargs)
```

The `Unknown` can be eliminated by using annotating these attributes with `Final`:

```py
from typing import Final

class FooWithFinal[**P]:
    def __init__(self, *args: P.args, **kwargs: P.kwargs) -> None:
        self.args: Final = args
        self.kwargs: Final = kwargs

def with_final[**P](foo: FooWithFinal[P]) -> None:
    reveal_type(foo)  # revealed: FooWithFinal[P@with_final]
    reveal_type(foo.args)  # revealed: P@with_final.args
    reveal_type(foo.kwargs)  # revealed: P@with_final.kwargs
```

### `ParamSpec` inference from unions

TODO: Expand union arguments into separate calls and combine their results.

[Carl's comment explains why these valid calls are temporarily rejected](https://github.com/astral-sh/ruff/pull/29172#issuecomment-6310115766).

Calls to the resulting method must be accepted by every member of the union.

```py
from typing import Protocol

class Callback[**P](Protocol):
    def call(self, *args: P.args, **kwargs: P.kwargs) -> None: ...

def identity[**P](callback: Callback[P]) -> Callback[P]:
    return callback

def _(callback: Callback[[object, int]] | Callback[[str, object]]) -> None:
    # TODO: no error
    f = identity(callback)  # error: [invalid-argument-type]
    # TODO: (bound method Callback[(object, int, /)].call(object, int, /) -> None) | (bound method Callback[(str, object, /)].call(str, object, /) -> None)
    # revealed: bound method Callback[(object, int, /)].call(object, int, /) -> None
    reveal_type(f.call)

    f.call("value", 1)
    # TODO: error: [invalid-argument-type]
    f.call(1, 1)
    f.call("value", "value")  # error: [invalid-argument-type]
```

This also applies when returning a `Callable` type:

```py
from typing import Callable

def as_callable[**P](callback: Callback[P]) -> Callable[P, None]:
    return callback.call

def _(callback: Callback[[object, int]] | Callback[[str, object]]) -> None:
    # TODO: no error
    f = as_callable(callback)  # error: [invalid-argument-type]
    # TODO: ((object, int, /) -> None) | ((str, object, /) -> None)
    reveal_type(f)  # revealed: (object, int, /) -> None

    f("value", 1)
    # TODO: error: [invalid-argument-type]
    f(1, 1)
    f("value", "value")  # error: [invalid-argument-type]
```

The parameter lists should remain correlated when `P` appears in nested return types:

```py
type Inner[**P, R] = Callable[P, R]

def nested[**P, R](callback: Callback[P], value: R) -> Callable[P, Inner[P, R]]:
    raise NotImplementedError

def _(callback: Callback[[object, int]] | Callback[[str, object]], value: int) -> None:
    # TODO: no error
    outer = nested(callback, value)  # error: [invalid-argument-type]
    # TODO: ((object, int, /) -> Inner[(object, int, /), int]) | ((str, object, /) -> Inner[(str, object, /), int])
    # revealed: (object, int, /) -> Inner[(object, int, /), int]
    reveal_type(outer)

    inner = outer("value", 1)
    # TODO: ((object, int, /) -> int) | ((str, object, /) -> int)
    reveal_type(inner)  # revealed: (object, int, /) -> int

    inner("value", 1)
    # TODO: error: [invalid-argument-type]
    inner(1, 1)
    inner("value", "value")  # error: [invalid-argument-type]
```

### Specializing `Self` when `ParamSpec` is involved

```py
class Foo[**P]:
    def method(self, *args: P.args, **kwargs: P.kwargs) -> str:
        return "hello"

foo = Foo[int, str]()

reveal_type(foo)  # revealed: Foo[(int, str, /)]
reveal_type(foo.method)  # revealed: bound method Foo[(int, str, /)].method(int, str, /) -> str
reveal_type(foo.method(1, "a"))  # revealed: str
```

### Specializing explicit instance receivers with `ParamSpec`

Specializing a `ParamSpec` preserves inference from an explicit receiver annotation. The writable
`value` attribute makes `Box` invariant in `T`, so binding `get` to a `Box[int, [str]]` instance
fixes `U` to `int` before the method is called.

```py
class Box[T, **P]:
    value: T

    def get[U](self: "Box[U, P]", *args: P.args, **kwargs: P.kwargs) -> U:
        return self.value

def check(box: Box[int, [str]]) -> None:
    reveal_type(box.get)  # revealed: bound method Box[int, (str, /)].get(str, /) -> int
```

### Specializing explicit class method receivers with `ParamSpec`

A class method's explicit `cls` annotation also determines a method-scoped type variable when the
method is bound. Specializing `Factory` with a concrete parameter list preserves that binding, so
`make` returns the specialized `Factory` type.

```py
class Factory[**P]:
    @classmethod
    def make[T](cls: type[T], *args: P.args, **kwargs: P.kwargs) -> T:
        return cls()

# revealed: bound method <class 'Factory[(int, /)]'>.make(int, /) -> Factory[(int, /)]
reveal_type(Factory[[int]].make)
```

### `ParamSpec` inferred from classmethod receivers

The class object bound to `cls` determines the constructor parameters represented by `P`. The bound
method accepts those parameters, preserving their names, kinds, and defaults.

```py
from typing import Callable

class Factory:
    def __init__(self, value: int, *, label: str = "") -> None: ...
    @classmethod
    def make[**P](cls: Callable[P, "Factory"], *args: P.args, **kwargs: P.kwargs) -> "Factory":
        return cls(*args, **kwargs)

# revealed: bound method <class 'Factory'>.make(value: int, *, label: str = "") -> Factory
reveal_type(Factory.make)
reveal_type(Factory.make(1))  # revealed: Factory
Factory.make(value=1, label="label")

make: Callable[[int], Factory] = Factory.make
```

Calls and callback assignments are checked against the constructor signature. In particular, the
required parameter cannot be omitted, and the optional keyword-only parameter cannot be positional.

```py
Factory.make()  # error: [missing-argument] "No argument provided for required parameter `value`"
Factory.make("wrong")  # error: [invalid-argument-type] "Expected `int`"
Factory.make(1, label=2)  # error: [invalid-argument-type] "Expected `str`"
Factory.make(1, "label")  # error: [too-many-positional-arguments]
Factory.make(1, unexpected=True)  # error: [unknown-argument]

wrong_factory: Callable[[str], Factory] = Factory.make  # error: [invalid-assignment]
```

### `ParamSpec` inferred from callable instance receivers

An instance method can infer `P` from the bound instance's `__call__` signature. If the callable is
generic, its type parameters remain available for inference from the forwarded arguments.

```py
from typing import Callable

class Callback:
    def __call__[T](self, value: T) -> T:
        return value

    def call[**P, R](self: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
        return self(*args, **kwargs)

callback = Callback()

# revealed: bound method Callback.call[T](value: T) -> T
reveal_type(callback.call)
reveal_type(callback.call(value=1))  # revealed: Literal[1]
reveal_type(callback.call("value"))  # revealed: Literal["value"]
callback.call()  # error: [missing-argument] "No argument provided for required parameter `value`"
callback.call(1, 2)  # error: [too-many-positional-arguments]
```

### An overloaded callable receiver expands one method overload

The forwarded overload accepts either signature of `__call__`. The trailing overload still accepts
its own arguments.

```py
from typing import Callable, overload

class Callback:
    @overload
    def __call__(self, value: int, /) -> float: ...
    @overload
    def __call__(self, *, text: str) -> float: ...
    def __call__(self, *args, **kwargs) -> float:
        return 0.0

    @overload
    def call[**P, R](self: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R: ...
    @overload
    def call(self, reverse: bool, data: bytes) -> bytes: ...
    def call(self, *args, **kwargs):
        raise NotImplementedError

callback = Callback()
reveal_type(callback.call(1))  # revealed: float
reveal_type(callback.call(text="a"))  # revealed: float
reveal_type(callback.call(reverse=False, data=b""))  # revealed: bytes
callback.call(text=1)  # error: [invalid-argument-type] "Expected `str`"
callback.call(reverse=False, data=1)  # error: [invalid-argument-type] "Expected `bytes`"
```

### Preserving method variables on callable receivers

Binding a callable receiver preserves the method's other type variables for argument inference.

```py
from typing import Callable

class Callback:
    def __call__(self, text: str) -> int:
        return len(text)

    def call[**P, T](self: Callable[P, int], value: T, /, *args: P.args, **kwargs: P.kwargs) -> T:
        self(*args, **kwargs)
        return value

callback = Callback()
reveal_type(callback.call(1, "text"))  # revealed: Literal[1]
reveal_type(callback.call("value", "text"))  # revealed: Literal["value"]
callback.call(1, 2)  # error: [invalid-argument-type]
```

### Alternative parameter lists inferred from a class method receiver

The callbacks in `Pair` take incompatible arguments, so no single `P` matches both in the last union
arm. The first two arms each match a different callback. Binding `call` keeps both parameter lists
available.

```py
from typing import Callable

type Callback[**P] = Callable[P, None]

class Pair(tuple[Callback[[]], Callback[[int]]]):
    @classmethod
    def call[**P, T](
        cls: type[tuple[Callback[P], T] | tuple[T, Callback[P]] | tuple[Callback[P], Callback[P]]],
        *args: P.args,
        **kwargs: P.kwargs,
    ) -> None: ...

no_args: Callback[[]] = Pair.call  # ok
one_arg: Callback[[int]] = Pair.call  # ok
```

### Overloaded methods with generic receivers

The mutable callback attribute makes `Wrapper` invariant in `P`, so its receiver determines each
overload's `Q` exactly. The prepended flag determines the return type.

```py
from typing import Callable, Literal, overload

class Wrapper[**P]:
    def __init__(self, callback: Callable[P, int]) -> None:
        self.callback = callback

    @overload
    def call[**Q](self: "Wrapper[Q]", as_str: Literal[False], /, *args: Q.args, **kwargs: Q.kwargs) -> int: ...
    @overload
    def call[**Q](self: "Wrapper[Q]", as_str: Literal[True], /, *args: Q.args, **kwargs: Q.kwargs) -> str: ...
    def call(self, as_str: bool, /, *args: P.args, **kwargs: P.kwargs) -> int | str:
        result = self.callback(*args, **kwargs)
        return str(result) if as_str else result

def callback(value: int) -> int:
    return value

wrapper = Wrapper(callback)

# revealed: Overload[(as_str: Literal[False], /, value: int) -> int, (as_str: Literal[True], /, value: int) -> str]
reveal_type(wrapper.call)
reveal_type(wrapper.call(False, 1))  # revealed: int
reveal_type(wrapper.call(True, value=1))  # revealed: str
wrapper.call(False)  # error: [no-matching-overload]
wrapper.call(True, "wrong")  # error: [no-matching-overload]
```

When the callback is overloaded, each method overload expands into multiple signatures. A failed
call lists each method overload declaration only once.

```py
@overload
def overloaded_callback(value: int) -> int: ...
@overload
def overloaded_callback(*, label: str) -> int: ...
def overloaded_callback(value: int = 0, *, label: str = "") -> int:
    return value

overloaded_wrapper = Wrapper(overloaded_callback)
overloaded_wrapper.call(False, b"wrong")  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of bound method `Wrapper.call` matches arguments
  --> src/mdtest_snippet.py:34:1
   |
34 | overloaded_wrapper.call(False, b"wrong")  # snapshot: no-matching-overload
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: First overload defined here
 --> src/mdtest_snippet.py:7:5
  |
7 | /     @overload
8 | |     def call[**Q](self: "Wrapper[Q]", as_str: Literal[False], /, *args: Q.args, **kwargs: Q.kwargs) -> int: ...
  | |_______________________________________________________________________________________________________________^ First overload defined here
info: Possible overloads for bound method `call`:
info:   [**Q](self: Wrapper[Q], as_str: Literal[False], /, *args: Q.args, **kwargs: Q.kwargs) -> int
info:   [**Q](self: Wrapper[Q], as_str: Literal[True], /, *args: Q.args, **kwargs: Q.kwargs) -> str
info: Overload implementation defined here
  --> src/mdtest_snippet.py:11:9
   |
11 |     def call(self, as_str: bool, /, *args: P.args, **kwargs: P.kwargs) -> int | str:
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

### Classmethod receivers with overloaded constructors

A classmethod forwards each constructor overload independently. A call supplies either an integer
value or a keyword-only string label, not both.

```py
from typing import Callable, overload

class Factory:
    @overload
    def __init__(self, value: int) -> None: ...
    @overload
    def __init__(self, *, label: str) -> None: ...
    def __init__(self, value: int = 0, *, label: str = "") -> None: ...
    @classmethod
    def make[**P](cls: Callable[P, "Factory"], *args: P.args, **kwargs: P.kwargs) -> "Factory":
        return cls(*args, **kwargs)

# revealed: Overload[(value: int) -> Factory, (*, label: str) -> Factory]
reveal_type(Factory.make)
reveal_type(Factory.make(1))  # revealed: Factory
reveal_type(Factory.make(label="label"))  # revealed: Factory

Factory.make()  # snapshot: no-matching-overload
Factory.make(1, label="label")  # error: [no-matching-overload]
```

```snapshot
error[no-matching-overload]: No overload of bound method `Factory.make` matches arguments
  --> src/mdtest_snippet.py:18:1
   |
18 | Factory.make()  # snapshot: no-matching-overload
   | ^^^^^^^^^^^^^^
info: Possible overloads for bound method `make`:
info:   (value: int) -> Factory
info:   (*, label: str) -> Factory
info: Overload implementation defined here
  --> src/mdtest_snippet.py:10:9
   |
10 |     def make[**P](cls: Callable[P, "Factory"], *args: P.args, **kwargs: P.kwargs) -> "Factory":
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

### Constructor overrides with receiver-inferred parameters

In the below example, `Base.__new__` takes the same arguments as the class's `build` method. Binding
its `cls` receiver infers an `int` parameter from `Base.build`, so an override accepting only `str`
is incompatible.

```py
from __future__ import annotations
from typing import Protocol, Self, override

class Builder[**P](Protocol):
    def build(self, *args: P.args, **kwargs: P.kwargs) -> object: ...

class Base:
    @staticmethod
    def build(value: int) -> object:
        return object()

    def __new__[**P](cls: Builder[P], *args: P.args, **kwargs: P.kwargs) -> Base:
        raise NotImplementedError

class Invalid(Base):
    @override
    def __new__(cls, value: str) -> Self:  # error: [incompatible-method-override]
        raise NotImplementedError
```

### Wrapped classmethod factories passed to callbacks

A classmethod can use a callable instance to forward arguments to the class constructor. Passing
this factory to `asyncio.to_thread` infers the constructor's parameters and its instance type from
the captured class. The `to_thread` definition below is based on typeshed's stub.

```py
from typing import Callable, ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")

async def to_thread(func: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> R:
    raise NotImplementedError

class Factory:
    def __call__[**P, R](self, cls: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
        return cls(*args, **kwargs)

class C:
    def __init__(self, value: int, *, label: str = "") -> None: ...
    make = classmethod(Factory())

async def check():
    reveal_type(await to_thread(C.make, 1, label="label"))  # revealed: C
    await to_thread(C.make)  # error: [missing-argument] "No argument provided for required parameter `value`"
    await to_thread(C.make, "wrong")  # error: [invalid-argument-type] "Expected `int`"
    await to_thread(C.make, 1, label=2)  # error: [invalid-argument-type] "Expected `str`"
```

### Gradual types propagate through `ParamSpec` inference

```py
from typing import Callable

def callable_identity[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    return func

@callable_identity
def f(env: dict[str, int]) -> None:
    pass

# revealed: (env: dict[str, int]) -> None
reveal_type(f)
```

### Transparent decorator passthrough

A decorator typed as `Callable[P, R] -> Callable[P, R]` preserves overload signatures.

```py
from typing import Callable, overload

def transparent[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    return func

@overload
def test(x: int) -> int: ...
@overload
def test(*, y: str) -> str: ...
@transparent
def test(x: int | None = None, *, y: str | None = None) -> int | str:
    raise NotImplementedError

reveal_type(test)  # revealed: Overload[(x: int) -> int, (*, y: str) -> str]
reveal_type(test(1))  # revealed: int
reveal_type(test(y="x"))  # revealed: str

# error: [no-matching-overload]
reveal_type(test(1, y="x"))  # revealed: Unknown

@transparent
def increment(value: int) -> int:
    return value + 1

reveal_type(increment)  # revealed: (value: int) -> int
reveal_type(increment(1))  # revealed: int
```

A type alias for `Callable[P, R]` can also be used to type a transparent decorator.

```py
type Fn[**P, R] = Callable[P, R]

def transparent[**P, R](func: Fn[P, R]) -> Fn[P, R]:
    return func

@overload
def alias_decorated(x: int) -> int: ...
@overload
def alias_decorated(*, y: str) -> str: ...
@transparent
def alias_decorated(x: int | None = None, *, y: str | None = None) -> int | str:
    raise NotImplementedError

reveal_type(alias_decorated)  # revealed: Overload[(x: int) -> int, (*, y: str) -> str]
reveal_type(alias_decorated(1))  # revealed: int
reveal_type(alias_decorated(y="x"))  # revealed: str
```

A transparent decorator returned by a decorator factory also preserves overload signatures.

```py
def transparent_factory[**P, R]() -> Callable[[Callable[P, R]], Callable[P, R]]:
    def decorator(func: Callable[P, R]) -> Callable[P, R]:
        return func

    return decorator

@overload
def decorated_factory(x: int) -> int: ...
@overload
def decorated_factory(*, y: str) -> str: ...
@transparent_factory()
def decorated_factory(x: int | None = None, *, y: str | None = None) -> int | str:
    raise NotImplementedError

reveal_type(decorated_factory)  # revealed: Overload[(x: int) -> int, (*, y: str) -> str]
reveal_type(decorated_factory(1))  # revealed: int
reveal_type(decorated_factory(y="x"))  # revealed: str
```

A callable protocol can also describe a transparent decorator returned by a factory. Stacked
decorators of this form preserve overload signatures independently.

```py
from typing import Callable, Literal, ParamSpec, Protocol, TypeVar, overload

P = ParamSpec("P")
R = TypeVar("R")

class IdentityFunction(Protocol):
    def __call__(self, func: Callable[P, R], /) -> Callable[P, R]: ...

def deprecate_streaming_parameter() -> IdentityFunction:
    raise NotImplementedError

def forward_old_opt_flags() -> IdentityFunction:
    raise NotImplementedError

class DataFrame: ...
class InProcessQuery: ...

class LazyFrame:
    @overload
    def collect(self, *, background: Literal[True]) -> InProcessQuery: ...
    @overload
    def collect(self, *, background: Literal[False] = False) -> DataFrame: ...
    @deprecate_streaming_parameter()
    @forward_old_opt_flags()
    def collect(self, *, background: bool = False) -> DataFrame | InProcessQuery:
        raise NotImplementedError

lazy_frame = LazyFrame()
reveal_type(lazy_frame.collect())  # revealed: DataFrame
reveal_type(lazy_frame.collect(background=False))  # revealed: DataFrame
reveal_type(lazy_frame.collect(background=True))  # revealed: InProcessQuery
```

The transparent decorator can be one overload among several. The workaround only inspects the
overload selected by the decorator call.

```py
from typing import Any, Callable, overload, reveal_type

@overload
def select_transparent(function: Callable[P, R], /) -> Callable[P, R]: ...
@overload
def select_transparent(*, value: int | None = None) -> Callable[[Callable[P, R]], Callable[P, R]]: ...
def select_transparent(function: Callable[P, R] | None = None, *, value: int | None = None) -> Any:
    raise NotImplementedError

@overload
def selected(value: int) -> int: ...
@overload
def selected(value: str) -> str: ...
@select_transparent
def selected(value: int | str) -> int | str:
    raise NotImplementedError

reveal_type(selected)  # revealed: Overload[(value: int) -> int, (value: str) -> str]
reveal_type(selected(1))  # revealed: int
reveal_type(selected("one"))  # revealed: str
```

A transparent decorator can preserve a return type variable wrapped in `Awaitable`.

```py
from collections.abc import Awaitable, Callable
from typing import overload

def awaitable_transparent(function: Callable[P, Awaitable[R]], /) -> Callable[P, Awaitable[R]]:
    raise NotImplementedError

@overload
async def awaitable(value: int) -> int: ...
@overload
async def awaitable(value: str) -> str: ...
@awaitable_transparent
async def awaitable(value: int | str) -> int | str:
    raise NotImplementedError

reveal_type(
    awaitable  # revealed: Overload[(value: int) -> CoroutineType[Any, Any, int], (value: str) -> CoroutineType[Any, Any, str]]
)

async def check_awaitable() -> None:
    reveal_type(await awaitable(1))  # revealed: int
    reveal_type(await awaitable("one"))  # revealed: str

def unwrap_awaitable(function: Callable[P, Awaitable[R]], /) -> Callable[P, R]:
    raise NotImplementedError

@overload
async def unwrapped(value: int) -> int: ...
@overload
async def unwrapped(value: str) -> str: ...
async def unwrapped(value: int | str) -> int | str:
    raise NotImplementedError

reveal_type(unwrap_awaitable(unwrapped)(1))  # revealed: int | str
```

The selected decorator overload can use an `Awaitable` return type.

```py
from collections.abc import Awaitable, Callable
from typing import overload

@overload
def select_awaitable_transparent(function: Callable[P, Awaitable[R]], /) -> Callable[P, Awaitable[R]]: ...
@overload
def select_awaitable_transparent(
    *, value: int | None = None
) -> Callable[[Callable[P, Awaitable[R]]], Callable[P, Awaitable[R]]]: ...
def select_awaitable_transparent(
    function: Callable[P, Awaitable[R]] | None = None,
    *,
    value: int | None = None,
) -> Any:
    raise NotImplementedError

@overload
async def selected_awaitable(value: int) -> int: ...
@overload
async def selected_awaitable(value: str) -> str: ...
@select_awaitable_transparent
async def selected_awaitable(value: int | str) -> int | str:
    raise NotImplementedError

reveal_type(
    selected_awaitable  # revealed: Overload[(value: int) -> CoroutineType[Any, Any, int], (value: str) -> CoroutineType[Any, Any, str]]
)

async def check_selected_awaitable() -> None:
    reveal_type(await selected_awaitable(1))  # revealed: int
    reveal_type(await selected_awaitable("one"))  # revealed: str
```

An overload whose type-variable bound is not met must be skipped. A synchronous function returns
`str` rather than `Awaitable[Any]`, so only the second overload applies and wraps the return type in
`Awaitable`. An asynchronous function satisfies the bound, so the first overload applies and
preserves its return type.

```py
from collections.abc import Awaitable, Callable
from typing import Any, overload

@overload
def make_awaitable[**P, T: Awaitable[Any]](f: Callable[P, T]) -> Callable[P, T]: ...
@overload
def make_awaitable[**P, T](f: Callable[P, T]) -> Callable[P, Awaitable[T]]: ...
def make_awaitable(f: Callable[..., Any]) -> Callable[..., Awaitable[Any]]:
    raise NotImplementedError

@make_awaitable
def synchronous() -> str:
    return ""

reveal_type(synchronous())  # revealed: Awaitable[str]

@make_awaitable
async def asynchronous() -> str:
    return ""

reveal_type(asynchronous())  # revealed: CoroutineType[Any, Any, str]

async def check_asynchronous() -> None:
    reveal_type(await asynchronous())  # revealed: str
```

### Overloads

#### Return type filtering

`overloaded.pyi`:

```pyi
from typing import overload

class A: ...
class B: ...
class C: ...

@overload
def f1(x: A) -> A: ...
@overload
def f1(x: B) -> B: ...
@overload
def f1(x: C) -> C: ...
@overload
def f2(x: A) -> A: ...
@overload
def f2(x: B) -> A: ...
```

```py
from typing import Callable
from overloaded import f1, f2, A, B, C

def change_return_type_a[**P](f: Callable[P, A]) -> Callable[P, C]:
    def nested(*args: P.args, **kwargs: P.kwargs) -> C:
        return C()
    return nested

def change_return_type_b[**P](f: Callable[P, B]) -> Callable[P, C]:
    def nested(*args: P.args, **kwargs: P.kwargs) -> C:
        return C()
    return nested

def change_union_return_type[**P](f: Callable[P, A | B]) -> Callable[P, C]:
    def nested(*args: P.args, **kwargs: P.kwargs) -> C:
        return C()
    return nested

reveal_type(change_return_type_a(f1))  # revealed: (x: A) -> C
reveal_type(change_union_return_type(f1))  # revealed: Overload[(x: A) -> C, (x: B) -> C]

reveal_type(change_return_type_a(f2))  # revealed: Overload[(x: A) -> C, (x: B) -> C]
reveal_type(change_union_return_type(f2))  # revealed: Overload[(x: A) -> C, (x: B) -> C]

# error: [invalid-argument-type]
reveal_type(change_return_type_b(f2))  # revealed: (...) -> C
```

#### Parameter type filtering

`overloaded.pyi`:

```pyi
from typing import overload

@overload
def int_int(x: int) -> int: ...
@overload
def int_int(x: str) -> int: ...
```

```py
from typing import Callable
from overloaded import int_int

def with_parameters[**P](f: Callable[P, int], *args: P.args, **kwargs: P.kwargs) -> Callable[P, str]:
    def nested(*args: P.args, **kwargs: P.kwargs) -> str:
        return str(f(*args, **kwargs))
    return nested

# TODO: This should reveal the matching overload instead
reveal_type(with_parameters(int_int, 1))  # revealed: Overload[(x: int) -> str, (x: str) -> str]
reveal_type(with_parameters(int_int, "a"))  # revealed: Overload[(x: int) -> str, (x: str) -> str]

# error: [invalid-argument-type] "Argument to function `with_parameters` is incorrect: Expected `int`, found `None`"
reveal_type(with_parameters(int_int, None))  # revealed: Overload[(x: int) -> str, (x: str) -> str]

def foo(int_or_str: int | str):
    # Argument type expansion leads to matching both overloads.
    # TODO: Should this be an error instead?
    reveal_type(with_parameters(int_int, int_or_str))  # revealed: Overload[(x: int) -> str, (x: str) -> str]

# Keyword argument matching should also work
# TODO: This should reveal the matching overload instead
reveal_type(with_parameters(int_int, x=1))  # revealed: Overload[(x: int) -> str, (x: str) -> str]
reveal_type(with_parameters(int_int, x="a"))  # revealed: Overload[(x: int) -> str, (x: str) -> str]

# No matching overload should error
# error: [invalid-argument-type]
reveal_type(with_parameters(int_int, 1.5))  # revealed: Overload[(x: int) -> str, (x: str) -> str]
```

### Overloads with multiple parameters

`overloaded.pyi`:

```pyi
from typing import overload

@overload
def multi(x: int, y: int) -> int: ...
@overload
def multi(x: str, y: str) -> str: ...
```

```py
from typing import Callable
from overloaded import multi

def run[**P, R](f: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
    return f(*args, **kwargs)

# Both arguments match first overload
# TODO: should reveal `int`
reveal_type(run(multi, 1, 2))  # revealed: int | str

# Both arguments match second overload
# TODO: should reveal `str`
reveal_type(run(multi, "a", "b"))  # revealed: int | str

# Mixed positional and keyword
# TODO: both should reveal `int`
reveal_type(run(multi, 1, y=2))  # revealed: int | str
reveal_type(run(multi, x=1, y=2))  # revealed: int | str

# No matching overload (int, str doesn't match either overload of `multi`)
# error: [invalid-argument-type]
reveal_type(run(multi, 1, "b"))  # revealed: int | str
```

### Parameter lists after incomplete inference

Inferring `T` can exceed the work limit without losing a known parameter list.

`A | B` and `C | D` have four possible intersections; adding `E` exceeds the limit.

```py
from typing import Callable

class A: ...
class B: ...
class C: ...
class D: ...
class E: ...

def capture[**P, T](
    shape: Callable[P, None],
    left: Callable[[T], None],
    right: Callable[[T], None],
) -> Callable[P, T]:
    raise NotImplementedError

def shape(*, value: str) -> None: ...
def left(value: A | B) -> None: ...
def right_small(value: C | D) -> None: ...
def right_large(value: C | D | E) -> None: ...

# revealed: (*, value: str) -> (A & C) | (B & C) | (A & D) | (B & D)
reveal_type(capture(shape, left, right_small))

result = capture(shape, left, right_large)
reveal_type(result)  # revealed: (*, value: str) -> Unknown
result(value="a")
result(value=1)  # error: [invalid-argument-type]
```

When no argument supplies a parameter list, its default still applies even though `T` is unknown.

```py
class Defaulted[T, **P = [int]]:
    callback: Callable[P, T]

    def __init__(self, left: Callable[[T], None], right: Callable[[T], None]) -> None: ...

defaulted = Defaulted(left, right_large).callback
reveal_type(defaulted)  # revealed: (int, /) -> Unknown
defaulted(1)
defaulted("a")  # error: [invalid-argument-type]
```

### Tuple inference alongside parameter lists

A captured parameter list does not change inference from alternatives in a tuple argument.

```py
from typing import Callable

def first[**P, T](callback: Callable[P, None], value: tuple[T, ...]) -> T:
    return value[0]

def callback(*, label: str) -> None: ...
def check(value: tuple[int] | tuple[str]):
    reveal_type(first(callback, value))  # revealed: int | str
```

### Overloads with substitution of `P.args` and `P.kwargs`

This is regression test for <https://github.com/astral-sh/ty/issues/2027>

```py
from typing import Callable, Never, overload

class Task[**P, R]:
    def __init__(self, func: Callable[P, R]) -> None:
        self.func = func

    @overload
    def __call__(self: "Task[P, R]", *args: P.args, **kwargs: P.kwargs) -> R: ...
    @overload
    def __call__(self: "Task[P, Never]", *args: P.args, **kwargs: P.kwargs) -> None: ...
    def __call__(self, *args: P.args, **kwargs: P.kwargs) -> R | None:
        return self.func(*args, **kwargs)

def returns_str(x: int) -> str:
    return str(x)

def never_returns(x: int) -> Never:
    raise Exception()

t1 = Task(returns_str)
reveal_type(t1)  # revealed: Task[(x: int), str]
reveal_type(t1(1))  # revealed: str
reveal_type(t1(x=1))  # revealed: str
# error: [no-matching-overload]
reveal_type(t1("a"))  # revealed: Unknown
# error: [no-matching-overload]
reveal_type(t1(y=1))  # revealed: Unknown

t2 = Task(never_returns)
reveal_type(t2)  # revealed: Task[(x: int), Never]
reveal_type(t2(1))  # revealed: Never
```

## ParamSpec attribute assignability

When comparing signatures with `ParamSpec` attributes (`P.args` and `P.kwargs`), two different
inferable `ParamSpec` attributes with the same kind are assignable to each other. This enables
method overrides where both methods have their own `ParamSpec`.

### Same attribute kind, both inferable

```py
from typing import Callable

class Parent:
    def method[**P](self, callback: Callable[P, None]) -> Callable[P, None]:
        return callback

class Child1(Parent):
    # This is a valid override: Q.args matches P.args, Q.kwargs matches P.kwargs
    def method[**Q](self, callback: Callable[Q, None]) -> Callable[Q, None]:
        return callback

# Both signatures use ParamSpec, so they should be compatible
def outer[**P](f: Callable[P, int]) -> Callable[P, int]:
    def inner[**Q](g: Callable[Q, int]) -> Callable[Q, int]:
        return g
    return inner(f)
```

We can explicitly mark it as an override using the `@override` decorator.

```py
from typing import override

class Child2(Parent):
    @override
    def method[**Q](self, callback: Callable[Q, None]) -> Callable[Q, None]:
        return callback
```

### One `ParamSpec` not inferable

Here, `P` is in a non-inferable position while `Q` is inferable. So, they are not considered
assignable.

```py
from typing import Callable

class Container[**P]:
    def method(self, f: Callable[P, None]) -> Callable[P, None]:
        return f

    def try_assign[**Q](self, f: Callable[Q, None]) -> Callable[Q, None]:
        # error: [invalid-explicit-return] "Return type does not match returned value: expected `(**Q@try_assign) -> None`, found `(**P@Container) -> None`"
        # error: [invalid-argument-type] "Argument to bound method `Container.method` is incorrect: Expected `(**P@Container) -> None`, found `(**Q@try_assign) -> None`"
        return self.method(f)
```

## `ParamSpec` inference with un-annotated return type

Regression test for an issue where `ParamSpec` inference failed when the callable we were inferring
from did not have an annotated return type.

```py
from typing import Callable

def infer_paramspec[**P](func: Callable[P, None]) -> Callable[P, None]:
    return func

def f(x: int, y: str):
    pass

reveal_type(infer_paramspec(f))  # revealed: (x: int, y: str) -> None
```

## Generic context preservation through `ParamSpec` decorators

When a generic function is decorated with a `ParamSpec`-based decorator, the generic context of the
decorated function should be preserved. This allows type inference to work correctly when calling
the decorated function.

Regression test for <https://github.com/astral-sh/ty/issues/2336>

### Basic

```py
from typing import Callable
from ty_extensions._internal import generic_context

def decorator[**P, T](func: Callable[P, T]) -> Callable[P, T]:
    return func

@decorator
def identity[T](value: T) -> T:
    return value

@decorator
def pair[T, U](first: T, second: U) -> tuple[T, U]:
    return (first, second)

# revealed: ty_extensions._internal.GenericContext[T@identity]
reveal_type(generic_context(identity))
# revealed: ty_extensions._internal.GenericContext[T@pair, U@pair]
reveal_type(generic_context(pair))

reveal_type(identity(1))  # revealed: Literal[1]
reveal_type(identity("hello"))  # revealed: Literal["hello"]

reveal_type(pair(1, "a"))  # revealed: tuple[Literal[1], Literal["a"]]
reveal_type(pair("x", 2.5))  # revealed: tuple[Literal["x"], float*]
```

### Preserving a constrained type variable

When a decorator preserves a generic function's parameters, callers should still be able to
specialize the function's constrained typevar. That choice should carry through to the return type,
even if the decorator changes it.

```py
from typing import Callable

def decorate[**P, R](fn: Callable[P, R]) -> Callable[P, R | None]:
    return fn

@decorate
def identity[T: (int, str)](value: T) -> T:
    return value

# revealed: [T](value: T) -> T | None
reveal_type(identity)
# The argument selects int for T, and the decorator adds None to the return type.
# revealed: int | None
reveal_type(identity(1))
```

### Only some choices of a captured type variable are valid

When we forward arguments to a generic factory and call the resulting callback, both calls can
constrain the same typevar. We need to consider the forwarded arguments before choosing among the
specializations that work for the callback.

```py
from typing import Callable

def make[T: (int, float, str)](default: T | None = None) -> Callable[[T], T]:
    return lambda value: value if default is None else default

def invoke[**P, R](factory: Callable[P, Callable[[bool], R]], *args: P.args, **kwargs: P.kwargs) -> R:
    return factory(*args, **kwargs)(True)

# The callback must accept True. This rules out str. With no default to
# consider, we choose int, the narrower of the two remaining choices.
# revealed: int
reveal_type(invoke(make))

# TODO(#30566): Infer float. Only float accepts both True and the forwarded default.
# revealed: int
reveal_type(invoke(make, 1.5))
# TODO(#30566): Report missing-union-attribute.
invoke(make, 1.5).bit_length()
```

### A parameter list captured in one union member

When we match a generic callable against a union, a `ParamSpec` in one union member can capture the
parameter list that binds a typevar. We still need to specialize that typevar when matching against
a union member that doesn't capture it.

```py
from typing import Callable, overload

class Echo:
    def __call__[T: (str, bytes)](self, value: T) -> T:
        return value

@overload
def as_callback[**Q, V](value: Callable[Q, V]) -> Callable[Q, V]: ...
@overload
def as_callback[V](value: V) -> Callable[[], V]: ...
def as_callback(value: object) -> Callable[..., object]:
    return value if callable(value) else lambda: value

class Registry[**P, R]:
    def __init__(self, adapt: Callable[[Echo], Callable[P, str] | Callable[..., R]]) -> None: ...
    def record(self, value: R) -> None: ...

# as_callback passes the Echo instance through unchanged. In Callable[P, str],
# P captures the parameter list that binds T. In Callable[..., R], we need
# R to include both str and bytes so we can record either result of __call__.
registry = Registry(as_callback)
registry.record("text")  # ok
registry.record(b"data")  # ok
registry.record(42)  # error: [invalid-argument-type]
```

### Calling and registering the same generic function

Passing a generic function to another function can let a `ParamSpec` capture its parameter list.
When we also call the generic function, we still need to specialize its typevars for that call.

```py
from typing import Callable

class Registry[**Q, V]:
    def __call__(self, fn: Callable[Q, V]) -> None: ...

class Task[**P, R]:
    def __init__(self, fn: Callable[P, R]) -> None:
        self.fn = fn

    def run[F, **A](
        self,
        item: F,
        factory: Callable[A, Callable[[F], None]],
        /,
        *args: P.args,
        **kwargs: P.kwargs,
    ) -> tuple[R, Callable[A, None]]:
        def register(*args: A.args, **kwargs: A.kwargs) -> None:
            factory(*args, **kwargs)(item)

        return self.fn(*args, **kwargs), register

def identity[T: (int, float)](value: T) -> T:
    return value

task = Task(identity)
# We pass task.fn itself as the item to register. Registry's Q captures the
# parameter list that binds T, but task.run also calls task.fn(1). Both int
# and float accept 1, so we should infer the narrower int for that call.
result, register = task.run(task.fn, Registry, 1)
# revealed: int
reveal_type(result)
```

### Chained decorators with generic functions

```py
from typing import Callable

def decorator1[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    return func

def decorator2[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    return func

@decorator1
@decorator2
def chained_generic[T](value: T) -> T:
    return value

reveal_type(chained_generic(42))  # revealed: Literal[42]
reveal_type(chained_generic("test"))  # revealed: Literal["test"]
```

### Generic method decoration

```py
from typing import Callable
from ty_extensions._internal import generic_context

def method_decorator[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    return func

class Container:
    @method_decorator
    def generic_method[T](self, value: T) -> T:
        return value

c = Container()

# revealed: ty_extensions._internal.GenericContext[T@generic_method]
reveal_type(generic_context(c.generic_method))

reveal_type(c.generic_method)  # revealed: [T](value: T) -> T
reveal_type(c.generic_method(100))  # revealed: Literal[100]
reveal_type(c.generic_method([1, 2, 3]))  # revealed: list[int]
```

### Callables inferred against gradual return types

A decorator accepting `Callable[P, Any]` preserves any type variables scoped to the callable,
instead of eagerly specializing them to `Any`:

```py
from collections.abc import Callable
from typing import Any, overload

class Wrapper[**P]:
    def __call__(self, *args: P.args, **kwargs: P.kwargs) -> Any:
        raise NotImplementedError

def decorate[**P](callback: Callable[P, Any]) -> Wrapper[P]:
    raise NotImplementedError

@decorate
def identity[T](value: T) -> T:
    return value

reveal_type(identity)  # revealed: Wrapper[(value: T@identity)]
reveal_type(identity(1))  # revealed: Any
```

This also applies to type variables from an enclosing scope:

```py
def _[T](callback: Callable[[T], T], value: T) -> None:
    f = decorate(callback)
    reveal_type(f)  # revealed: Wrapper[(T@_, /)]
    reveal_type(f(value))  # revealed: Any
```

The same applies when the return type is an alias for `Any`:

```py
type Anything = Any

def decorate_alias[**P](callback: Callable[P, Anything]) -> Wrapper[P]:
    raise NotImplementedError

def _[T](callback: Callable[[T], T]) -> None:
    reveal_type(decorate_alias(callback))  # revealed: Wrapper[(T@_, /)]
```

Type variables shared by multiple overloads are preserved as well:

```py
def _[T](value: T) -> None:
    @overload
    def callback(value: T) -> T: ...
    @overload
    def callback(value: T, count: int) -> T: ...
    def callback(value: T, count: int = 1) -> T:
        return value

    # revealed: Wrapper[Overload[(value: T@_) -> Unknown, (value: T@_, count: int) -> Unknown]]
    reveal_type(decorate(callback))
```

A local return type variable is inferred from the argument, even when it appears in a nested
callable with a `ParamSpec`:

```py
def make[**P, R](consume: Callable[[Callable[P, R]], None]) -> Callable[P, R]:
    raise NotImplementedError

def _[**P](consume: Callable[[Callable[P, Any]], None]) -> None:
    reveal_type(make(consume))  # revealed: (**P@_) -> Any
```

The inferred return type also takes precedence over a type parameter default:

```py
def make_with_default[**P, R = bytes](consume: Callable[[Callable[P, R]], None]) -> Callable[P, R]:
    raise NotImplementedError

def _[**P](consume: Callable[[Callable[P, Any]], None], *args: P.args, **kwargs: P.kwargs) -> str:
    callback = make_with_default(consume)
    reveal_type(callback)  # revealed: (**P@_) -> Any
    return callback(*args, **kwargs)
```

## Callable protocols with `ParamSpec` and class constructors

When a class is passed to a function expecting a callable protocol with `ParamSpec`, the `ParamSpec`
should be inferred from the class's constructor signature. This inferred signature must then be used
to validate any additional arguments that use the `ParamSpec` components.

```py
from typing import Protocol

class ParentClass: ...

class MyProto[**P](Protocol):
    def __call__(self, *args: P.args, **kwargs: P.kwargs) -> ParentClass: ...

class MyType(ParentClass):
    def __init__(self, x: int):
        pass

def create[**P](p: MyProto[P], *args: P.args, **kwargs: P.kwargs) -> ParentClass:
    return p(*args, **kwargs)

# When MyType is passed, P should be inferred as [x: int] from MyType's __init__.
# Since create() requires *args: P.args and **kwargs: P.kwargs, and P is [x: int],
# we must provide the `x` argument.

# error: [missing-argument] "No argument provided for required parameter `x`"
create(MyType)

# These should work since we're providing the required argument
create(MyType, 1)
create(MyType, x=1)

# error: [invalid-argument-type]
create(MyType, "wrong type")
```

A class with no required constructor parameters should work without additional arguments:

```py
class NoArgs(ParentClass):
    pass

create(NoArgs)  # OK - P is inferred as []
```

Multiple parameters:

```py
class MultiParam(ParentClass):
    def __init__(self, x: int, y: str):
        pass

# error: [missing-argument]
create(MultiParam)

# error: [missing-argument]
create(MultiParam, 1)

create(MultiParam, 1, "hello")
create(MultiParam, x=1, y="hello")
create(MultiParam, 1, y="hello")

# error: [too-many-positional-arguments]
create(MultiParam, 1, "hello", "extra")

# error: [invalid-argument-type]
create(MultiParam, "wrong", "hello")
```

Optional parameters (default values):

```py
class WithDefaults(ParentClass):
    def __init__(self, x: int, y: str = "default"):
        pass

# error: [missing-argument]
create(WithDefaults)

# OK - y has a default
create(WithDefaults, 1)
create(WithDefaults, 1, "custom")
create(WithDefaults, x=1)
create(WithDefaults, x=1, y="custom")
```

Keyword-only parameters:

```py
class KeywordOnly(ParentClass):
    def __init__(self, *, x: int):
        pass

# error: [missing-argument]
create(KeywordOnly)

# Passing positional where keyword-only is expected
# error: [missing-argument]
# error: [too-many-positional-arguments]
create(KeywordOnly, 1)

create(KeywordOnly, x=1)
```

Positional-only parameters:

```py
class PositionalOnly(ParentClass):
    def __init__(self, x: int, /):
        pass

# error: [missing-argument]
create(PositionalOnly)

create(PositionalOnly, 1)

# error: [positional-only-parameter-as-kwarg]
create(PositionalOnly, x=1)
```

The protocol requires the return type to be `ParentClass`, so passing a class that doesn't inherit
from `ParentClass` should produce an error:

```py
class Unrelated:
    def __init__(self, x: int):
        pass

# error: [invalid-argument-type]
create(Unrelated, 1)
```

When the protocol has parameters before the `ParamSpec` (i.e., `Concatenate`-style signatures), the
callable should still match correctly and `P` should be inferred as empty:

```py
def my_factory(arg: str) -> int:
    return 0

class Factory[**P](Protocol):
    def __call__(self, arg: str, *args: P.args, **kwargs: P.kwargs) -> int: ...

def call_factory[**P](ctr: Factory[P], *args: P.args, **kwargs: P.kwargs) -> int:
    return ctr("", *args, **kwargs)

call_factory(my_factory)
```

## Calling methods on a union of `ParamSpec` specializations

A caller's parameter list can be shared by the receivers while the return type preserves the
relationship between each receiver and its other type argument.

```py
from collections.abc import Callable
from typing import Self

class Box[**P, T]:
    value: T

    def invoke(self, callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> tuple[Self, T]:
        callback(*args, **kwargs)
        return self, self.value

def forward[T, **P](
    a: Box[P, str], b: Box[P, T], cond: bool, callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs
) -> tuple[Box[P, str], str] | tuple[Box[P, T], T]:
    box = a if cond else b
    # error: [invalid-argument-type]
    # error: [invalid-argument-type]
    box.invoke(callback, 1)
    result = box.invoke(callback, *args, **kwargs)  # ok
    # revealed: tuple[Box[P@forward, str], str] | tuple[Box[P@forward, T@forward], T@forward]
    reveal_type(result)
    return result  # ok

def reverse[T, **P](
    a: Box[P, str], b: Box[P, T], cond: bool, callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs
) -> tuple[Box[P, str], str] | tuple[Box[P, T], T]:
    invoke = b.invoke if cond else a.invoke
    return invoke(callback, *args, **kwargs)  # ok
```

## Calling a union of methods with a `ParamSpec`

The caller's `ParamSpec` remains fixed while each method is specialized for its own receiver.

```py
from collections.abc import Callable
from typing import Self

class Box[T]:
    value: T

    def invoke[**P](self, callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> tuple[Self, T]:
        callback(*args, **kwargs)
        return self, self.value

def forward[T, **P](
    a: Box[str], b: Box[T], cond: bool, callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs
) -> tuple[Box[str], str] | tuple[Box[T], T]:
    box = a if cond else b
    result = box.invoke(callback, *args, **kwargs)  # ok
    # revealed: tuple[Box[str], str] | tuple[Box[T@forward], T@forward]
    reveal_type(result)
    # error: [invalid-argument-type]
    # error: [invalid-argument-type]
    # error: [missing-argument]
    # error: [missing-argument]
    box.invoke(callback, 1)
    return result  # ok

def callback(x: int, *, label: str) -> None: ...
def concrete(a: Box[str], b: Box[int], cond: bool):
    box = a if cond else b
    reveal_type(box.invoke(callback, 1, label="ok"))  # revealed: tuple[Box[str], str] | tuple[Box[int], int]
    # error: [invalid-argument-type]
    # error: [invalid-argument-type]
    box.invoke(callback, 1, label=1)
    # error: [missing-argument]
    # error: [missing-argument]
    box.invoke(callback, 1)
```

## Method specialization preserves a callable's parameter list

The callback stored in the owner's type argument can accept different parameters from the callback
passed to its method.

```py
from collections.abc import Callable

class Box[C]:
    @staticmethod
    def get[**P](f: Callable[P, int]) -> C:
        def check(other: Box[Callable[P, int]], f: Callable[[int], int]) -> None:
            callback = other.get(f)
            # revealed: (**P@get) -> int
            reveal_type(callback)
            # error: [missing-argument]
            # error: [invalid-argument-type]
            callback(1)

        raise NotImplementedError
```

## Inferring a shared `ParamSpec` from overloaded methods

The methods in each pair accept some of the same calls, but we currently fail to infer a shared `P`
for `choose`.

`overloaded.pyi`:

```pyi
from typing import Callable, overload

class A: ...
class B(A): ...

def choose[**P](a: Callable[P, int], b: Callable[P, int]) -> Callable[P, int]: ...

class Scope[T]:
    @overload
    def left(self, x: int, /) -> int: ...
    @overload
    def left(self, x: T, /) -> int: ...
    @overload
    def left(self, x: A, /) -> int: ...
    @overload
    def right(self, x: int, /) -> int: ...
    @overload
    def right(self, x: B, /) -> int: ...
    @overload
    def right(self, x: str, /) -> int: ...
    @overload
    def other(self, x: str, /) -> int: ...
    @overload
    def other(self, x: A, /) -> int: ...
    @overload
    def other(self, x: bytes, /) -> int: ...
```

```py
from overloaded import Scope, choose

def f[T](s: Scope[T]):
    # Both first overloads accept `int`. Only `left` accepts every `A`, and only
    # `right` is guaranteed to accept `str`.
    choose(s.left, s.right)  # error: [invalid-argument-type]

    # The first overloads differ, but both methods accept `A` in a later overload.
    # `other` rejects `int`, and `left` need not accept `bytes`.
    choose(s.left, s.other)  # error: [invalid-argument-type]
```
