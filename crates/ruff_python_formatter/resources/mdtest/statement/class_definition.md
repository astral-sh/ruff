# Class definitions

Comments inside the list of base classes can affect whether we keep the parentheses.

## Base classes

```py
# comment

class Test(
    Aaaaaaaaaaaaaaaaa,
    Bbbbbbbbbbbbbbbb,
    DDDDDDDDDDDDDDDD,
    EEEEEEEEEEEEEE,
    metaclass=meta,
):
    pass
```

```snapshot
# comment


class Test(
    Aaaaaaaaaaaaaaaaa,
    Bbbbbbbbbbbbbbbb,
    DDDDDDDDDDDDDDDD,
    EEEEEEEEEEEEEE,
    metaclass=meta,
):
    pass
```

```py
class Test((Aaaaaaaaaaaaaaaaa), Bbbbbbbbbbbbbbbb, metaclass=meta):
    pass
```

```py
class Test( # trailing class comment
    Aaaaaaaaaaaaaaaaa, # trailing comment

    # in between comment

    Bbbbbbbbbbbbbbbb,
    # another leading comment
    DDDDDDDDDDDDDDDD,
    EEEEEEEEEEEEEE,
    # meta comment
    metaclass=meta, # trailing meta comment
):
    pass
```

```snapshot
class Test(  # trailing class comment
    Aaaaaaaaaaaaaaaaa,  # trailing comment
    # in between comment
    Bbbbbbbbbbbbbbbb,
    # another leading comment
    DDDDDDDDDDDDDDDD,
    EEEEEEEEEEEEEE,
    # meta comment
    metaclass=meta,  # trailing meta comment
):
    pass
```

```py
class Test((Aaaa)):
    ...


class Test(aaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbb + cccccccccccccccccccccccc + dddddddddddddddddddddd + eeeeeeeee, ffffffffffffffffff, gggggggggggggggggg):
    pass
```

```snapshot
class Test((Aaaa)): ...


class Test(
    aaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbb
    + cccccccccccccccccccccccc
    + dddddddddddddddddddddd
    + eeeeeeeee,
    ffffffffffffffffff,
    gggggggggggggggggg,
):
    pass
```

```py
class Test(aaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbb * cccccccccccccccccccccccc + dddddddddddddddddddddd + eeeeeeeee, ffffffffffffffffff, gggggggggggggggggg):
    pass

class TestTrailingComment1(Aaaa): # trailing comment
    pass
```

```snapshot
class Test(
    aaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbb * cccccccccccccccccccccccc
    + dddddddddddddddddddddd
    + eeeeeeeee,
    ffffffffffffffffff,
    gggggggggggggggggg,
):
    pass


class TestTrailingComment1(Aaaa):  # trailing comment
    pass
```

```py
class TestTrailingComment2: # trailing comment
    pass


class TestTrailingComment3[T]: # trailing comment
    pass
```

```snapshot
class TestTrailingComment2:  # trailing comment
    pass


class TestTrailingComment3[T]:  # trailing comment
    pass
```

```py
class TestTrailingComment4[T](A): # trailing comment
    pass
```

```snapshot
class TestTrailingComment4[T](A):  # trailing comment
    pass
```

## Class docstrings and comments

```py
class Test:
    """Docstring"""


class Test:
    # comment
    """Docstring"""
```

```py
class Test:
    """Docstring"""
    x = 1


class Test:
    """Docstring"""
    # comment
    x = 1
```

```snapshot
class Test:
    """Docstring"""

    x = 1


class Test:
    """Docstring"""

    # comment
    x = 1
```

```py
class Test:

    """Docstring"""


class Test:
    # comment

    """Docstring"""
```

```snapshot
class Test:
    """Docstring"""


class Test:
    # comment

    """Docstring"""
```

```py
class Test:

    # comment

    """Docstring"""
```

```snapshot
class Test:
    # comment

    """Docstring"""
```

```py
class Test:

    """Docstring"""
    x = 1
```

```snapshot
class Test:
    """Docstring"""

    x = 1
```

