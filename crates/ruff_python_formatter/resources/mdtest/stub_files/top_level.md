# Top-level definitions in stubs

## Class and function bodies

Ruff separates classes with multiline bodies by one blank line. Classes whose bodies
contain only an ellipsis can appear on consecutive lines, as can function stubs.

```pyi
class A:
    def __init__(self):
        pass


class B:
    def __init__(self):
        pass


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


class Foo(Bar):
    ...


class Baz(Qux):
    def __init__(self):
        pass


class Quux(Qux):
    def __init__(self):
        pass


# Some comment.
class Quuz(Qux):
    def __init__(self):
        pass


def bar():
    ...


def baz():
    ...


def quux():
    """Some docstring."""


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

class EllipsisWithComment:
    ...  # comment

def function_with_comment():
    ...  # comment

class EllipsisWithMultipleTrailing: # trailing class comment
    ... # trailing ellipsis comment

class EllipsisWithLeadingComment:
    # leading
    ...
```

```snapshot
class A:
    def __init__(self):
        pass

class B:
    def __init__(self):
        pass

def foo():
    pass

class Del(expr_context): ...
class Load(expr_context): ...

# Some comment.
class Other(expr_context): ...
class Store(expr_context): ...
class Foo(Bar): ...

class Baz(Qux):
    def __init__(self):
        pass

class Quux(Qux):
    def __init__(self):
        pass

# Some comment.
class Quuz(Qux):
    def __init__(self):
        pass

def bar(): ...
def baz(): ...
def quux():
    """Some docstring."""

def quuz():
    """Some docstring."""

def a(): ...

class Test: ...
class Test2(A): ...

def b(): ...

# comment
def c(): ...

class EllipsisWithComment: ...  # comment

def function_with_comment(): ...  # comment

class EllipsisWithMultipleTrailing:  # trailing class comment
    ...  # trailing ellipsis comment

class EllipsisWithLeadingComment:
    # leading
    ...
```

## Decorators

A decorated function can follow another function directly. A decorated class starts a new
group, with a blank line before the decorator.

```pyi
from typing import final


def count1(): ...
def count2(): ...
@final
def count3(): ...
@final
class LockType1: ...

def count4(): ...

class LockType2: ...
class LockType3: ...

@final
class LockType4: ...
```

```snapshot
from typing import final

def count1(): ...
def count2(): ...
@final
def count3(): ...

@final
class LockType1: ...

def count4(): ...

class LockType2: ...
class LockType3: ...

@final
class LockType4: ...
```

## Decorated classes after functions

Ruff separates the decorator from the preceding function for both a lambda and a
named decorator.

```pyi
# Issue #18865: Decorated classes below functions should be separated with blank lines
def hello(): ...
@lambda _, /: _
class A: ...

def world(): ...

@final
class B: ...
```

```snapshot
# Issue #18865: Decorated classes below functions should be separated with blank lines
def hello(): ...

@lambda _, /: _
class A: ...

def world(): ...

@final
class B: ...
```

## Section comments

Ruff preserves the blank lines on both sides of a section comment.

```pyi
class SupportsAnext:
    def __anext__(self): ...

# Comparison protocols

class SupportsDunderLT:
    def __init__(self): ...
```
