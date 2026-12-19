# Function definitions

## Comments in the parameter list

```py
def test(
    # comment

    # another

): ...
```

```snapshot
def test(
    # comment
    # another
): ...
```

## Blank lines between parameters

```py
def test(
    # comment
    a,

    # another

    b,
): ...
```

```snapshot
def test(
    # comment
    a,
    # another
    b,
): ...
```

## Wrapping parameters

```py
def single_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccccccccc):
    pass

def arguments_on_their_own_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccc, ddddddddddddd, eeeeeee):
    pass
```

```snapshot
def single_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccccccccc):
    pass


def arguments_on_their_own_line(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccc, ddddddddddddd, eeeeeee
):
    pass
```

```py
def argument_per_line(aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbb, ccccccccccccccccc, ddddddddddddd, eeeeeeeeeeeeeeee, ffffffffffff):
    pass

def last_pos_only_trailing_comma(a, b, /,):
    pass
```

```snapshot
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

```py
def last_pos_no_trailing_comma(a, b, /):
    pass


def varg_with_leading_comments(
    a, b,
    # comment
    *args
): ...
```

```snapshot
def last_pos_no_trailing_comma(a, b, /):
    pass


def varg_with_leading_comments(
    a,
    b,
    # comment
    *args,
): ...
```

```py
def kwarg_with_leading_comments(
    a, b,
    # comment
    **kwargs
): ...
```

```snapshot
def kwarg_with_leading_comments(
    a,
    b,
    # comment
    **kwargs,
): ...
```

```py
def argument_with_long_default(
    a,
    b = ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc + [
        dddddddddddddddddddd, eeeeeeeeeeeeeeeeeeee, ffffffffffffffffffffffff
    ],
    h = []
):  ...
```

```snapshot
def argument_with_long_default(
    a,
    b=ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
    + [dddddddddddddddddddd, eeeeeeeeeeeeeeeeeeee, ffffffffffffffffffffffff],
    h=[],
): ...
```

```py
def argument_with_long_type_annotation(
    a,
    b: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx | yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy | zzzzzzzzzzzzzzzzzzz = [0, 1, 2, 3],
    h = []
):  ...
```

```snapshot
def argument_with_long_type_annotation(
    a,
    b: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    | yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
    | zzzzzzzzzzzzzzzzzzz = [0, 1, 2, 3],
    h=[],
): ...
```

```py
def test(): ...
```

## Type parameters

```py
def test[
    # comment
    A,

    # another

    B,
](): ...
```

```snapshot
def test[
    # comment
    A,
    # another
    B,
](): ...
```

## Comments on type parameters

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

```snapshot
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

```py
def single_line[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbb, Ccccccccccccccccc]():
    pass

def params_on_their_own_line[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbb, Ccccccccccc, Ddddddddddddd, Eeeeeeee]():
    pass
```

```snapshot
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

```py
def param_per_line[Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Bbbbbbbbbbbbbbb, Ccccccccccccccccc, Ddddddddddddd, Eeeeeeeeeeeeeeeee, ffffffffffff]():
    pass

def single_line_trailing_comma[A, B, C,]():
    pass
```

```snapshot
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

## Comments after a function with an ellipsis body

A comment between a function and an `if` statement can belong to either one.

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

```snapshot
--- stable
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

--- preview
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

```snapshot
def foo(
    b=3 + 2,  # comment
): ...
```

```py
def f11(
    a,
    # positional only comment, leading
    /, # positional only comment, trailing
    b,
):
    pass
```

```snapshot
def f11(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
    b,
):
    pass
```

```py
def f12(
    a=1,
    # positional only comment, leading
    /, # positional only comment, trailing
    b=2,
):
    pass
```

```snapshot
def f12(
    a=1,
    # positional only comment, leading
    /,  # positional only comment, trailing
    b=2,
):
    pass
```

```py
def f13(
    a,
    # positional only comment, leading
    /, # positional only comment, trailing
):
    pass
```

```snapshot
def f13(
    a,
    # positional only comment, leading
    /,  # positional only comment, trailing
):
    pass
```

```py
def f21(
    a=1,
    # keyword only comment, leading
    *, # keyword only comment, trailing
    b=2,
):
    pass
```

```snapshot
def f21(
    a=1,
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    b=2,
):
    pass
```

```py
def f22(
    a,
    # keyword only comment, leading
    *, # keyword only comment, trailing
    b,
):
    pass
```

```snapshot
def f22(
    a,
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    b,
):
    pass
```

```py
def f23(
    a,
    # keyword only comment, leading
    *args, # keyword only comment, trailing
    b,
):
    pass
```

```snapshot
def f23(
    a,
    # keyword only comment, leading
    *args,  # keyword only comment, trailing
    b,
):
    pass
```

```py
def f24(
    # keyword only comment, leading
    *, # keyword only comment, trailing
    a
):
    pass
```

```snapshot
def f24(
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    a,
):
    pass
```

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
```

```snapshot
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
```

```py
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

```snapshot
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

```snapshot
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

```snapshot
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

