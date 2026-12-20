# Grouping patterns

## Parentheses around patterns

Moving a pattern onto its own line saves two columns. The `case` keyword, the space after it
and the final colon take six columns. The extra indentation takes four.

### Patterns that fit on their own line

Both strings would take 90 columns on the `case` line. Each fits exactly in 88 columns on its
own line. The bytes literal has one fewer character between the quotes to make room for the `b`
prefix.

```py
match x:
    case (
        "averyLongStringThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsPar"
    ):
        pass


match x:
    case (
        b"averyLongStringThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsPa"
    ):
        pass
```

Python parses `case f"...":` but rejects it at compile time, even without replacement fields.
Ruff still formats the pattern. Including the `f` prefix, it fits exactly on the indented line.

```py
match x:
    case (
        f"averyLongStringThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsPa"
    ):
        pass
```

The imaginary number needs both extra columns to fit. The integer and the float each need just
one.

```py
match x:
    case (
        5444444444444444444444444444444444444444444444444444444444444444444444444444444j
    ):
        pass


match x:
    case (
        5444444444444444444444444444444444444444444444444444444444444444444444444444444
    ):
        pass


match x:
    case (
        5.44444444444444444444444444444444444444444444444444444444444444444444444444444
    ):
        pass
```

### Long capture names

A capture name gets parentheses when it doesn't fit beside `case`, even if the indented line is
still too long. Here that line takes 89 columns.

```py
match x:
    case (
        averyLongIdentThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenth
    ):
        pass
```

### Long literals

If the literal would still be too long on a line of its own, we leave it next to `case`.

```py
match x:
    case "averyLongStringThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenthesized":
        pass


match x:
    case b"averyLongStringThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenthesized":
        pass

match x:
    case f"averyLongStringThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenthesized":
        pass
```

The same applies to numbers. Even the shortest of these would take more than 88 columns on its
own line.

```py
match x:
    case 54444444444444444444444444444444444444444444444444444444444444444444444444444444444j:
        pass


match x:
    case 5444444444444444444444444444444444444444444444444444444444444444444444444444444444:
        pass


match x:
    case 5.444444444444444444444444444444444444444444444444444444444444444444444444444444444:
        pass
```

### Capture patterns and aliases

We add parentheses around a long capture name even when there were none in the input. With an
alias, we keep `as b` on the same line as the name.

```py
match x:
    case averyLongIdentifierThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenthesized:
        pass


match x:
    case (
        averyLongIdentifierThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenthe as b
    ):
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case (
        averyLongIdentifierThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenthesized
    ):
        pass


match x:
    case (
        averyLongIdentifierThatGetsParenthesizedOnceItExceedsTheConfiguredLineWidthFitsParenthe as b
    ):
        pass
```

### A string split across several literals

When the string is made up of several literals, we can break between them.

```py
match x:
    case (
        "an implicit concatenated" "string literal" "in a match case" "that goes over multiple lines"
    ):
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case (
        "an implicit concatenated"
        "string literal"
        "in a match case"
        "that goes over multiple lines"
    ):
        pass
```

### Patterns ending in brackets

When the last alternative is a sequence, we can split the sequence across lines and leave `A |`
beside its opening bracket. A tuple pattern already has the parentheses we need.

```py
match x:
    case A | [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]:
        pass

match x:
    case A | (
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ):
        pass
```

We can also keep `A |` on the `case` line by breaking between the entries of a mapping or the
arguments of a class pattern.

```py
match x:
    case A | {
        "a": aaaaaa,
        "b": bbbbbbbbbbbbbbbb,
        "c": cccccccccccccccccc,
        "d": ddddddddddddddddddddddddddd,
    }:
        pass


match x:
    case A | Class(
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ):
        pass
```

The dotted name has no brackets of its own. Here the parentheses enclose just the second
alternative.

```py
match x:
    case A | (
        aaaaaaaaaaaaaaaaaaa.bbbbbbbbbbbbbbbbbbbbbbb.cccccccccccccccccccccccccccc.ddddddddddddddddddddddd
    ):
        pass
```

### Patterns starting with brackets

When the sequence or mapping comes first, we keep `| A` beside the closing bracket. We can
reindent the elements without wrapping the whole pattern in parentheses.

```py
match x:
    case [
         aaaaaa,
         bbbbbbbbbbbbbbbb,
         cccccccccccccccccc,
         ddddddddddddddddddddddddddd,
     ] | A:
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ] | A:
        pass
```

