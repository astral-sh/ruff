# Class definitions

Comments inside the list of base classes can affect whether we keep the parentheses.

## Base classes

The blank line after the comment separates it from the class. We leave two blank lines before
the top-level definition, even with the bases and metaclass spread across several lines.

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

```py {data-mdtest="snapshot"}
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

With fewer bases the header fits on one line. We keep the extra parentheses around the first
base.

```py
class Test((Aaaaaaaaaaaaaaaaa), Bbbbbbbbbbbbbbbb, metaclass=meta):
    pass
```

Comments can follow the opening parenthesis, individual bases and the `metaclass` keyword
argument. Each stays with the part of the header it describes.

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

```py {data-mdtest="snapshot"}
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

We also keep parentheses around a single base. A long sum in the base list can break before each
`+` without another pair of parentheses.

```py
class Test((Aaaa)):
    ...


class Test(aaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbb + cccccccccccccccccccccccc + dddddddddddddddddddddd + eeeeeeeee, ffffffffffffffffff, gggggggggggggggggg):
    pass
```

```py {data-mdtest="snapshot"}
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

When one term is a product, we keep the multiplication together and break before the additions.

```py
class Test(aaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbb * cccccccccccccccccccccccc + dddddddddddddddddddddd + eeeeeeeee, ffffffffffffffffff, gggggggggggggggggg):
    pass

class TestTrailingComment1(Aaaa): # trailing comment
    pass
```

```py {data-mdtest="snapshot"}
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

The trailing comment stays beside the colon whether the class has type parameters, a base class
or both.

```py
class TestTrailingComment2: # trailing comment
    pass


class TestTrailingComment3[T]: # trailing comment
    pass


class TestTrailingComment4[T](A): # trailing comment
    pass
```

```py {data-mdtest="snapshot"}
class TestTrailingComment2:  # trailing comment
    pass


class TestTrailingComment3[T]:  # trailing comment
    pass


class TestTrailingComment4[T](A):  # trailing comment
    pass
```

## Class docstrings and comments

The class docstring can start directly below the header or a leading comment. Neither needs a
blank line before the docstring.

```py
class Test:
    """Docstring"""


class Test:
    # comment
    """Docstring"""
```

When an assignment follows the docstring, we separate them with a blank line. A comment
introducing the assignment goes below that blank line.

```py
class Test:
    """Docstring"""
    x = 1


class Test:
    """Docstring"""
    # comment
    x = 1
```

```py {data-mdtest="snapshot"}
class Test:
    """Docstring"""

    x = 1


class Test:
    """Docstring"""

    # comment
    x = 1
```

We remove the blank line immediately after the class header, whether the next line holds the
docstring or a comment. A blank line between that comment and the docstring stays in place.

```py
class Test:

    """Docstring"""


class Test:
    # comment

    """Docstring"""


class Test:

    # comment

    """Docstring"""
```

```py {data-mdtest="snapshot"}
class Test:
    """Docstring"""


class Test:
    # comment

    """Docstring"""


class Test:
    # comment

    """Docstring"""
```

When there's also an assignment, the blank line goes after the docstring. If a comment
introduces the assignment, we put the blank line above that comment.

```py
class Test:

    """Docstring"""
    x = 1


class Test:

    """Docstring"""
    # comment
    x = 1
```

```py {data-mdtest="snapshot"}
class Test:
    """Docstring"""

    x = 1


class Test:
    """Docstring"""

    # comment
    x = 1
```

## Empty parentheses

Even an end-of-line comment just inside the opening parenthesis can move after the colon. We
remove the empty base list in both cases.

```py
class C(): # comment
    pass


class C(  # comment
):
    pass
```

```py {data-mdtest="snapshot"}
class C:  # comment
    pass


class C:  # comment
    pass
```

A comment on its own line inside an empty base list keeps the parentheses in place.

```py
class C(
    # comment
):
    pass
```

A comment after the colon stays there when we drop the empty parentheses. If there's a base
class, we keep the comments introducing it inside the parentheses.

```py
class C(): # comment
    pass


class C(  # comment
    # comment
    1
):
    pass
```

```py {data-mdtest="snapshot"}
class C:  # comment
    pass


class C(  # comment
    # comment
    1
):
    pass
```

A comment below the last base stays inside the parentheses. We don’t add a comma after the
single base.

```py
class C(
    1
    # comment
):
    pass
```

A comment between a decorator and the class header doesn't prevent us from moving the ellipsis
up to the header.

```py
@dataclass
# Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
class AltCLIPOutput(ModelOutput):
    ...
```

```py {data-mdtest="snapshot"}
@dataclass
# Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
class AltCLIPOutput(ModelOutput): ...
```

A comment beside the opening parenthesis moves after the ellipsis when we remove the empty base
list. A comment on its own line keeps the parentheses, but the ellipsis can still move up beside
the colon.

```py
@dataclass
class AltCLIPOutput( # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
):
    ...


@dataclass
class AltCLIPOutput(
    # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
):
    ...
```

```py {data-mdtest="snapshot"}
@dataclass
class AltCLIPOutput: ...  # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP


@dataclass
class AltCLIPOutput(
    # Copied from transformers.models.clip.modeling_clip.CLIPOutput with CLIP->AltCLIP
): ...
```

## Type parameters

When the type parameters need separate lines, we keep `*` and `**` attached to their names and
add a comma after the last parameter.

```py
class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, Cccccccccccccccccccccc]:
    pass


class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, *Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, **Cccccccccccccccccccccc]:
    pass
```

```py {data-mdtest="snapshot"}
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

The `*` of a variadic type parameter stays next to its name when the type parameter list
expands.

```py
class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]:
    pass


class TestTypeParams[*Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]:
    pass
```

```py {data-mdtest="snapshot"}
class TestTypeParams[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
]:
    pass


class TestTypeParams[
    *Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
]:
    pass
```

A long parameter specification keeps both stars next to its name. With shorter names, all three
kinds of type parameter fit between the brackets on one line.

```py
class TestTypeParams[**Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]:
    pass


class TestTypeParams[**P, *Ts, T]:
    pass
```

```py {data-mdtest="snapshot"}
class TestTypeParams[
    **Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
]:
    pass


class TestTypeParams[**P, *Ts, T]:
    pass
```

The opening bracket can have its own comment, separate from the comment introducing the first
type parameter.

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

```py {data-mdtest="snapshot"}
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

Type parameters and base classes have separate delimiters. We can split inside the square
brackets and keep a short base list beside `]`.

```py
class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](B, C, D):
    pass



class TestTypeParams[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, Cccccccccccccccccccccccc, Ddddddddddddddddddddddddd):
    pass
```

```py {data-mdtest="snapshot"}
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

With short type parameters and a single keyword argument, both lists fit on the header line.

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

The comment stays between the decorator and the class header. We put the two blank lines
separating the classes before the second decorator.

```py
@decorator
# comment
class Foo1: ...

@decorator
# comment
class Foo2(Foo1): ...
```

```py {data-mdtest="snapshot"}
@decorator
# comment
class Foo1: ...


@decorator
# comment
class Foo2(Foo1): ...
```

A comment can go between the decorator and a generic class or follow the decorator on the same
line. We leave two blank lines between the decorated classes.

```py
@decorator
# comment
class Foo3[T]: ...

@decorator  # comment
class Foo4: ...
```

```py {data-mdtest="snapshot"}
@decorator
# comment
class Foo3[T]: ...


@decorator  # comment
class Foo4: ...
```

With two decorators, a comment between them stays directly above the second decorator.

```py
@decorator
# comment
@decorator2
class Foo5: ...
```
