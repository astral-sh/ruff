# Return annotations with parameters

Breaking the parameter list moves the closing parenthesis and the return annotation to a new
line. This can leave enough room for the entire annotation.

## Strings and names

```py
# String return type that fits on the same line
def parameters_string_return_type(a) -> "ALongIdentifierButDoesntGetParenthesized":
    pass
```

A longer function name leaves less room for the return type. Splitting the parameter list lets
the quoted type fit beside `) ->`.

```py
# String return type that exceeds the line length
def parameters_overlong_string_return_type(
    a,
) -> "ALongIdentifierButDoesntGetParenthesized":
    pass
```

The same break works when the annotation is an unquoted name.

```py
# Name return type that fits on the same line as the function header
def parameters_name_return_type(a) -> ALongIdentifierButDoesntGetParenthesized:
    pass


# Name return type that exceeds the configured line width
def parameters_overlong_name_return_type(
    a,
) -> ALongIdentifierButDoesntGetParenthesized:
    pass
```

## Unions

With `a` on a line of its own, the entire union fits beside the closing parenthesis. We don't
need to wrap the annotation.

```py
def test_return_overlong_union(
    a,
) -> A | B | C | DDDDDDDDDDDDDDDDDDDDDDDD | EEEEEEEEEEEEEEEEEEEEEE:
    pass
```

Here the union is too wide even after we split the parameters. We put parentheses around it and
break before each `|`.

```py
def test_return_union_with_elements_exceeding_length(
    a,
) -> (
    A
    | B
    | Ccccccccccccccccccccccccccccccccc
    | DDDDDDDDDDDDDDDDDDDDDDDD
    | EEEEEEEEEEEEEEEEEEEEEE
):
    pass
```

## Multiline strings

The triple-quoted annotation spans several lines, so we expand the parameter list as well. The
opening quotes stay beside the return arrow.

```py
def test_return_multiline_string_type_annotation(a) -> """str
    | list[str]
""":
    pass
```

```py {data-mdtest="snapshot"}
def test_return_multiline_string_type_annotation(
    a,
) -> """str
    | list[str]
""":
    pass
```

Adding `+ "b"` gives us a binary expression. We wrap the return annotation and break before `+`,
leaving the line breaks inside the triple-quoted string intact.

```py
def test_return_multiline_string_binary_expression_return_type_annotation(a) -> """str
    | list[str]
""" + "b":
    pass
```

```py {data-mdtest="snapshot"}
def test_return_multiline_string_binary_expression_return_type_annotation(
    a,
) -> (
    """str
    | list[str]
"""
    + "b"
):
    pass
```

## Implicitly concatenated strings

Joining the two literals leaves room for both `a` and the return annotation on the same line as
the function name.

```py
def test_implicit_concatenated_string_return_type(a) -> "str" "bbbbbbbbbbbbbbbb":
    pass
```

```py {data-mdtest="snapshot"}
def test_implicit_concatenated_string_return_type(a) -> "strbbbbbbbbbbbbbbbb":
    pass
```

Once the parameter list spans several lines, the two strings fit together beside `) ->` as a
single literal.

```py
def test_overlong_implicit_concatenated_string_return_type(
    a,
) -> "liiiiiiiiiiiisssssst[str]" "bbbbbbbbbbbbbbbb":
    pass
```

```py {data-mdtest="snapshot"}
def test_overlong_implicit_concatenated_string_return_type(
    a,
) -> "liiiiiiiiiiiisssssst[str]bbbbbbbbbbbbbbbb":
    pass
```

Even after splitting the parameters, the three strings are too long to join. We keep them on
separate lines inside parentheses.

```py
def test_extralong_implicit_concatenated_string_return_type(
    a,
) -> (
    "liiiiiiiiiiiisssssst[str]"
    "bbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccccccccccccccc"
):
    pass
```

## Subscripts

```py
def parameters_subscript_return_type(a) -> list[str]:
    pass
```

The subscript fits beside `) ->` once we split the parameters. We add the trailing comma after
`a`.

