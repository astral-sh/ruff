# Return annotations without parameters

There’s nowhere to break inside the empty parameter list. We can put the return annotation on
a line of its own if that helps it fit.

## Strings and names

```py
# String return type that fits on the same line
def no_parameters_string_return_type() -> "ALongIdentifierButDoesntGetParenthesized":
    pass
```

```py
# String return type that exceeds the line length
def no_parameters_overlong_string_return_type() -> (
    "ALongIdentifierButDoesntGetParenthesized"
):
    pass
```

```py
# Name return type that fits on the same line as the function header
def no_parameters_name_return_type() -> ALongIdentifierButDoesntGetParenthesized:
    pass


# Name return type that exceeds the configured line width
def no_parameters_overlong_name_return_type() -> (
    ALongIdentifierButDoesntGetParenthesized
):
    pass
```

## Unions

```py
def test_return_overlong_union() -> (
    A | B | C | DDDDDDDDDDDDDDDDDDDDDDDD | EEEEEEEEEEEEEEEEEEEEEE
):
    pass
```

```py
def test_return_union_with_elements_exceeding_length() -> (
    A
    | B
    | Ccccccccccccccccccccccccccccccccc
    | DDDDDDDDDDDDDDDDDDDDDDDD
    | EEEEEEEEEEEEEEEEEEEEEE
):
    pass
```

## Multiline strings

```py
def test_return_multiline_string_type_annotation() -> """str
    | list[str]
""":
    pass
```

```py
def test_return_multiline_string_binary_expression_return_type_annotation() -> """str
    | list[str]
""" + "b":
    pass
```

```snapshot
def test_return_multiline_string_binary_expression_return_type_annotation() -> (
    """str
    | list[str]
"""
    + "b"
):
    pass
```

## Implicitly concatenated strings

```py
def test_implicit_concatenated_string_return_type() -> "str" "bbbbbbbbbbbbbbbb":
    pass
```

```snapshot
def test_implicit_concatenated_string_return_type() -> "strbbbbbbbbbbbbbbbb":
    pass
```

```py
def test_overlong_implicit_concatenated_string_return_type() -> (
    "liiiiiiiiiiiisssssst[str]" "bbbbbbbbbbbbbbbb"
):
    pass
```

```snapshot
def test_overlong_implicit_concatenated_string_return_type() -> (
    "liiiiiiiiiiiisssssst[str]bbbbbbbbbbbbbbbb"
):
    pass
```

```py
def test_extralong_implicit_concatenated_string_return_type() -> (
    "liiiiiiiiiiiisssssst[str]"
    "bbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccccccccccccccc"
):
    pass
```

## Subscripts

We can split after the opening bracket if the name fits on the header line. If even the name
is too long, we can wrap the return type in parentheses.

```py
def no_parameters_subscript_return_type() -> list[str]:
    pass
```

```py
def no_parameters_overlong_subscript_return_type_with_single_element() -> (
    list[xxxxxxxxxxxxxxxxxxxxx]
):
    pass
```

```snapshot
def no_parameters_overlong_subscript_return_type_with_single_element() -> list[
    xxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py
def no_parameters_subscript_return_type_multiple_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```snapshot
def no_parameters_subscript_return_type_multiple_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx, xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py
def no_parameters_subscript_return_type_multiple_overlong_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```snapshot
def no_parameters_subscript_return_type_multiple_overlong_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
]:
    pass
```

```py
def no_parameters_subscriptreturn_type_with_overlong_value_() -> (
    liiiiiiiiiiiiiiiiiiiiist[
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ]
):
    pass
```

```snapshot
def no_parameters_subscriptreturn_type_with_overlong_value_() -> (
    liiiiiiiiiiiiiiiiiiiiist[
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    ]
):
    pass
```

```py
def no_parameters_overlong_subscript_return_type_with_overlong_single_element() -> (
    list[
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ]
):
    pass
```

```snapshot
def no_parameters_overlong_subscript_return_type_with_overlong_single_element() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

## Expressions with their own brackets

```py
def test_binary_expression_return_type_annotation() -> aaaaaaaaaaaaaaaaaaaaaaaaaa > [
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbbbbbbb,
]:
    pass
```

## Lists

```py
def f() -> [
    a,
    b,
]: pass
```

```snapshot
def f() -> [
    a,
    b,
]:
    pass
```
