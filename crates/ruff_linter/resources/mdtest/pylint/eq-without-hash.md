# `eq-without-hash` (`PLW1641`)

```toml
target-version = "py315"
lint.select = ["PLW1641"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Equality and hashing

A class that defines `__eq__` without explicitly defining `__hash__` becomes unhashable. Ruff
reports the class name.

```py
# snapshot: eq-without-hash
class Person:
    def __init__(self):
        self.name = "monty"

    def __eq__(self, other):
        return isinstance(other, Person) and other.name == self.name
```

```snapshot
error[PLW1641]: Object does not implement `__hash__` method
 --> src/mdtest_snippet.py:2:7
  |
2 | class Person:
  |       ^^^^^^
```

An equality method defined in an `if`, `elif`, or `else` branch is still considered a declaration.

```py
# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqIf:
    if ...:

        def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqElif:
    if ...:
        ...
    elif ...:

        def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqElse:
    if ...:
        ...
    else:

        def __eq__(self, other): ...
```

The check also finds equality methods inside `with` and `for` statements, including a loop `else`.

```py
# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqWith:
    with ...:

        def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqFor:
    for _ in ...:

        def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqForElse:
    for _ in ...:
        ...
    else:

        def __eq__(self, other): ...
```

A `while` body or its `else` branch can declare the method.

```py
# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqWhile:
    while ...:

        def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqWhileElse:
    while ...:
        ...
    else:

        def __eq__(self, other): ...
```

Declarations in a `try` body, exception handler, `else`, or `finally` branch are checked.

```py
# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqTry:
    try:

        def __eq__(self, other): ...
    except Exception:
        ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqTryExcept:
    try:
        ...
    except Exception:

        def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqTryExceptElse:
    try:
        ...
    except Exception:
        ...
    else:

        def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqTryFinally:
    try:
        ...
    finally:

        def __eq__(self, other): ...
```

The same check applies to match cases and declarations nested through several control-flow
constructs.

```py
# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqMatchCase:
    match ...:
        case int():

            def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqMatchCaseWildcard:
    match ...:
        case int():
            ...
        case _:

            def __eq__(self, other): ...


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class MaybeEqDeeplyNested:
    if ...:
        ...
    else:
        with ...:
            for _ in ...:

                def __eq__(self, other): ...
```

Assignments also declare `__eq__`, including chained and conditional assignments and chains with a
non-name target.

```py
def op(a, b):
    return a is b


# snapshot: eq-without-hash
class ChainedEqNe:
    __eq__ = __ne__ = op


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class CondChainedEq:
    if ...:
        __eq__ = __ne__ = op


# error: 7 [eq-without-hash] "Object does not implement `__hash__` method"
class ChainedNonNameTarget:
    x = [0]
    x[0] = __eq__ = op
```

```snapshot
error[PLW1641]: Object does not implement `__hash__` method
   --> src/mdtest_snippet.py:134:7
    |
134 | class ChainedEqNe:
    |       ^^^^^^^^^^^
```

A class can implement `__hash__` or explicitly set it to `None` to declare that instances are
unhashable.

```py
class Language:
    def __init__(self):
        self.name = "python"

    def __eq__(self, other):
        return isinstance(other, Language) and other.name == self.name

    def __hash__(self):
        return hash(self.name)


class MyClass:
    def __eq__(self, other):
        return True

    __hash__ = None
```

A subclass can explicitly reuse a base class hash implementation.

```py
class SingleClass:
    def __eq__(self, other):
        return True

    def __hash__(self):
        return 7


class ChildClass(SingleClass):
    def __eq__(self, other):
        return True

    __hash__ = SingleClass.__hash__
```

Chained assignments that declare both equality and hashing, or explicitly assign `None` to the hash,
are accepted.

```py
class ChainedHashNone:
    __eq__ = op
    __hash__ = _h = None


class ChainedEqAndHash:
    __eq__ = __hash__ = op
```
