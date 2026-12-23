# Top-level definitions

We can omit the two blank lines after a function whose body is just `...`. Two consecutive
classes still get two blank lines even if both bodies are just `...`.

```py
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


class Del(expr_context): ...


class Load(expr_context): ...


# Some comment.
class Other(expr_context): ...


class Store(expr_context): ...


class Foo(Bar): ...
```

We put two blank lines above the comment introducing `Quuz`. The ellipsis bodies let `bar`,
`baz` and `quux` stay together. The body of `quux` contains a docstring, so we leave two blank
lines before `quuz`.

```py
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
```

```py {data-mdtest="snapshot"}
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
```
