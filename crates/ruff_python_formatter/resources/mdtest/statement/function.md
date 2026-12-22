# Function definitions

## Comments in the parameter list

An empty parameter list can still contain comments. We remove the blank lines between them and
before the closing parenthesis.

```py
def test(
    # comment

    # another

): ...
```

```py {data-mdtest="snapshot"}
def test(
    # comment
    # another
): ...
```

## Blank lines between parameters

With actual parameters, we remove the blank lines on either side of the comment introducing `b`.

```py
def test(
    # comment
    a,

    # another

    b,
): ...
```

```py {data-mdtest="snapshot"}
def test(
    # comment
    a,
    # another
    b,
): ...
```

## Wrapping parameters

The first signature fits on one line. When the second one doesn't, we can still keep all five
parameters together on an indented line of 87 columns.

```py
def single_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccccccccc):
    pass

def arguments_on_their_own_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccc, ddddddddddddd, eeeeeee):
    pass
```

```py {data-mdtest="snapshot"}
def single_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccccccccc):
    pass


def arguments_on_their_own_line(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccc, ddddddddddddd, eeeeeee
):
    pass
```

If the parameters don't fit together on one indented line, we put each on its own line. A
trailing comma after `/` forces the same layout for a short list.

```py
def argument_per_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccccccccc, ddddddddddddd, eeeeeeeeeeeeeeee, ffffffffffff):
    pass

def last_pos_only_trailing_comma(a, b, /,):
    pass
```

```py {data-mdtest="snapshot"}
def argument_per_line(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    bbbbbbbbbbbbbbb,
    ccccccccccccccccc,
    ddddddddddddd,
    eeeeeeeeeeeeeeee,
    ffffffffffff,
):
    pass


def last_pos_only_trailing_comma(
    a,
    b,
    /,
):
    pass
```

Without the trailing comma, `/` can end a single-line parameter list. A leading comment on
`*args` still forces a break.

```py
def last_pos_no_trailing_comma(a, b, /):
    pass


def varg_with_leading_comments(
    a, b,
    # comment
    *args
): ...
```

```py {data-mdtest="snapshot"}
def last_pos_no_trailing_comma(a, b, /):
    pass


def varg_with_leading_comments(
    a,
    b,
    # comment
    *args,
): ...
```

A comment introducing `**kwargs` stays above the entire parameter, including both stars.

```py
def kwarg_with_leading_comments(
    a, b,
    # comment
    **kwargs
): ...
```

```py {data-mdtest="snapshot"}
def kwarg_with_leading_comments(
    a,
    b,
    # comment
    **kwargs,
): ...
```

Breaking before `+` lets all three elements of the list in the default value fit on one line. We
remove the spaces around `=` for both unannotated parameters.

```py
def argument_with_long_default(
    a,
    b = ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc + [
        dddddddddddddddddddd, eeeeeeeeeeeeeeeeeeee, ffffffffffffffffffffffff
    ],
    h = []
):  ...
```

```py {data-mdtest="snapshot"}
def argument_with_long_default(
    a,
    b=ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
    + [dddddddddddddddddddd, eeeeeeeeeeeeeeeeeeee, ffffffffffffffffffffffff],
    h=[],
): ...
```

Here the annotation needs several lines. We break before each `|` and keep the default beside
the last member of the union, with spaces around `=`.

```py
def argument_with_long_type_annotation(
    a,
    b: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx | yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy | zzzzzzzzzzzzzzzzzzz = [0, 1, 2, 3],
    h = []
):  ...
```

```py {data-mdtest="snapshot"}
def argument_with_long_type_annotation(
    a,
    b: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    | yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
    | zzzzzzzzzzzzzzzzzzz = [0, 1, 2, 3],
    h=[],
): ...
```

An empty parameter list stays together, with the ellipsis immediately after the header.

```py
def test(): ...
```

## Type parameters

The same blank-line rule applies inside square brackets. We keep each comment directly above the
type parameter it introduces.

