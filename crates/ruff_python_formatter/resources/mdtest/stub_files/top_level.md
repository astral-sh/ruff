# Top-level definitions in stubs

## Classes that define methods

In a stub file, a single blank line separates a class that defines a method from the next
class or function.

```pyi
class A:
    def __init__(self):
        pass


class B:
    def __init__(self):
        pass


def foo():
    pass
```

```py {data-mdtest="snapshot"}
class A:
    def __init__(self):
        pass

class B:
    def __init__(self):
        pass

def foo():
    pass
```

## Classes with ellipsis bodies

Consecutive classes with only an ellipsis in the body can appear on adjacent lines. A
comment before a class starts a new group.

```pyi
def foo():
    pass


class Del(expr_context):
    ...


class Load(expr_context):
    ...


# Some comment.
class Other(expr_context):
    ...


class Store(expr_context):
    ...
```

```py {data-mdtest="snapshot"}
def foo():
    pass

class Del(expr_context): ...
class Load(expr_context): ...

# Some comment.
class Other(expr_context): ...
class Store(expr_context): ...
```

We keep one blank line before a class that defines a method.

```pyi
class Store(expr_context):
    ...


class Foo(Bar):
    ...


class Baz(Qux):
    def __init__(self):
        pass


class Quux(Qux):
    def __init__(self):
        pass
```

```py {data-mdtest="snapshot"}
class Store(expr_context): ...
class Foo(Bar): ...

class Baz(Qux):
    def __init__(self):
        pass

class Quux(Qux):
    def __init__(self):
        pass
```

If the class has a leading comment, the blank line goes before the comment.

```pyi
class Quux(Qux):
    def __init__(self):
        pass


# Some comment.
class Quuz(Qux):
    def __init__(self):
        pass


def bar():
    ...
```

```py {data-mdtest="snapshot"}
class Quux(Qux):
    def __init__(self):
        pass

# Some comment.
class Quuz(Qux):
    def __init__(self):
        pass

def bar(): ...
```

## Functions with ellipsis bodies

Whether we insert a blank line between two functions depends on the body of the first
function. If it's just an ellipsis, the next function can follow immediately, even if
it has a docstring.

```pyi
def bar():
    ...


def baz():
    ...


def quux():
    """Some docstring."""


def quuz():
    """Some docstring."""
```

```py {data-mdtest="snapshot"}
def bar(): ...
def baz(): ...
def quux():
    """Some docstring."""

def quuz():
    """Some docstring."""
```

## Classes and functions

We separate a function and a class with a blank line even when both bodies are just
ellipses.

```pyi
def quuz():
    """Some docstring."""

def a():
  ...

class Test:
  ...

class Test2(A):
  ...

def b(): ...
# comment
def c(): ...
```

```py {data-mdtest="snapshot"}
def quuz():
    """Some docstring."""

def a(): ...

class Test: ...
class Test2(A): ...

def b(): ...

# comment
def c(): ...
```

## Comments on the header and body

An end-of-line comment on the ellipsis moves up to the header.

```pyi
def c(): ...

class EllipsisWithComment:
    ...  # comment

def function_with_comment():
    ...  # comment
```

```py {data-mdtest="snapshot"}
def c(): ...

class EllipsisWithComment: ...  # comment

def function_with_comment(): ...  # comment
```

If the header already has a comment, the two comments need separate lines. A comment on
its own line before the ellipsis also prevents us from moving the body onto the header.

```pyi
class EllipsisWithMultipleTrailing: # trailing class comment
    ... # trailing ellipsis comment

class EllipsisWithLeadingComment:
    # leading
    ...
```

```py {data-mdtest="snapshot"}
class EllipsisWithMultipleTrailing:  # trailing class comment
    ...  # trailing ellipsis comment

class EllipsisWithLeadingComment:
    # leading
    ...
```

## Decorators

A decorated function can immediately follow a function whose body is an ellipsis.
A decorated class needs a blank line before the decorator.

```pyi
from typing import final


def count1(): ...
def count2(): ...
@final
def count3(): ...
@final
class LockType1: ...

def count4(): ...
```

```py {data-mdtest="snapshot"}
from typing import final

def count1(): ...
def count2(): ...
@final
def count3(): ...

@final
class LockType1: ...

def count4(): ...
```

We also separate a decorated class from the preceding class when both bodies are ellipses.

```pyi
def count4(): ...

class LockType2: ...
class LockType3: ...

@final
class LockType4: ...
```

We insert the blank line after `hello` and preserve the one after `world`, regardless
of the form of the decorator ([#18865](https://github.com/astral-sh/ruff/issues/18865)).

```pyi
def hello(): ...
@lambda _, /: _
class A: ...

def world(): ...

@final
class B: ...
```

```py {data-mdtest="snapshot"}
def hello(): ...

@lambda _, /: _
class A: ...

def world(): ...

@final
class B: ...
```

## Section comments

We preserve the blank lines on both sides of a section comment.

```pyi
class SupportsAnext:
    def __anext__(self): ...

# Comparison protocols

class SupportsDunderLT:
    def __init__(self): ...
```
