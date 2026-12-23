# Comments and parentheses in return annotations

In `-> ()` the parentheses form an empty tuple. The `# type: ignore[override]` comment stays
inside them even when there are no elements to format.

## Comments after an opening parenthesis

```py
def zrevrangebylex(self, name: _Key, max: _Value, min: _Value, start: int | None = None, num: int | None = None) -> (  # type: ignore[override]
): ...

def zrevrangebylex(self, name: _Key, max: _Value, min: _Value, start: int | None = None, num: int | None = None) -> (  # type: ignore[override]
    # comment
): ...
```

```py {data-mdtest="snapshot"}
def zrevrangebylex(
    self,
    name: _Key,
    max: _Value,
    min: _Value,
    start: int | None = None,
    num: int | None = None,
) -> (  # type: ignore[override]
): ...


def zrevrangebylex(
    self,
    name: _Key,
    max: _Value,
    min: _Value,
    start: int | None = None,
    num: int | None = None,
) -> (  # type: ignore[override]
    # comment
): ...
```

When there are elements, we keep the comment on the opening parenthesis. The comma in `1, 2`
makes the annotation a tuple.

```py
def zrevrangebylex(self, name: _Key, max: _Value, min: _Value, start: int | None = None, num: int | None = None) -> (  # type: ignore[override]
    1
): ...

def zrevrangebylex(self, name: _Key, max: _Value, min: _Value, start: int | None = None, num: int | None = None) -> (  # type: ignore[override]
    1, 2
): ...
```

```py {data-mdtest="snapshot"}
def zrevrangebylex(
    self,
    name: _Key,
    max: _Value,
    min: _Value,
    start: int | None = None,
    num: int | None = None,
) -> (  # type: ignore[override]
    1
): ...


def zrevrangebylex(
    self,
    name: _Key,
    max: _Value,
    min: _Value,
    start: int | None = None,
    num: int | None = None,
) -> (  # type: ignore[override]
    1,
    2,
): ...
```

Here the comment is outside the tuple `(1, 2)`, so we keep both pairs of parentheses. A comment
on the opening parenthesis of the parameter list can stay there independently of the annotation.

```py
def zrevrangebylex(self, name: _Key, max: _Value, min: _Value, start: int | None = None, num: int | None = None) -> (  # type: ignore[override]
    (1, 2)
): ...

def handleMatch(  # type: ignore[override] # https://github.com/python/mypy/issues/10197
    self, m: Match[str], data: str
) -> Union[Tuple[None, None, None], Tuple[Element, int, int]]:
    ...
```

```py {data-mdtest="snapshot"}
def zrevrangebylex(
    self,
    name: _Key,
    max: _Value,
    min: _Value,
    start: int | None = None,
    num: int | None = None,
) -> (  # type: ignore[override]
    (1, 2)
): ...


def handleMatch(  # type: ignore[override] # https://github.com/python/mypy/issues/10197
    self, m: Match[str], data: str
) -> Union[Tuple[None, None, None], Tuple[Element, int, int]]: ...
```

A comment after `a: int` lets us drop the parentheses around `int`. Moving it just after `-> (`
makes those parentheses necessary.

```py
def double(a: int # Hello
) -> (int):
    return 2 * a

def double(a: int) -> ( # Hello
    int
):
    return 2*a
```

```py {data-mdtest="snapshot"}
def double(
    a: int,  # Hello
) -> int:
    return 2 * a


def double(
    a: int,
) -> (  # Hello
    int
):
    return 2 * a
```

The comment inside the empty tuple forces the return annotation onto multiple lines. We split
even this short parameter list first and add a comma after the sole parameter.

```py
def double(a: int) -> ( # Hello
):
    return 2*a
```

```py {data-mdtest="snapshot"}
def double(
    a: int,
) -> (  # Hello
):
    return 2 * a
```

## Breaking the parameter list

We split the parameters before the return annotation. A single parameter on its own line gets a
trailing comma. Two parameters can share an indented line without one.

```py
def f(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    ...

def f(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, a) -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    ...
```

```py {data-mdtest="snapshot"}
def f(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
) -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: ...


def f(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, a
) -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: ...
```

A long parameter can force the parameter list to expand. A long return type can force both the
parameter list and the annotation to expand.

```py
def f(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) -> a:
    ...

def f(a) -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    ...
```

```py {data-mdtest="snapshot"}
def f(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
) -> a: ...


def f(
    a,
) -> (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
): ...
```

An empty parameter list stays together. In the first example we wrap the return type. In the
second it's the type parameter list that needs to expand.

```py
def f[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]() -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    ...

def f[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]() -> a:
    ...
```

```py {data-mdtest="snapshot"}
def f[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]() -> (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
): ...


def f[
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
]() -> a: ...
```

When the function has both kinds of parameters, splitting the ordinary parameters can leave room
for the type parameters and the return type.

```py
def f[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    ...

def f[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) -> a:
    ...
```

```py {data-mdtest="snapshot"}
def f[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
) -> aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: ...


def f[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa](
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
) -> a: ...
```

## Breaking the annotation

