# Unary expressions

A comment between a unary operator and its operand can require a line break.

## Spacing

We separate `not` from its operand with a space. If the sum is too long, we break before `+` and
keep `not` beside the first name.

```py
if not aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb:
    pass

a = True
not a
```

```py {data-mdtest="snapshot"}
if (
    not aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

a = True
not a
```

Unary `-` and `+` go directly next to the name.

```py
b = 10
-b
+b
```

## Leading comments on operands

The comment belongs inside the parentheses around the sum, leaving `not` and the opening
parenthesis together on the first line.

```py
if not (
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

```py {data-mdtest="snapshot"}
if not (
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

With `~` or `-`, the parentheses make the entire sum the operand. We keep the comment inside
them and break before the binary `+`.

```py
if ~(
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb):
    pass

if -(
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb):
    pass
```

```py {data-mdtest="snapshot"}
if ~(
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

if -(
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

The same grouping applies to unary `+`. In the second condition the parentheses enclose `not` as
well, so the comment separates `not` from its operand.

```py
if +(
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb):
    pass

if (
    not
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

```py {data-mdtest="snapshot"}
if +(
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

if (
    not
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

In the next three conditions the parentheses enclose the whole sum. Each unary operator applies
only to the first name. A comment before that name leaves the operator on its own line.

```py
if (
    ~
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb):
    pass

if (
    -
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb):
    pass


if (
    +
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb):
    pass
```

```py {data-mdtest="snapshot"}
if (
    ~
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

if (
    -
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass


if (
    +
    # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

## Parentheses

The outer parentheses hold the comment above `not` and the one before its operand. The comment
on the sum stays inside the inner pair.

```py
if (
    # unary comment
    not
    # operand comment
    (
        # comment
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
        + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    )
):
    pass
```

Without the intervening comments we can remove the outer pair of parentheses. The sum still
needs its own pair to break before `+`.

```py
if (not (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
)
):
    pass
```

```py {data-mdtest="snapshot"}
if not (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

Because `&` binds more tightly than `not`, we need parentheses around the entire `not`
expression on the right. The inner pair around the sum is optional. We keep it and indent the
sum one level deeper.

```py
if aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa & (not (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
)
):
    pass
```

```py {data-mdtest="snapshot"}
if aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa & (
    not (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
        + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    )
):
    pass
```

Here `not` applies to the entire bitwise expression. We break before `&` at the same indentation
as `not`, one level outside the sum.

```py
if (
    not (
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
            + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
        )
        & aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    not (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
        + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    )
    & aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
):
    pass
```

## Trailing comments on operators

Moving the comment after the first name lets us put `not` and the name together. The sum still
needs a break before `+`.

```py
if (
    not # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    not aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # comment
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

For `~`, `-` and `+` the comment moves after the first name. Each operator stays next to that
name, with the binary `+` on the next line.

```py
if (
    ~ # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

if (
    - # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass


if (
    + # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    ~aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # comment
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

if (
    -aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # comment
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass


if (
    +aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # comment
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass
```

## Operators in larger expressions

When `not a` fits on the condition's line, we can remove the explicit continuation.

```py
if not \
    a:
    pass
```

```py {data-mdtest="snapshot"}
if not a:
    pass
```

Regression test for [#5338](https://github.com/astral-sh/ruff/issues/5338).

```py
if a and not aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa & aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    pass

if (
  not
  # comment
  a):
    pass
```

```py {data-mdtest="snapshot"}
if (
    a
    and not aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    & aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
):
    pass

if (
    not
    # comment
    a
):
    pass
```

The entire condition now fits on one line. We can drop the parentheses and put the comment after
the condition's colon.

```py
if (
  not  # comment
  a):
    pass
```

```py {data-mdtest="snapshot"}
if not a:  # comment
    pass
```

Regression test for [#7423](https://github.com/astral-sh/ruff/issues/7423).

```py
if True:
    if True:
        if True:
            if not yn_question(
                Fore.RED
                + "WARNING: Removing listed files. Do you really want to continue. yes/n)? "
            ):
                pass
```

Regression test for [#7448](https://github.com/astral-sh/ruff/issues/7448).

```py
x = (
    # a
    not # b
    # c
    ( # d
        # e
        True
    )
)
```

```py {data-mdtest="snapshot"}
x = (
    # a
    not  # b
    # c
    (  # d
        # e
        True
    )
)
```

Regression test for [#8090](https://github.com/astral-sh/ruff/issues/8090).

```py
if "root" not in (
    long_tree_name_tree.split("/")[0]
    for long_tree_name_tree in really_really_long_variable_name
):
    msg = "Could not find root. Please try a different forest."
    raise ValueError(msg)
```

Regression test for [#8183](https://github.com/astral-sh/ruff/issues/8183).

```py
def foo():
    while (
        not (aaaaaaaaaaaaaaaaaaaaa(bbbbbbbb, ccccccc)) and dddddddddd < eeeeeeeeeeeeeee
    ):
        pass
```

Replacing the call with a subscript also leaves the parentheses around the operand of `not`
intact.

```py
def foo():
    while (
        not (aaaaaaaaaaaaaaaaaaaaa[bbbbbbbb, ccccccc]) and dddddddddd < eeeeeeeeeeeeeee
    ):
        pass
```

Regression test for [#19226](https://github.com/astral-sh/ruff/issues/19226).

```py
if '' and (not #
0):
    pass

if '' and (not #
(0)
):
    pass
```

```py {data-mdtest="snapshot"}
if "" and (
    not 0  #
):
    pass

if "" and (
    not (0)  #
):
    pass
```

Moving the comment inside the operand's parentheses keeps it on the opening parenthesis. We
indent `0` one level deeper than `not`.

```py
if '' and (not
	(  #
	0
)):
    pass
```

```py {data-mdtest="snapshot"}
if "" and (
    not (  #
        0
    )
):
    pass
```

Here the comment occupies its own line before the parenthesized operand. We keep the outer
parentheses so that `not` and `(a)` can stay on separate lines.

```py
if (
  not
  # comment
  (a)):
    pass
```

```py {data-mdtest="snapshot"}
if (
    not
    # comment
    (a)
):
    pass
```

When `not` comes before the opening parenthesis, the comment stays inside that pair. We can
remove an extra pair around `a` both in an `if` condition and in a standalone expression.

```py
if not ( # comment
      a):
    pass

if not (
  # comment
  (a)):
    pass

if not (
  # comment
  a):
    pass

not (# comment
  (a))
```

```py {data-mdtest="snapshot"}
if not (  # comment
    a
):
    pass

if not (
    # comment
    a
):
    pass

if not (
    # comment
    a
):
    pass

not (  # comment
    a
)
```

The comment directly after unary `-` moves past the parenthesized operand. This leaves `-(a)`
together on one line.

```py
(-#comment
 (a))
```

```py {data-mdtest="snapshot"}
(
    -(a)  # comment
)
```

The comments after `not` and before its parenthesized operand stay on separate lines. Each pair
of parentheses keeps its own leading and trailing comments.

```py
if ( # a
        # b
  not # c
  # d
  ( # e
      # f
      a # g
      # h
  ) # i
  # j
):
    pass
```

```py {data-mdtest="snapshot"}
if (  # a
    # b
    not  # c
    # d
    (  # e
        # f
        a  # g
        # h
    )  # i
    # j
):
    pass
```