```py
def parameters_overlong_subscript_return_type_with_single_element(
    a
) -> list[xxxxxxxxxxxxxxxxxxxxx]:
    pass
```

```py {data-mdtest="snapshot"}
def parameters_overlong_subscript_return_type_with_single_element(
    a,
) -> list[xxxxxxxxxxxxxxxxxxxxx]:
    pass
```

Both elements fit on one indented line between the brackets. We add a comma after `a` but leave
the last element of the subscript without one.

```py
def parameters_subscript_return_type_multiple_elements(a) -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py {data-mdtest="snapshot"}
def parameters_subscript_return_type_multiple_elements(
    a,
) -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx, xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

With longer names we need one line per element. We add a trailing comma inside the square
brackets too.

```py
def parameters_subscript_return_type_multiple_overlong_elements(a) -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py {data-mdtest="snapshot"}
def parameters_subscript_return_type_multiple_overlong_elements(
    a,
) -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
]:
    pass
```

A longer name before the opening bracket still fits beside `) ->`. We can join the two elements
on the next line.

```py
def parameters_subscriptreturn_type_with_overlong_value_(
    a
) -> liiiiiiiiiiiiiiiiiiiiist[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py {data-mdtest="snapshot"}
def parameters_subscriptreturn_type_with_overlong_value_(
    a,
) -> liiiiiiiiiiiiiiiiiiiiist[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx, xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

With just one element we add a comma after the function parameter, but none inside `list[...]`.
A comma there would make the index a tuple.

```py
def parameters_overlong_subscript_return_type_with_overlong_single_element(
    a
) -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py {data-mdtest="snapshot"}
def parameters_overlong_subscript_return_type_with_overlong_single_element(
    a,
) -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

The indentation alone takes 88 columns inside the subscript. Even `int` and `float` get separate
lines, and we add a trailing comma after `float`.

```py
def a():
    def b():
        def c():
            def d():
                def e():
                    def f():
                        def g():
                            def h():
                                def i():
                                    def j():
                                        def k():
                                            def l():
                                                def m():
                                                    def n():
                                                        def o():
                                                            def p():
                                                                def q():
                                                                    def r():
                                                                        def s():
                                                                            def t():
                                                                                def u():
                                                                                    def thiiiiiiiiiiiiiiiiiis_iiiiiiiiiiiiiiiiiiiiiiiiiiiiiis_veeeeeeeeeeedooooong(
                                                                                        a,
                                                                                    ) -> list[
                                                                                        int,
                                                                                        float
                                                                                    ]: ...
```

```py {data-mdtest="snapshot"}
def a():
    def b():
        def c():
            def d():
                def e():
                    def f():
                        def g():
                            def h():
                                def i():
                                    def j():
                                        def k():
                                            def l():
                                                def m():
                                                    def n():
                                                        def o():
                                                            def p():
                                                                def q():
                                                                    def r():
                                                                        def s():
                                                                            def t():
                                                                                def u():
                                                                                    def thiiiiiiiiiiiiiiiiiis_iiiiiiiiiiiiiiiiiiiiiiiiiiiiiis_veeeeeeeeeeedooooong(
                                                                                        a,
                                                                                    ) -> list[
                                                                                        int,
                                                                                        float,
                                                                                    ]: ...
```

## A trailing comma in the return type

The first line of the input fits in exactly 88 columns. The trailing comma keeps the subscript
expanded, so we split the parameter list too.

```py
def parameters_subscriptreturn_type_with_overlong_value_(a) -> liiiiiiiiiiiiiiiiiiiiist[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
]:
    pass
```

```py {data-mdtest="snapshot"}
def parameters_subscriptreturn_type_with_overlong_value_(
    a,
) -> liiiiiiiiiiiiiiiiiiiiist[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
]:
    pass
```

## Expressions with their own brackets

The comparison fits beside the closing parenthesis up to the opening bracket of the list. The
list itself supplies the remaining line breaks.

```py
def test_return_multiline_string_binary_expression_return_type_annotation(
    a,
) -> aaaaaaaaaaaaaaaaaaaaaaaaaa > [
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbbbbbbb,
]:
    pass
```