Breaking inside `Set` lets us remove the extra parentheses around the annotation. The ellipsis
moves up beside the closing bracket.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    Set[
        "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]
):
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...
```

The opening bracket in `Set[` gives us a place to break. An empty parameter list stays on one
line even if it was split in the input.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]:
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]:
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...
```

Adding a parameter gives us another place to break. We split the parameters first, then the
subscript, with or without explicit parentheses around the annotation.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(x) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]:
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(x) -> (
    Set[
        "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]
):
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...
```

A variadic parameter can go on a line of its own too. Even an empty parameter list can span
multiple lines if it contains a comment.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(*args) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]:
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(  # foo
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]:
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    *args,
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(  # foo
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...
```

The comment keeps the empty parameter list expanded. The string inside `Set` needs a line of its
own, so we put the closing bracket beside the colon on the following line.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    # bar
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]:
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    # bar
) -> Set[
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
]: ...
```

A name or a dotted name has no brackets to break inside. With no parameters we wrap the
annotation in parentheses.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx:
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx:
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
): ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
): ...
```

Once we split the parameters, the line with the simple name takes exactly 88 columns. The dotted
name would take 89, so we wrap it in parentheses.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x) -> xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx:
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x) -> xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx:
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx: ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> (
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
): ...
```

The sum fits on its own line. With a parameter to split, it also fits beside `) ->` without the
extra parentheses.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (X + Y + foooooooooooooooooooooooooooooooooooo()):
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(x) -> (X + Y + foooooooooooooooooooooooooooooooooooo()):
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    X + Y + foooooooooooooooooooooooooooooooooooo()
): ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> X + Y + foooooooooooooooooooooooooooooooooooo(): ...
```

The chain of `and` expressions fits in the same space. We don't need to break before either
operator.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (X and Y and foooooooooooooooooooooooooooooooooooo()):
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(x) -> (X and Y and foooooooooooooooooooooooooooooooooooo()):
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    X and Y and foooooooooooooooooooooooooooooooooooo()
): ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> X and Y and foooooooooooooooooooooooooooooooooooo(): ...
```

A union also fits beside `) ->` once the parameter list expands.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (X | Y | foooooooooooooooooooooooooooooooooooo()):
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(x) -> (X | Y | foooooooooooooooooooooooooooooooooooo()):
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    X | Y | foooooooooooooooooooooooooooooooooooo()
): ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> X | Y | foooooooooooooooooooooooooooooooooooo(): ...
```

A trailing comment changes that choice. We keep the parentheses so the comment stays inside the
annotation, before the function's colon.

```py
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    X | Y | foooooooooooooooooooooooooooooooooooo()  # comment
):
    ...

def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(x) -> (
    X | Y | foooooooooooooooooooooooooooooooooooo()  # comment
):
    ...
```

```py {data-mdtest="snapshot"}
def xxxxxxxxxxxxxxxxxxxxxxxxxxxx() -> (
    X | Y | foooooooooooooooooooooooooooooooooooo()  # comment
): ...


def xxxxxxxxxxxxxxxxxxxxxxxxxxxx(
    x,
) -> (
    X | Y | foooooooooooooooooooooooooooooooooooo()  # comment
): ...
```

Here a trailing comma forces the last call to expand. We can break inside that call without
putting parentheses around the whole annotation.

```py
def double() -> first_item and foo.bar.baz().bop(1,):
    return 2 * a
```

```py {data-mdtest="snapshot"}
def double() -> first_item and foo.bar.baz().bop(
    1,
):
    return 2 * a
```

## Comments on the return annotation

Dropping the parentheses would turn `# Hello` into a comment on the function header. On a second
pass the parameter list could then fit on one line.

```py
def double(a: int) -> (
    int # Hello
):
    return 2*a
```

```py {data-mdtest="snapshot"}
def double(
    a: int,
) -> (
    int  # Hello
):
    return 2 * a
```

The same applies to a dotted name and a list. We keep `# Hello` beside the annotation and the
colon on the line below it.

```py
def double(a: int) -> (
    foo.bar # Hello
):
    return 2*a

def double(a: int) -> (
    [int] # Hello
):
    return 2*a
```

```py {data-mdtest="snapshot"}
def double(
    a: int,
) -> (
    foo.bar  # Hello
):
    return 2 * a


def double(
    a: int,
) -> (
    [int]  # Hello
):
    return 2 * a
```

A short union can share a line with the comment. In the longer union we break before `|` and
inside `list[...]`, keeping the comment beside the closing bracket.

```py
def double(a: int) -> (
    int | list[int]  # Hello
):
    pass

def double(a: int) -> (
    int | list[int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int]  # Hello
):
    pass
```

```py {data-mdtest="snapshot"}
def double(
    a: int,
) -> (
    int | list[int]  # Hello
):
    pass


def double(
    a: int,
) -> (
    int
    | list[
        int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int
    ]  # Hello
):
    pass
```

## A subscript in the return annotation

We could split inside `Optional[...]`. Splitting the parameter list first leaves enough room to
keep the entire return annotation beside `) ->`.

```py
def process_board_action(
    payload: WildValue, action_type: Optional[str]
) -> Optional[Tuple[str, str]]:
    pass
```

## Invalid type expressions

Even though `await g()` is not a valid type, we keep the explicit parentheses around it in the
return annotation.

```py
async def preserve_await_return_annotation() -> (await g()):
    pass
```