```py
def f35(
    # keyword only comment, leading
    *, # keyword only comment, trailing
    c,
):
    pass
```

```snapshot
def f35(
    # keyword only comment, leading
    *,  # keyword only comment, trailing
    c,
):
    pass
```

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

```snapshot
def f41(
    a,
    /,  # 1  # 2
    # 3
    *,  # 4  # 5
    c,
):
    pass
```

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

```snapshot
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

```snapshot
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

```py
def f(
    # first
    # second
):
    ...
```

```snapshot
def f(
    # first
    # second
): ...
```

```py
def f(  # first
    # second
):  # third
    ...
```

```py
def f(  # first
):  # second
    ...
```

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

```snapshot
def f(
    a,
    /,
    # first
    b,
    # second
): ...
```

```py
def f(  # first
    *,
    # second
    b
    # third
):
    ...
```

```snapshot
def f(  # first
    *,
    # second
    b,
    # third
): ...
```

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

```snapshot
def f(  # first
    # second
    *,
    # third
    b,
    # fourth
): ...
```

```py
def f(  # first
    a,
    # second
):  # third
    ...
```

```py
def f(  # first
    a
):  # second
    ...
```

```snapshot
def f(  # first
    a,
):  # second
    ...
```

```py
def f(  # first
    a
    # second
):  # third
    ...
```

```snapshot
def f(  # first
    a,
    # second
):  # third
    ...
```

```py
def f(  # first
    a,
    / # second
    ,
    # third
):
    ...
```

```snapshot
def f(  # first
    a,
    # third
    /,  # second
): ...
```

## Assignment expressions in annotations

```py
def this_is_unusual() -> (please := no): ...

def this_is_unusual(x) -> (please := no): ...
```

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
def default_arg_comments2(  #
    x: int  # =
    =  #
    #
    123,  #
    #
):
    print(x)
```

A comment on its own line before `=` stays between the parameter name and its default.
A trailing comment on `=` keeps the default value on the next line.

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

```snapshot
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

## A single parameter and a separator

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

```snapshot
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

```py
def function_with_variadic_generics(*args: *tuple[int]): ...
def function_with_variadic_generics(*args: *tuple[int],): ...
```

```snapshot
def function_with_variadic_generics(*args: *tuple[int]): ...
def function_with_variadic_generics(
    *args: *tuple[int],
): ...
```

## Generic functions

```py
def func[T](lotsoflongargs: T, lotsoflongargs2: T, lotsoflongargs3: T, lotsoflongargs4: T, lotsoflongargs5: T) -> T: ...
```

```snapshot
def func[T](
    lotsoflongargs: T,
    lotsoflongargs2: T,
    lotsoflongargs3: T,
    lotsoflongargs4: T,
    lotsoflongargs5: T,
) -> T: ...
```

## Decorators

```py
@decorator
# comment
def foo[S](x: S) -> S: ...

@decorator
# comment
def foo(x: S) -> S: ...
```

```snapshot
@decorator
# comment
def foo[S](x: S) -> S: ...


@decorator
# comment
def foo(x: S) -> S: ...
```

```py
@decorator
# comment
def foo() -> S: ...

@decorator
# comment
@decorator2
def foo(x: S) -> S: ...
```

```snapshot
@decorator
# comment
def foo() -> S: ...


@decorator
# comment
@decorator2
def foo(x: S) -> S: ...
```

```py
@decorator # comment
def foo(x: S) -> S: ...
```

```snapshot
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

```snapshot
def foo(
    arg: (  # comment with non-return annotation
        int | range | memoryview
        # comment with non-return annotation
    ),
):
    pass
```

```py
def foo(arg: (
        int
        # only after
)):
    pass
```

```snapshot
def foo(
    arg: (
        int
        # only after
    ),
):
    pass
```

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

```py
def args_no_type_annotation(*
    # comment
    args): pass

def args_type_annotation(*
    # comment
    args: int): pass
```

```snapshot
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

```py
def args_trailing_end_of_line_comment(* # comment
    args): pass

def args_blank_line_comment(*

    # comment

    args): pass
```

```snapshot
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

```py
def args_with_leading_parameter_comment(
    # What comes next are arguments
    *
    # with an inline comment
    args): pass
```

```snapshot
def args_with_leading_parameter_comment(
    # What comes next are arguments
    # with an inline comment
    *args,
):
    pass
```

```py
def kargs_no_type_annotation(**
    # comment
    kwargs): pass

def kwargs_type_annotation(**
    # comment
    kwargs: int): pass
```

```snapshot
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

```py
def args_many_comments(
    # before
    *
    # between * and name
    args # trailing args
    # after name
    ): pass
```

```snapshot
def args_many_comments(
    # before
    # between * and name
    *args,  # trailing args
    # after name
):
    pass
```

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

```snapshot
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

```snapshot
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

```py
def preserve_named_param_annotation(x: (value := int)):
    pass


def preserve_yield_param_annotation(x: (yield 1)):
    pass
```

```py
async def preserve_await_param_annotation(x: (await g())):
    pass
```