```py
def test[
    # comment
    A,

    # another

    B,
](): ...
```

```py {data-mdtest="snapshot"}
def test[
    # comment
    A,
    # another
    B,
](): ...
```

## Comments on type parameters

Comments on the opening bracket and after `D` stay on those lines. The last comment inside the
brackets stays separate from the body comment.

```py
def type_param_comments[ # trailing bracket comment
    # leading comment
    A,

    # in between comment

    B,
    # another leading comment
    C,
    D, # trailing comment
    # leading bracket comment
]():
    # body comment
    pass
```

```py {data-mdtest="snapshot"}
def type_param_comments[  # trailing bracket comment
    # leading comment
    A,
    # in between comment
    B,
    # another leading comment
    C,
    D,  # trailing comment
    # leading bracket comment
]():
    # body comment
    pass
```

## Wrapping type parameters

These five type parameters would fit together in exactly 88 columns. Once the signature wraps,
we put each type parameter on its own line, even though we could keep the ordinary parameters
together above.

```py
def single_line[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbb, Ccccccccccccccccc]():
    pass

def params_on_their_own_line[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbb, Ccccccccccc, Ddddddddddddd, Eeeeeeee]():
    pass
```

```py {data-mdtest="snapshot"}
def single_line[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbb, Ccccccccccccccccc]():
    pass


def params_on_their_own_line[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    Bbbbbbbbbbbbbbb,
    Ccccccccccc,
    Ddddddddddddd,
    Eeeeeeee,
]():
    pass
```

A trailing comma can force the type parameters onto separate lines even if all the names fit
between the square brackets.

```py
def param_per_line[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbb, Ccccccccccccccccc, Ddddddddddddd, Eeeeeeeeeeeeeeeee, ffffffffffff]():
    pass

def single_line_trailing_comma[A, B, C,]():
    pass
```

```py {data-mdtest="snapshot"}
def param_per_line[
    Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    Bbbbbbbbbbbbbbb,
    Ccccccccccccccccc,
    Ddddddddddddd,
    Eeeeeeeeeeeeeeeee,
    ffffffffffff,
]():
    pass


def single_line_trailing_comma[
    A,
    B,
    C,
]():
    pass
```

## A method with an ellipsis body

A method whose entire body is `...` can stay on one line even in a `.py` file. The comment
above the method belongs to the class body, so it doesn't separate the signature from the
ellipsis.

```py
class CachedRepository:
    # Black's `Preview.dummy_implementations`
    def get_release_info(self): ...
```

## Comments after a function with an ellipsis body

The comment above `if True` introduces the `if`, so the two blank lines after
`with_leading_comment` go above the comment. The indented `# a` stays inside `f2`. In preview
we also leave a blank line before each `else`.

```py
# Comment
def with_leading_comment(): ...

# Comment that could be mistaken for a trailing comment of the function declaration when
# looking from the position of the if
# Regression test for https://github.com/python/cpython/blob/ad56340b665c5d8ac1f318964f71697bba41acb7/Lib/logging/__init__.py#L253-L260
if True:
    def f1():
        pass  # a
else:
    pass

# Here it's actually a trailing comment
if True:
    def f2():
        pass
        # a
else:
    pass
```

```py {data-mdtest="snapshot"}
# --- stable
# Comment
def with_leading_comment(): ...


# Comment that could be mistaken for a trailing comment of the function declaration when
# looking from the position of the if
# Regression test for https://github.com/python/cpython/blob/ad56340b665c5d8ac1f318964f71697bba41acb7/Lib/logging/__init__.py#L253-L260
if True:

    def f1():
        pass  # a
else:
    pass

# Here it's actually a trailing comment
if True:

    def f2():
        pass
        # a
else:
    pass

# --- preview
# Comment
def with_leading_comment(): ...


# Comment that could be mistaken for a trailing comment of the function declaration when
# looking from the position of the if
# Regression test for https://github.com/python/cpython/blob/ad56340b665c5d8ac1f318964f71697bba41acb7/Lib/logging/__init__.py#L253-L260
if True:

    def f1():
        pass  # a

else:
    pass

# Here it's actually a trailing comment
if True:

    def f2():
        pass
        # a

else:
    pass
```

