## What it does

Checks for classes definitions which will fail at runtime due to "instance memory layout conflicts".

This error is usually caused by attempting to combine multiple classes that define non-empty
`__slots__` in a class's [Method Resolution Order][method-resolution-order] (MRO), or by attempting
to combine multiple builtin classes in a class's MRO.

## Why is this bad?

Inheriting from bases with conflicting instance memory layouts will lead to a `TypeError` at
runtime.

An instance memory layout conflict occurs when CPython cannot determine the memory layout instances
of a class should have, because the instance memory layout of one of its bases conflicts with the
instance memory layout of one or more of its other bases.

For example, if a Python class defines non-empty `__slots__`, this will impact the memory layout of
instances of that class. Multiple inheritance from more than one different class defining non-empty
`__slots__` can cause a layout conflict:

```python
class A:
    __slots__ = ("a", "b")


class B:
    __slots__ = ("a", "b")  # Even if the values are the same


# TypeError: multiple bases have instance lay-out conflict
class C(A, B): ...  # error
```

An instance layout conflict can also be caused by attempting to use multiple inheritance with two
builtin classes, due to the way that these classes are implemented in a CPython C extension:

```python
# TypeError: multiple bases have instance lay-out conflict
class A(int, float): ...  # error
```

Note that pure-Python classes with no `__slots__`, or pure-Python classes with empty `__slots__`,
are always compatible:

```python
class A: ...


class B:
    __slots__ = ()


class C:
    __slots__ = ("a", "b")


# fine
class D(A, B, C): ...
```

Classes that define non-empty `__slots__` are examples of *disjoint bases*. If two disjoint bases
appear in a class's MRO, ty reports an instance layout conflict unless one is a subclass of the
other.

You can use `@disjoint_base` to tell ty that the same restriction applies to a class even if it has
no `__slots__`. This can be especially useful when writing stubs for C extensions whose layout
restrictions aren't otherwise apparent from the stub. For example, the stubs for `int` and `float`
both use the decorator, which is how ty detects the conflict in `class A(int, float)` above.

```python
from typing_extensions import disjoint_base


@disjoint_base
class Base1: ...


@disjoint_base
class Base2: ...


class Combined(Base1, Base2): ...  # error
```

## Known problems

Classes whose `__slots__` values cannot be determined statically are not always considered disjoint
bases by ty. Static definitions can include string literals, fixed-length tuples, and literal lists,
sets, or dictionaries of string literals.

## Further reading

- [CPython documentation: `__slots__`](https://docs.python.org/3/reference/datamodel.html#slots)
- [CPython documentation: Method Resolution Order](https://docs.python.org/3/glossary.html#term-method-resolution-order)
- [CPython documentation: `@typing.disjoint_base`](https://docs.python.org/3/library/typing.html#typing.disjoint_base)
- [Typing specification: `@typing.disjoint_base`](https://typing.python.org/en/latest/spec/directives.html#disjoint-base)

[method-resolution-order]: https://docs.python.org/3/glossary.html#term-method-resolution-order
