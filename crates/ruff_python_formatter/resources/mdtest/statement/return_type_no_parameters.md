# Return annotations without parameters

There’s nowhere to break inside the empty parameter list. We can put the return annotation on
a line of its own if that helps it fit.

## Strings and names

```py
# String return type that fits on the same line
def no_parameters_string_return_type() -> "ALongIdentifierButDoesntGetParenthesized":
    pass
```

With no parameters to split, we can move the quoted annotation to its own line by adding
parentheses.

```py
# String return type that exceeds the line length
def no_parameters_overlong_string_return_type() -> (
    "ALongIdentifierButDoesntGetParenthesized"
):
    pass
```

An unquoted name has the same choice of layouts as a string annotation.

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

The union is too wide beside the function name. Enclosing it in parentheses gives all its
members enough space to stay on one indented line.

```py
def test_return_overlong_union() -> (
    A | B | C | DDDDDDDDDDDDDDDDDDDDDDDD | EEEEEEEEEEEEEEEEEEEEEE
):
    pass
```

If the union still doesn't fit on a line of its own, we break before each `|`.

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

The newline belongs to the triple-quoted string. We can keep the opening quotes beside the
return arrow without adding parentheses.

```py
def test_return_multiline_string_type_annotation() -> """str
    | list[str]
""":
    pass
```

Adding `+ "b"` makes the return annotation a binary expression. We wrap it in parentheses and
break before `+`.

```py
def test_return_multiline_string_binary_expression_return_type_annotation() -> """str
    | list[str]
""" + "b":
    pass
```

```py {data-mdtest="snapshot"}
def test_return_multiline_string_binary_expression_return_type_annotation() -> (
    """str
    | list[str]
"""
    + "b"
):
    pass
```

## Implicitly concatenated strings

After joining the two literals, the complete return annotation fits beside the empty parameter
list.

```py
def test_implicit_concatenated_string_return_type() -> "str" "bbbbbbbbbbbbbbbb":
    pass
```

```py {data-mdtest="snapshot"}
def test_implicit_concatenated_string_return_type() -> "strbbbbbbbbbbbbbbbb":
    pass
```

The joined string fits on an indented line but not beside the function name. We keep the
parentheses around the annotation.

```py
def test_overlong_implicit_concatenated_string_return_type() -> (
    "liiiiiiiiiiiisssssst[str]" "bbbbbbbbbbbbbbbb"
):
    pass
```

```py {data-mdtest="snapshot"}
def test_overlong_implicit_concatenated_string_return_type() -> (
    "liiiiiiiiiiiisssssst[str]bbbbbbbbbbbbbbbb"
):
    pass
```

Joining all three strings would take 89 columns on an indented line. We leave the literals on
separate lines.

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

A subscript already has brackets we can break inside. We remove the extra parentheses around
`list[...]`.

```py
def no_parameters_overlong_subscript_return_type_with_single_element() -> (
    list[xxxxxxxxxxxxxxxxxxxxx]
):
    pass
```

```py {data-mdtest="snapshot"}
def no_parameters_overlong_subscript_return_type_with_single_element() -> list[
    xxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

We first try keeping the elements together on one indented line. Only when that fails do we put
each element on its own line.

```py
def no_parameters_subscript_return_type_multiple_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py {data-mdtest="snapshot"}
def no_parameters_subscript_return_type_multiple_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx, xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

Each element is already too long for an indented line. We leave them on separate lines and add a
comma after the last one.

```py
def no_parameters_subscript_return_type_multiple_overlong_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

```py {data-mdtest="snapshot"}
def no_parameters_subscript_return_type_multiple_overlong_elements() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
]:
    pass
```

Here even the name before the opening bracket doesn’t fit after `->`. We need parentheses around
the whole annotation to move the name onto the next line.

```py
def no_parameters_subscriptreturn_type_with_overlong_value_() -> (
    liiiiiiiiiiiiiiiiiiiiist[
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ]
):
    pass
```

```py {data-mdtest="snapshot"}
def no_parameters_subscriptreturn_type_with_overlong_value_() -> (
    liiiiiiiiiiiiiiiiiiiiist[
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx,
    ]
):
    pass
```

The number of elements doesn’t change the rule. As long as `list[` fits, we can drop the outer
parentheses even for a single long element.

```py
def no_parameters_overlong_subscript_return_type_with_overlong_single_element() -> (
    list[
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ]
):
    pass
```

```py {data-mdtest="snapshot"}
def no_parameters_overlong_subscript_return_type_with_overlong_single_element() -> list[
    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
]:
    pass
```

## Expressions with their own brackets

The list on the right gives us a place to break. The comparison can start beside the return
arrow without an extra pair of parentheses.

```py
def test_binary_expression_return_type_annotation() -> aaaaaaaaaaaaaaaaaaaaaaaaaa > [
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbbbbbbb,
]:
    pass
```

## Lists

The trailing comma keeps the list expanded. The function body starts on the line after the
closing bracket.

```py
def f() -> [
    a,
    b,
]: pass
```

```py {data-mdtest="snapshot"}
def f() -> [
    a,
    b,
]:
    pass
```