## Positional-only and keyword-only parameters

The `/` and `*` separators can have their own comments. Even without a named variadic
parameter, we need the `*` before keyword-only parameters.

```py
def f(arg1=1, *, kwonlyarg1, kwonlyarg2=2):
    pass
```

Regression test for
[#5176](https://github.com/astral-sh/ruff/issues/5176#issuecomment-1598171989).

```py
def foo(
    b=3 + 2  # comment
):
    ...
```

```py {data-mdtest="snapshot"}
def foo(
    b=3 + 2,  # comment
): ...
```

The comments around `/` stay with the positional-only separator. The first stays above it and
the second follows its comma, with or without parameter defaults.

```py
def f11(
    a,
    # positional only comment, leading
    /, # positional only comment, trailing
    b,
):
    pass

def f12(
    a=1,
    # positional only comment, leading
    /, # positional only comment, trailing
    b=2,
):
    pass
```

```py {data-mdtest="snapshot"}
def f11(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
    b,
):
    pass


def f12(
    a=1,
    # positional only comment, leading
    /,  # positional only comment, trailing
    b=2,
):
    pass
```

The positional-only separator can be the last item. Its trailing comment belongs after the
comma.

```py
def f13(
    a,
    # positional only comment, leading
    /, # positional only comment, trailing
):
    pass
```

```py {data-mdtest="snapshot"}
def f13(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
):
    pass
```

A bare `*` marks the start of the keyword-only parameters. We keep the same comment placement
around it with and without defaults.

```py
def f21(
    a=1,
    # keyword only comment, leading
    *, # keyword only comment, trailing
    b=2,
):
    pass

def f22(
    a,
    # keyword only comment, leading
    *, # keyword only comment, trailing
    b,
):
    pass
```

```py {data-mdtest="snapshot"}
def f21(
    a=1,
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    b=2,
):
    pass


def f22(
    a,
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    b,
):
    pass
```

A named variadic parameter can take the place of the bare `*`. We keep the comments on either
side of `*args`.

```py
def f23(
    a,
    # keyword only comment, leading
    *args, # keyword only comment, trailing
    b,
):
    pass
```

```py {data-mdtest="snapshot"}
def f23(
    a,
    # keyword only comment, leading
    *args,  # keyword only comment, trailing
    b,
):
    pass
```

With no positional parameters, the first comment in the parameter list can introduce the bare
`*`.

```py
def f24(
    # keyword only comment, leading
    *, # keyword only comment, trailing
    a
):
    pass
```

```py {data-mdtest="snapshot"}
def f24(
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    a,
):
    pass
```

Here `b` accepts either a positional or a keyword argument. With or without defaults, we keep
the comments on `/` above `b` and those on `*` below it.

```py
def f31(
    a=1,
    # positional only comment, leading
    /, # positional only comment, trailing
    b=2,
    # keyword only comment, leading
    *, # keyword only comment, trailing
    c=3,
):
    pass

def f32(
    a,
    # positional only comment, leading
    /, # positional only comment, trailing
    b,
    # keyword only comment, leading
    *, # keyword only comment, trailing
    c,
):
    pass
```

```py {data-mdtest="snapshot"}
def f31(
    a=1,
    # positional only comment, leading
    /,  # positional only comment, trailing
    b=2,
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    c=3,
):
    pass


def f32(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
    b,
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    c,
):
    pass
```

When `*args` immediately follows `/`, the comment above `*args` stays separate from the trailing
comment on `/`.

```py
def f33(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
    # keyword only comment, leading
    *args, # keyword only comment, trailing
    c,
):
    pass
```

```py {data-mdtest="snapshot"}
def f33(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
    # keyword only comment, leading
    *args,  # keyword only comment, trailing
    c,
):
    pass
```

The two separators can be adjacent. Each has its own leading and trailing comments.

```py
def f34(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
    # keyword only comment, leading
    *, # keyword only comment, trailing
    c,
):
    pass
```

```py {data-mdtest="snapshot"}
def f34(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    c,
):
    pass
```

When `*` starts the parameter list, its leading comment goes above the separator and its
trailing comment follows the comma.

```py
def f35(
    # keyword only comment, leading
    *, # keyword only comment, trailing
    c,
):
    pass
```

```py {data-mdtest="snapshot"}
def f35(
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    c,
):
    pass
```

The comma can start on the line below its separator. We move it up and keep both end-of-line
comments after it.

```py
def f41(
    a,
    / # 1
    , # 2
    # 3
    * # 4
    , # 5
    c,
):
    pass
```

```py {data-mdtest="snapshot"}
def f41(
    a,
    /,  # 1  # 2
    # 3
    *,  # 4  # 5
    c,
):
    pass
```

The comma after each separator moves up to the separator's line. We keep the comments after `/`
in order, but currently move `# 7` ahead of `# 6` to join `# 5` after `*`.

```py
def f42(
    a,
    / # 1
    # 2
    , # 3
    # 4
    * # 5
    # 6
    , # 7
    c,
):
    pass
```

```py {data-mdtest="snapshot"}
def f42(
    a,
    /,  # 1
    # 2
    # 3
    # 4
    *,  # 5  # 7
    # 6
    c,
):
    pass
```

Regression test for [#10281](https://github.com/astral-sh/ruff/issues/10281).

```py
def f43(
    __bar: str,
    /,
    **specifiers: typing.Any,  # noqa: ANN401
) -> int:
    return len(specifiers)
```

## Trailing commas

A trailing comma expands even a single parameter. With keyword-only parameters, a bare `*` gets
its own line too.

```py
def f(a, ): pass
def f(*args, ): pass
def f(**kwds, ): pass
def f(a, *args, ): pass
def f(a, **kwds, ): pass
def f(*args, b, ): pass
def f(*, b, ): pass
def f(*args, **kwds, ): pass
def f(a, *args, b, ): pass
def f(a, *, b, ): pass
def f(a, *args, **kwds, ): pass
def f(*args, b, **kwds, ): pass
def f(*, b, **kwds, ): pass
def f(a, *args, b, **kwds, ): pass
def f(a, *, b, **kwds, ): pass
```

```py {data-mdtest="snapshot"}
def f(
    a,
):
    pass


def f(
    *args,
):
    pass


def f(
    **kwds,
):
    pass


def f(
    a,
    *args,
):
    pass


def f(
    a,
    **kwds,
):
    pass


def f(
    *args,
    b,
):
    pass


def f(
    *,
    b,
):
    pass


def f(
    *args,
    **kwds,
):
    pass


def f(
    a,
    *args,
    b,
):
    pass


def f(
    a,
    *,
    b,
):
    pass


def f(
    a,
    *args,
    **kwds,
):
    pass


def f(
    *args,
    b,
    **kwds,
):
    pass


def f(
    *,
    b,
    **kwds,
):
    pass


def f(
    a,
    *args,
    b,
    **kwds,
):
    pass


def f(
    a,
    *,
    b,
    **kwds,
):
    pass
```

## Comments after the opening parenthesis

The two comments keep the empty parameter list expanded. The ellipsis can still share the line
with the closing parenthesis.

```py
def f(
    # first
    # second
):
    ...
```

```py {data-mdtest="snapshot"}
def f(
    # first
    # second
): ...
```

A comment after the colon keeps the ellipsis on the following line, even with no parameters.

```py
def f(  # first
    # second
):  # third
    ...
```

The comments on `(` and `:` stay in place even when the empty parameter list contains no comment
on a line of its own.

```py
def f(  # first
):  # second
    ...
```

With comments on either side of `b`, we add the trailing comma before the second comment. The
ellipsis still fits after the colon.

```py
def f(
    a,
    /,
    # first
    b
    # second
):
    ...
```

```py {data-mdtest="snapshot"}
def f(
    a,
    /,
    # first
    b,
    # second
): ...
```

A bare `*` introduces the keyword-only parameter. The comment below `*` stays with `b`.

```py
def f(  # first
    *,
    # second
    b
    # third
):
    ...
```

```py {data-mdtest="snapshot"}
def f(  # first
    *,
    # second
    b,
    # third
): ...
```

Adding a comment above `*` leaves the one below it with `b`. The comma goes before the final
comment.

```py
def f(  # first
    # second
    *,
    # third
    b
    # fourth
):
    ...
```

```py {data-mdtest="snapshot"}
def f(  # first
    # second
    *,
    # third
    b,
    # fourth
): ...
```

A comment after the colon keeps the ellipsis on its own line. Whether or not `a` already has a
comma, the comment below it stays inside the parameter list.

```py
def f(  # first
    a,
    # second
):  # third
    ...
```

Here the opening parenthesis and the colon each have a comment. We add the missing comma after
`a` without moving either comment.

```py
def f(  # first
    a
):  # second
    ...
```

```py {data-mdtest="snapshot"}
def f(  # first
    a,
):  # second
    ...
```

We insert the comma after `a` even with a comment on the line below it.

```py
def f(  # first
    a
    # second
):  # third
    ...
```

```py {data-mdtest="snapshot"}
def f(  # first
    a,
    # second
):  # third
    ...
```

We move the comma up beside `/`. This currently puts `# third` above the separator and
`# second` beside it, reversing their order.

```py
def f(  # first
    a,
    / # second
    ,
    # third
):
    ...
```

```py {data-mdtest="snapshot"}
def f(  # first
    a,
    # third
    /,  # second
): ...
```

## Assignment expressions in annotations

An assignment expression needs parentheses in a return annotation, regardless of whether the
function takes any parameters.

```py
def this_is_unusual() -> (please := no): ...

def this_is_unusual(x) -> (please := no): ...
```

```py {data-mdtest="snapshot"}
def this_is_unusual() -> (please := no): ...


def this_is_unusual(x) -> (please := no): ...
```

## A comment before an exception handler

Regression test for [#7465](https://github.com/astral-sh/ruff/issues/7465).

```py
try:
    def test():
        pass
    #comment
except ImportError:
    pass
```

```py {data-mdtest="snapshot"}
try:

    def test():
        pass

    # comment
except ImportError:
    pass
```

## Default values

Regression test for [#7603](https://github.com/astral-sh/ruff/issues/7603).

```py
def default_arg_comments(
    a: str = #a
    "a",
    b: str =
    #b
    "b",
    c: str =( #c
        "c"
    ),
    d: str =(
        #d
        "d"
    )
):
    print(a, b, c, d)
```

```py {data-mdtest="snapshot"}
def default_arg_comments(
    a: str =  # a
    "a",
    b: str =
    # b
    "b",
    c: str = (  # c
        "c"
    ),
    d: str = (
        # d
        "d"
    ),
):
    print(a, b, c, d)
```

The first `=` is part of a comment after `int`. The one that introduces the default stays on the
next line, with its own trailing comment.

```py
def default_arg_comments2(#
        x: int#=
        = #
        #
        123#
        #
):
    print(x)
```

```py {data-mdtest="snapshot"}
def default_arg_comments2(  #
    x: int  # =
    =  #
    #
    123,  #
    #
):
    print(x)
```

A comment before `=` stays with the parameter. Treating it as a comment on the default value
used to put `# after` before `# before` when there were comments on both sides of `=`
([#32009](https://github.com/astral-sh/ruff/pull/32009)).

```py
def comment_before_equals(
    x
    # comment
    = 1,
    y
    # before
    =  # after
    2,
):
    pass
```

```py {data-mdtest="snapshot"}
def comment_before_equals(
    x
    # comment
    =1,
    y
    # before
    =  # after
    2,
):
    pass
```

```py
def comments_in_parameter(
    x=  # before the default
    1,
    y: (
        int  # inside the annotation
    ) =  # after the annotation
    (  # inside the default
        2
    ),
    z: int
    # default value
    = 3,
):
    pass
```

## A single parameter and a separator

When a single parameter shares its line with `/` or `*`, we keep the separator on that line and
leave off the trailing comma.

```py
def function_with_one_argument_and_a_positional_separator(
    argument: str, /
) -> ReallyReallyReallyReallyReallyReallyReallyReallyLongName:
    pass

def function_with_one_argument_and_a_keyword_separator(
    *, argument: str
) -> ReallyReallyReallyReallyReallyReallyReallyReallyLongName:
    pass
```

```py {data-mdtest="snapshot"}
def function_with_one_argument_and_a_positional_separator(
    argument: str, /
) -> ReallyReallyReallyReallyReallyReallyReallyReallyLongName:
    pass


def function_with_one_argument_and_a_keyword_separator(
    *, argument: str
) -> ReallyReallyReallyReallyReallyReallyReallyReallyLongName:
    pass
```

## Unpacked type variable tuples

One star marks the variadic parameter and the other unpacks its annotation. A trailing comma
expands the parameter list without separating either star from its operand.

```py
def function_with_variadic_generics(*args: *tuple[int]): ...
def function_with_variadic_generics(*args: *tuple[int],): ...
```

```py {data-mdtest="snapshot"}
def function_with_variadic_generics(*args: *tuple[int]): ...
def function_with_variadic_generics(
    *args: *tuple[int],
): ...
```

## Generic functions

The type parameter fits beside the function name. Only the list of annotated parameters needs to
expand, leaving the return type and ellipsis together.

```py
def func[T](lotsoflongargs: T, lotsoflongargs2: T, lotsoflongargs3: T, lotsoflongargs4: T, lotsoflongargs5: T) -> T: ...
```

```py {data-mdtest="snapshot"}
def func[T](
    lotsoflongargs: T,
    lotsoflongargs2: T,
    lotsoflongargs3: T,
    lotsoflongargs4: T,
    lotsoflongargs5: T,
) -> T: ...
```

## Decorators

For both the generic and ordinary function, the comment stays between the decorator and the
definition. We separate the two definitions before the second decorator.

```py
@decorator
# comment
def foo[S](x: S) -> S: ...

@decorator
# comment
def foo(x: S) -> S: ...
```

```py {data-mdtest="snapshot"}
@decorator
# comment
def foo[S](x: S) -> S: ...


@decorator
# comment
def foo(x: S) -> S: ...
```

A comment between decorators or between the last decorator and the function stays on its own
line. A comment beside the decorator stays there.

```py
@decorator
# comment
def foo() -> S: ...

@decorator
# comment
@decorator2
def foo(x: S) -> S: ...

@decorator # comment
def foo(x: S) -> S: ...
```

```py {data-mdtest="snapshot"}
@decorator
# comment
def foo() -> S: ...


@decorator
# comment
@decorator2
def foo(x: S) -> S: ...


@decorator  # comment
def foo(x: S) -> S: ...
```

## Comments on annotations

Regression test for [#13369](https://github.com/astral-sh/ruff/issues/13369).

```py
def foo(
    arg: (  # comment with non-return annotation
        int
        # comment with non-return annotation
    ),
):
    pass
```

The same parentheses keep the comments with the parameter annotation when the type is a union.

```py
def foo(
    arg: (  # comment with non-return annotation
        int
        | range
        | memoryview
        # comment with non-return annotation
    ),
):
    pass
```

```py {data-mdtest="snapshot"}
def foo(
    arg: (  # comment with non-return annotation
        int | range | memoryview
        # comment with non-return annotation
    ),
):
    pass
```

A comment below `int` is enough to keep the parentheses around the annotation. We put the
parameter’s comma after the closing parenthesis.

```py
def foo(arg: (
        int
        # only after
)):
    pass
```

```py {data-mdtest="snapshot"}
def foo(
    arg: (
        int
        # only after
    ),
):
    pass
```

The comments above `arg` stay with the parameter, outside the parentheses around `int`.

```py
# Asserts that "incorrectly" placed comments don't *move* by fixing https://github.com/astral-sh/ruff/issues/13369
def foo(
    # comment with non-return annotation
    # comment with non-return annotation
    arg: (int),
):
    pass
```

## Comments between the stars and a parameter name

We move a comment between `*` and `args` above the whole parameter. An annotation stays beside
`*args`.

```py
def args_no_type_annotation(*
    # comment
    args): pass

def args_type_annotation(*
    # comment
    args: int): pass
```

```py {data-mdtest="snapshot"}
def args_no_type_annotation(
    # comment
    *args,
):
    pass


def args_type_annotation(
    # comment
    *args: int,
):
    pass
```

A comment can come between `*` and the parameter name. We move it above the parameter so we can
write `*args` together.

```py
def args_trailing_end_of_line_comment(* # comment
    args): pass

def args_blank_line_comment(*

    # comment

    args): pass
```

```py {data-mdtest="snapshot"}
def args_trailing_end_of_line_comment(
    # comment
    *args,
):
    pass


def args_blank_line_comment(
    # comment
    *args,
):
    pass
```

If the parameter already has a leading comment, we put the comment from between `*` and `args`
immediately below it.

```py
def args_with_leading_parameter_comment(
    # What comes next are arguments
    *
    # with an inline comment
    args): pass
```

```py {data-mdtest="snapshot"}
def args_with_leading_parameter_comment(
    # What comes next are arguments
    # with an inline comment
    *args,
):
    pass
```

The same applies to `**kwargs`, whether or not the parameter has an annotation.

```py
def kargs_no_type_annotation(**
    # comment
    kwargs): pass

def kwargs_type_annotation(**
    # comment
    kwargs: int): pass
```

```py {data-mdtest="snapshot"}
def kargs_no_type_annotation(
    # comment
    **kwargs,
):
    pass


def kwargs_type_annotation(
    # comment
    **kwargs: int,
):
    pass
```

We keep the trailing comment after the comma in `*args,` and leave the final comment on its own
line.

```py
def args_many_comments(
    # before
    *
    # between * and name
    args # trailing args
    # after name
    ): pass
```

```py {data-mdtest="snapshot"}
def args_many_comments(
    # before
    # between * and name
    *args,  # trailing args
    # after name
):
    pass
```

With an annotation, we move the comments between the name and the colon above the parameter. The
comments after the colon stay with `int`.

```py
def args_many_comments_with_type_annotation(
    # before
    *
    # between * and name
    args # trailing args
    # before colon
    :  # after colon
    # before type
    int # trailing type
    # after type
    ): pass
```

```py {data-mdtest="snapshot"}
def args_many_comments_with_type_annotation(
    # before
    # between * and name
    # trailing args
    # before colon
    *args:
    # after colon
    # before type
    int,  # trailing type
    # after type
):
    pass
```

Removing the comment on the colon’s line still leaves a comment introducing `int`, so the type
stays on a separate line.

```py
def args_with_type_annotations_no_after_colon_comment(
    # before
    *
    # between * and name
    args # trailing args
    # before colon
    :
    # before type
    int # trailing type
    # after type
    ): pass
```

```py {data-mdtest="snapshot"}
def args_with_type_annotations_no_after_colon_comment(
    # before
    # between * and name
    # trailing args
    # before colon
    *args:
    # before type
    int,  # trailing type
    # after type
):
    pass
```

## Invalid type expressions

Although neither an assignment expression nor a `yield` expression is a valid type, the parser
accepts both here. We preserve the parentheses around each annotation.

```py
def preserve_named_param_annotation(x: (value := int)):
    pass


def preserve_yield_param_annotation(x: (yield 1)):
    pass
```

We also preserve explicit parentheses around `await` in an async function's parameter
annotation.

```py
async def preserve_await_param_annotation(x: (await g())):
    pass
```