```py
class Test:

    """Docstring"""
    # comment
    x = 1
```

```snapshot
class Test:
    """Docstring"""

    # comment
    x = 1
```

## Empty parentheses

```py
class C(): # comment
    pass


class C(  # comment
):
    pass
```

```snapshot
class C:  # comment
    pass


class C:  # comment
    pass
```

```py
class C(
    # comment
):
    pass
```

```py
class C(): # comment
    pass


class C(  # comment
    # comment
    1
):
    pass
```

```snapshot
class C:  # comment
    pass


class C(  # comment
    # comment
    1
):
    pass
```

```py
class C(
    1
    # comment
):
    pass
```

```py
@dataclass
# Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
class AltCLIPOutput(ModelOutput):
    ...
```

```snapshot
@dataclass
# Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
class AltCLIPOutput(ModelOutput): ...
```

```py
@dataclass
class AltCLIPOutput( # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
):
    ...
```

```snapshot
@dataclass
class AltCLIPOutput: ...  # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
```

```py
@dataclass
class AltCLIPOutput(
    # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
):
    ...
```

```snapshot
@dataclass
class AltCLIPOutput(
    # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
): ...
```

## Type parameters

```py
class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, Cccccccccccccccccccccc]:
    pass


class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, *Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, **Cccccccccccccccccccccc]:
    pass
```

```snapshot
class TestTypeParams[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
    Cccccccccccccccccccccc,
]:
    pass


class TestTypeParams[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    *Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
    **Cccccccccccccccccccccc,
]:
    pass
```

```py
class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]:
    pass


class TestTypeParams[*Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]:
    pass
```

```snapshot
class TestTypeParams[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
]:
    pass


class TestTypeParams[
    *Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
]:
    pass
```

```py
class TestTypeParams[**Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]:
    pass


class TestTypeParams[**P, *Ts, T]:
    pass
```

```snapshot
class TestTypeParams[
    **Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
]:
    pass


class TestTypeParams[**P, *Ts, T]:
    pass
```

```py
class TestTypeParams[ # trailing bracket comment
    # leading comment
    A,

    # in between comment

    B,
    # another leading comment
    C,
    D, # trailing comment
    # leading bracket comment
]:
    pass
```

```snapshot
class TestTypeParams[  # trailing bracket comment
    # leading comment
    A,
    # in between comment
    B,
    # another leading comment
    C,
    D,  # trailing comment
    # leading bracket comment
]:
    pass
```

```py
class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](B, C, D):
    pass



class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, Cccccccccccccccccccccccc, Ddddddddddddddddddddddddd):
    pass
```

```snapshot
class TestTypeParams[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
](B, C, D):
    pass


class TestTypeParams[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
](
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
    Cccccccccccccccccccccccc,
    Ddddddddddddddddddddddddd,
):
    pass
```

```py
class TestTypeParams[A, B, C](meta=Aaaaaaaaaaaaaaaaaaaaaa):
    pass
```

## Class attributes after a method

Regression test for [#7001](https://github.com/astral-sh/ruff/pull/7001).

```py
class QuerySet(AltersData):
    """Represent a lazy database lookup for a set of objects."""

    def as_manager(cls):
        # Address the circular dependency between `Queryset` and `Manager`.
        from django.db.models.manager import Manager

        manager = Manager.from_queryset(cls)()
        manager._built_with_as_manager = True
        return manager

    as_manager.queryset_only = True
    as_manager = classmethod(as_manager)
```

## Decorators

```py
@decorator
# comment
class Foo1: ...

@decorator
# comment
class Foo2(Foo1): ...
```

```snapshot
@decorator
# comment
class Foo1: ...


@decorator
# comment
class Foo2(Foo1): ...
```

```py
@decorator
# comment
class Foo3[T]: ...

@decorator  # comment
class Foo4: ...
```

```snapshot
@decorator
# comment
class Foo3[T]: ...


@decorator  # comment
class Foo4: ...
```

```py
@decorator
# comment
@decorator2
class Foo5: ...
```