The parentheses delimit a sequence pattern. Keeping `| A` after the closing parenthesis makes
`A` an alternative to the whole sequence.

```py
match x:
    case (
         aaaaaa,
         bbbbbbbbbbbbbbbb,
         cccccccccccccccccc,
         ddddddddddddddddddddddddddd,
     ) | A:
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case (
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ) | A:
        pass
```

With a mapping on the left, we line up the keys and keep `| A` on the line with the closing
brace.

```py
match x:
    case {
         "a": aaaaaa,
         "b": bbbbbbbbbbbbbbbb,
         "c": cccccccccccccccccc,
         "d": ddddddddddddddddddddddddddd,
         } | A:
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case {
        "a": aaaaaa,
        "b": bbbbbbbbbbbbbbbb,
        "c": cccccccccccccccccc,
        "d": ddddddddddddddddddddddddddd,
    } | A:
        pass
```

We keep `Class(` together on the `case` line and break between the arguments.

```py
match x:
    case Class(
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ):
        pass
```

### Sequences without brackets

The commas join the alternatives and the following names into a sequence. The parentheses around
`1` alone can't enclose the sequence, so we keep the outer pair.

```py
match x:
    case (
        (1) | aaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccccccccccccccccccccccccc,
    ):
        pass
```

### A name before the brackets

The opening parenthesis in `A(...)` belongs to the class pattern. We keep the outer pair so we
can break before `| B`.

```py
match x:
    case (
    A(
        aaaaaaaaaaaaaaaaaaa.bbbbbbbbbbbbbbbbbbbbbbb.cccccccccccccccccccccccccccc.ddddddddddddddddddddddd
    )
    | B
    ):
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case (
        A(
            aaaaaaaaaaaaaaaaaaa.bbbbbbbbbbbbbbbbbbbbbbb.cccccccccccccccccccccccccccc.ddddddddddddddddddddddd
        )
        | B
    ):
        pass
```

### Implicitly concatenated strings

Joining the three literals leaves enough room for the opening bracket of the sequence. We only
need to split the sequence.

```py
match x:
    case (
        "implicit"
        "concatenated"
        "string"
        | [aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd]
    ):
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case "implicitconcatenatedstring" | [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]:
        pass
```

We can join the bytes literals in the same position. The result has a single `b` prefix.

```py
match x:
    case (
        b"implicit"
        b"concatenated"
        b"string"
        | [aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd]
    ):
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case b"implicitconcatenatedstring" | [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]:
        pass
```

The first part is an f-string. We keep its prefix when we join it with the two plain strings.

```py
match x:
    case (
         f"implicit"
         "concatenated"
         "string"
         | [aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd]
    ):
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case f"implicitconcatenatedstring" | [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]:
        pass
```

### Complex numbers and unary operators

Whether the first alternative is a complex number or a negative integer, we can keep it beside
`case` and break inside the sequence after `|`.

```py
match x:
    case 4 - 3j | [
        aaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        cccccccccccccccccccccccccccccccccccccccc,
    ]:
        pass


match x:
    case 4 + 3j | [
        aaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        cccccccccccccccccccccccccccccccccccccccc,
    ]:
        pass


match x:
    case -1 | [
        aaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccccccccccccccccccccccccc,
    ]:
        pass
```

### Explicit parentheses

The parentheses around `1` stay in place when we break inside the sequence on the right of `|`.

```py
match x:
    case (1) | [
        aaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccccccccccccccccccccccccc,
    ]:
        pass
```

A comment on the opening parenthesis forces the literal onto its own line. The `|` stays next to
the closing parenthesis.

```py
match x:
    case ( # comment
         1
     ) | [
        aaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccccccccccccccccccccccccc,
    ]:
        pass
```

```py {data-mdtest="snapshot"}
match x:
    case (  # comment
        1
    ) | [
        aaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccccccccccccccccccccccccc,
    ]:
        pass
```

### Sequence patterns without brackets

The commas make each of these a sequence pattern. The brackets in `case [], []` belong to the
two elements. We don't add another pair around the sequence
([#18147](https://github.com/astral-sh/ruff/pull/18147)).

```py
match a, b:
    case [], []:
        ...
    case [], _:
        ...
    case _, []:
        ...
    case _, _:
        ...
```

## Explicit brackets around sequence patterns

Earlier versions of Ruff sometimes added brackets to a sequence pattern. We keep the brackets
when we encounter that spelling ([#18147](https://github.com/astral-sh/ruff/pull/18147)).

```py
match a, b:
    case [[], []]:
        ...
    case [[], _]:
        ...
```
