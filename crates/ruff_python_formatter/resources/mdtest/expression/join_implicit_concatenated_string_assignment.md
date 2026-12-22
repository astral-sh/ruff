# Joining strings in assignments

Whether the joined string fits can depend on where we break the target. A trailing comment can
use up the remaining space.

## A target that can’t break

Even on an indented line, the joined string would leave too little room for `# c`. We keep
the literals on separate lines and leave the comment on the closing parenthesis.

```py
____aaa = (
    "aaaaaaaaaaaaaaaaaaaaa" "aaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvv"
)  # c
```

```py {data-mdtest="snapshot"}
____aaa = (
    "aaaaaaaaaaaaaaaaaaaaa"
    "aaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvv"
)  # c
```

Joining the parts but leaving the comment on the closing parenthesis would be unstable. On the
next pass we would see a single literal, as in the second assignment, and remove the
parentheses.

```py
____aaa = "aaaaaaaaaaaaaaaaaaaaa" "aaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvv"  # c

____aaa = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvv"  # c
```

```py {data-mdtest="snapshot"}
____aaa = (
    "aaaaaaaaaaaaaaaaaaaaa"
    "aaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvv"
)  # c

____aaa = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvv"  # c
```

With four fewer characters, the joined string and `# c` take up exactly 88 columns on an
indented line.

```py
____aaa = (
    "aaaaaaaaaaaaaaaaaaa" "aaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvv"
)  # c

____aaa = "aaaaaaaaaaaaaaaaaaa" "aaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvv"  # c
```

```py {data-mdtest="snapshot"}
____aaa = (
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvv"  # c
)

____aaa = (
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvv"  # c
)
```

Starting with one literal gives the same result. The longer string and `# c` use all 88 columns
on an indented line. The shorter assignment fits in 85 columns, including the target.

```py
____aaa = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvv"  # c

____aaa = (
    "aaaaaaaaaaaaaaaaaaaaa" "aaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvv"  # c
)
```

```py {data-mdtest="snapshot"}
____aaa = (
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvv"  # c
)

____aaa = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvv"  # c
```

## Targets and annotations that can break

The trailing comma after `b` forces the subscript to expand. The joined string and its
comment then fit exactly on the line that starts with `] =`.

```py
a[
    aaaaaaa,
    b,
] = "ccccccccccccccccccccccccccccc" "cccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

Here `[` starts an unpacking target. Its trailing comma also puts `] =` at the beginning of the
line, leaving the same space for the value and its comment.

```py
[
    aaaaaaa,
    b,
] = "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

The trailing comma already splits the target. Here joining the two strings would leave too
little room for the comment.

```py
a[
    aaaaaaa,
    b,
] = "ccccccccccccccccccccccccccccc" "ccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = (
    "ccccccccccccccccccccccccccccc"
    "ccccccccccccccccccccccccccccccccccccccccccc"
)  # comment
```

Without a trailing comma after `b`, we can put the entire subscript, the joined string and the
comment on one line.

```py
a[
    aaaaaaa,
    b
] = (
    "ccccccccccccccccccccccccccccccccccc" "cccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

Starting with a single literal lets us check the other direction. Once we collapse the
subscript, the whole assignment still fits in exactly 88 columns.

```py
a[
    aaaaaaa,
    b
] = "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

Here we can still collapse the subscript. Keeping the strings separate gives us a place to break
on the right and leaves the comment on the closing parenthesis.

```py
a[
    aaaaaaa,
    b
] = "ccccccccccccccccccccccccccccc" "ccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = (
    "ccccccccccccccccccccccccccccc"
    "ccccccccccccccccccccccccccccccccccccccccccc"
)  # comment
```

The long attribute name leaves room for `= (` after the subscript. The joined string and its
comment fit exactly on the next line.

```py
a[
    aaaaaaa,
    b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    "ccccccccccccccccccccccccccccccccccccccccc" "cccccccccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa, b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
)
```

One more `c` puts the joined string and its comment over the limit. We keep the two parts
separate and move the comment after the closing parenthesis.

```py
a[
    aaaaaaa,
    b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    "ccccccccccccccccccccccccccccccccccccccccc" "ccccccccccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa, b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    "ccccccccccccccccccccccccccccccccccccccccc"
    "ccccccccccccccccccccccccccccccc"
)  # comment
```

## Comments on their own line

A comment before the first literal keeps the value in parentheses. We can still join the
literals below it and put the entire target back on one line.

```py
a[
    aaaaaaa,
    b
] = (
    # test
    "ccccccccccccccccccccccccccccc" "ccccccccccccccccccccccccccccccccccccccccccc"
)
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = (
    # test
    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
)
```

Moving the comment below the literals still leaves the full indented line available for the
joined string. We keep the parentheses to enclose the comment.

```py
a[
    aaaaaaa,
    b
] = (
    "ccccccccccccccccccccccccccccc" "ccccccccccccccccccccccccccccccccccccccccccc"
    # test
)
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = (
    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
    # test
)
```

Even with the comment on a separate line, the longer string won’t fit. We break between the
literals and keep the subscript on one line.

```py
a[
    aaaaaaa,
    b
] = (
    "ccccccccccccccccccccccccccccccccccccccccc" "ccccccccccccccccccccccccccccccccccccccccccc"
    # test
)
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = (
    "ccccccccccccccccccccccccccccccccccccccccc"
    "ccccccccccccccccccccccccccccccccccccccccccc"
    # test
)
```

## Type aliases

The type parameters fit on the first line. Breaking after `=` lets us join the strings and
keep the comment beside the value.

```py
type A[str, int, number] = "Literal[string, int] | None | " "CustomType" "| OtherCustomTypeExcee"  # comment
```

```py {data-mdtest="snapshot"}
type A[str, int, number] = (
    "Literal[string, int] | None | CustomType| OtherCustomTypeExcee"  # comment
)
```

The short alias leaves room to open parentheses around its value. In the second alias the name
and type parameters already fill 88 columns before we get to `=`. Splitting the parameters gives
us room to join the strings after `] =`.

```py
type A[str, int, number] = "Literal[string, int] | None | " "CustomTypeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"  # comment

type Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[stringgggggggggg, inttttttttttttttttttttttt, number] = "Literal[string, int] | None | " "CustomType"  # comment
```

```py {data-mdtest="snapshot"}
type A[str, int, number] = (
    "Literal[string, int] | None | "
    "CustomTypeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # comment

type Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[
    stringgggggggggg,
    inttttttttttttttttttttttt,
    number,
] = "Literal[string, int] | None | CustomType"  # comment
```

Even after we put the type parameters on separate lines, the joined string wouldn't fit after
`] = `. We break on both sides of the assignment.

```py
type Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[stringgggggggggg, inttttttttttttttttttttttt, number] = "Literal[string, int] | None | " "CustomTypeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"  # comment
```

```py {data-mdtest="snapshot"}
type Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[
    stringgggggggggg,
    inttttttttttttttttttttttt,
    number,
] = (
    "Literal[string, int] | None | "
    "CustomTypeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # comment
```

## Formatted strings

Once we remove the newline before `expression`, both parts of the f-string fit on the
assignment line with the comment.

```py
aaaaaaaaaaa = f"test{
expression}flat" f"cean beeeeeeee {joined} eeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = f"test{expression}flatcean beeeeeeee {joined} eeeeeeeeeeeeeeeee"  # inline
```

The first joined f-string fits exactly on an indented line with `# inline`. Two more characters
in the second string push the comment onto the line with the closing parenthesis and prevent the
join.

```py
aaaaaaaaaaa = f"test{
expression}flat" f"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeee" # inline

aaaaaaaaaaa = f"test{
expression
}flat" f"cean beeeeeeee {
joined
} eeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = (
    f"test{expression}flatcean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeee"  # inline
)

aaaaaaaaaaa = (
    f"test{expression}flat"
    f"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

Flattening the replacement field and joining the two f-strings leaves exactly 88 columns of text
on the line starting with `] = `, including the comment.

```py
a[
    aaaaaaa,
    b,
] = f"ccccc{
expression}ccccccccccc" f"cccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = f"ccccc{expression}ccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

Here `[` starts an unpacking target and the f-string already consists of a single part. Removing
the newline inside the field makes the value and comment fit after `] =`.

```py
[
    aaaaaaa,
    b,
] = f"ccccc{
expression}ccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
[
    aaaaaaa,
    b,
] = f"ccccc{expression}ccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

This time the replacement field still fits on one line, but the joined string would be too long
even with the subscript expanded. The comment moves to the closing parenthesis.

```py
a[
    aaaaaaa,
    b,
] = f"ccccc{
expression}cccccccccccccccccccc" f"cccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = (
    f"ccccc{expression}cccccccccccccccccccc"
    f"cccccccccccccccccccccccccccccccccccccccccc"
)  # comment
```

With no trailing comma after `b`, we can collapse both the subscript and the replacement field.
The plain string then fits at the end of the f-string.

```py
a[
    aaaaaaa,
    b
] = (
    f"ccccc{
    expression}ccccccccccc" "cccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = f"ccccc{expression}ccccccccccccccccccccccccccccccccccc"  # comment
```

Here the f-string is already a single literal. Removing the newline before `expression` lets us
put the entire assignment on one line.

```py
a[
    aaaaaaa,
    b
] = f"ccccc{
expression}ccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = f"ccccc{expression}ccccccccccccccccccccccccccccccccccc"  # comment
```

Breaking between the literals gives us enough room to keep the subscript on one line. Only the
first part needs an `f` prefix.

```py
a[
    aaaaaaa,
    b
] = f"ccccc{
expression}ccccccccccc" "ccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = (
    f"ccccc{expression}ccccccccccc"
    "ccccccccccccccccccccccccccccccccccccccccccc"
)  # comment
```

The attribute name forces us to break inside the subscript. The replacement field can still
collapse, so we join the plain string to the f-string on the next line.

```py
a[
    aaaaaaa,
    b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    f"ccccc{
    expression}ccccccccccc" "cccccccccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa, b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    f"ccccc{expression}ccccccccccccccccccccccccccccccccccccccccc"  # comment
)
```

The longer f-string won’t fit together with the plain string and the comment. We can still put
`expression` on the same line as the opening quote.

```py
a[
    aaaaaaa,
    b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    f"ccccc{
    expression}cccccccccccccccccccccccccccccccc" "ccccccccccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa, b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    f"ccccc{expression}cccccccccccccccccccccccccccccccc"
    "ccccccccccccccccccccccccccccccc"
)  # comment
```

The trailing comma in `[a,]` prevents us from joining any of the three parts. A comment inside
the original parentheses stays with the last part. A comment on the assignment goes after the
new closing parenthesis.

```py
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" "moreeeeeeeeeeeeeeeeeeee" "test" # comment

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" "moreeeeeeeeeeeeeeeeeeee" "test" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    "moreeeeeeeeeeeeeeeeeeee"
    "test"
)  # comment

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    "moreeeeeeeeeeeeeeeeeeee"
    "test"  # comment
)
```

Even though the subscript gives us another place to break, we keep it together. Expanding the
list inside the field already forces us to put the three literals on separate lines.

```py
aaaaa[aaaaaaaaaaa] = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" "moreeeeeeeeeeeeeeeeeeee" "test" # comment

aaaaa[aaaaaaaaaaa] = (f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" "moreeeeeeeeeeeeeeeeeeee" "test" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    "moreeeeeeeeeeeeeeeeeeee"
    "test"
)  # comment

aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    "moreeeeeeeeeeeeeeeeeeee"
    "test"  # comment
)
```

Putting `]` after the comment on `a` would turn it into part of the comment. The list stays
expanded and we keep the second string on a separate line.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}" "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a  # comment
        ]
    }"
    "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The comment after `a` keeps the list expanded even without a trailing comma. We leave the
subscript on one line and keep the other comment with the second literal.

```py
aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}" "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a  # comment
        ]
    }"
    "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The newline and spaces before `a` appear in the debug output. We preserve them and move the
plain string onto its own line.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}" "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}"
    "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

A newline inside the addition or between `a` and `=` is also part of the debug text. Either
prevents us from joining the two literals.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}" "moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}" "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}"
    "moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}"
    "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

With a subscript as the target, we keep the line break before or after `a` in the debug
expression and break between the two literals.

```py
aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}" "moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}" "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}"
    "moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}"
    "moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

## Template strings

The interpolation fits on one line. Collapsing it leaves room to join the two templates
and keep the comment on the same line.

```py
aaaaaaaaaaa = t"test{
expression}flat" t"cean beeeeeeee {joined} eeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = t"test{expression}flatcean beeeeeeee {joined} eeeeeeeeeeeeeeeee"  # inline
```

The first joined template fits on an indented line with its comment. In the second assignment
the two interpolations still collapse, but the extra two characters prevent us from joining the
templates.

```py
aaaaaaaaaaa = t"test{
expression}flat" t"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeee" # inline

aaaaaaaaaaa = t"test{
expression
}flat" t"cean beeeeeeee {
joined
} eeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = (
    t"test{expression}flatcean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeee"  # inline
)

aaaaaaaaaaa = (
    t"test{expression}flat"
    t"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

The trailing comma after `b` keeps the subscript expanded. That leaves just enough room after
`] = ` for the joined template and the comment to end at column 88.

```py
a[
    aaaaaaa,
    b,
] = t"ccccc{
expression}ccccccccccc" t"cccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = t"ccccc{expression}ccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

Here `[` starts an unpacking target and there’s only one template. Removing the line break
inside the interpolation makes the template and comment fit after `] =`.

```py
[
    aaaaaaa,
    b,
] = t"ccccc{
expression}ccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
[
    aaaaaaa,
    b,
] = t"ccccc{expression}ccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

The longer template no longer fits after `] = `. We can still put the interpolation on one line
while keeping the two literals separate.

```py
a[
    aaaaaaa,
    b,
] = t"ccccc{
expression}cccccccccccccccccccc" t"cccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = (
    t"ccccc{expression}cccccccccccccccccccc"
    t"cccccccccccccccccccccccccccccccccccccccccc"
)  # comment
```

Without a trailing comma after `b`, we can collapse the subscript and the interpolation. The
joined template then fits on the assignment line.

```py
a[
    aaaaaaa,
    b
] = (
    t"ccccc{
    expression}ccccccccccc" t"cccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = t"ccccc{expression}ccccccccccccccccccccccccccccccccccc"  # comment
```

With a single template, the only break in the value is inside the interpolation. Removing it
lets the subscript and the template share a line.

```py
a[
    aaaaaaa,
    b
] = t"ccccc{
expression}ccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = t"ccccc{expression}ccccccccccccccccccccccccccccccccccc"  # comment
```

Without the comma after `b`, we can collapse the subscript. The two templates still need
separate lines, so we put parentheses around the value.

```py
a[
    aaaaaaa,
    b
] = t"ccccc{
expression}ccccccccccc" t"ccccccccccccccccccccccccccccccccccccccccccc"  # comment
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = (
    t"ccccc{expression}ccccccccccc"
    t"ccccccccccccccccccccccccccccccccccccccccccc"
)  # comment
```

The long attribute name forces us to break inside the subscript. The interpolation can still
collapse, leaving room to join the two templates on the next line.

```py
a[
    aaaaaaa,
    b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    t"ccccc{
    expression}ccccccccccc" t"cccccccccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa, b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    t"ccccc{expression}ccccccccccccccccccccccccccccccccccccccccc"  # comment
)
```

This time the joined template would leave too little room for the comment. We keep the `t`
prefix on each part and put the comment after the closing parenthesis.

```py
a[
    aaaaaaa,
    b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    t"ccccc{
    expression}cccccccccccccccccccccccccccccccc" t"ccccccccccccccccccccccccccccccc"  # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa, b
].bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    t"ccccc{expression}cccccccccccccccccccccccccccccccc"
    t"ccccccccccccccccccccccccccccccc"
)  # comment
```

The comma in `[a,]` forces a break inside the interpolation. When we add parentheses, the
comment follows the closing parenthesis. A comment already inside the parentheses stays next to
the last template.

```py
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" t"moreeeeeeeeeeeeeeeeeeee" t"test" # comment

aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" t"moreeeeeeeeeeeeeeeeeeee" t"test" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    t"moreeeeeeeeeeeeeeeeeeee"
    t"test"
)  # comment

aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    t"moreeeeeeeeeeeeeeeeeeee"
    t"test"  # comment
)
```

The list has to expand even when we could break inside the assignment target. We leave the
subscript on one line and put each template on a separate line.

```py
aaaaa[aaaaaaaaaaa] = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" t"moreeeeeeeeeeeeeeeeeeee" t"test" # comment

aaaaa[aaaaaaaaaaa] = (t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}" t"moreeeeeeeeeeeeeeeeeeee" t"test" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    t"moreeeeeeeeeeeeeeeeeeee"
    t"test"
)  # comment

aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
        ]
    }"
    t"moreeeeeeeeeeeeeeeeeeee"
    t"test"  # comment
)
```

The comment on `a` needs a newline before `]`. We keep the list inside the interpolation
expanded and the second template on its own line.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}" t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a  # comment
        ]
    }"
    t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The comment after `a` keeps the list expanded, even though the subscript gives us another place
to break. The second comment stays with the last template.

```py
aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}" t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a  # comment
        ]
    }"
    t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The debug text includes the newline and indentation before `a`. We preserve that whitespace and
put the second template on a line of its own.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}" t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}"
    t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The debug text can also contain a line break inside the addition or just before `=`. Both keep
the two templates on separate lines.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}" t"moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}" t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}"
    t"moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}"
    t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The subscript still fits on a single line. Whether the newline comes before or after `a`, we
preserve it and break between the templates.

```py
aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}" t"moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}" t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}"
    t"moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}"
    t"moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

## Trailing comments on individual strings

The comment belongs to the last literal inside the parentheses. Joining the two strings would
attach it to the whole value.

```py
a = (
    "a"
    "b"  # belongs to `b`
)
```

A comment on the final part also prevents joining the strings in annotated and augmented
assignments.

```py
a: Literal[str] = (
    "a"
    "b"  # belongs to `b`
)

a += (
    "a"
    "b"  # belongs to `b`
)
```

The raw strings keep their individual spelling. A comment after the closing parenthesis belongs
to the assignment, so the two plain strings can join.

```py
a = (
    r"a"
    r"b"  # belongs to `b`
)

a = (
    "a"
    "b"
)  # belongs to the assignment
```

```py {data-mdtest="snapshot"}
a = (
    r"a"
    r"b"  # belongs to `b`
)

a = "ab"  # belongs to the assignment
```

A single closing parenthesis between `"b"` and the comment is enough to make the comment apply
to the whole expression. We can then join the two literals and remove all three pairs of
parentheses.

```py
a = (((
    "a"
    "b"  # belongs to `b`
)))

a = (((
    "a"
    "b"
) # belongs to the f-string expression
))
```

```py {data-mdtest="snapshot"}
a = (
    "a"
    "b"  # belongs to `b`
)

a = "ab"  # belongs to the f-string expression
```

When the last two literals share a line, a comment after them applies to the whole string. We
can join the parts in both cases, but a comment on its own line still needs the parentheses.

```py
a = (
    "a" "b"  # belongs to the f-string expression
)

a = (
    "a" "b"
    # belongs to the f-string expression
)
```

```py {data-mdtest="snapshot"}
a = "ab"  # belongs to the f-string expression

a = (
    "ab"
    # belongs to the f-string expression
)
```

The comment could refer to either of the literals on the last line. Once we split them up, we
put the comment on the closing parenthesis so it applies to the whole expression.

```py
a = (
    "a"
    "b" "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"  # belongs to the f-string expression
)
```

```py {data-mdtest="snapshot"}
a = (
    "a"
    "b"
    "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
)  # belongs to the f-string expression
```

The parentheses belong to the call and the addition, respectively. We can join the strings in
both cases. The braces around `call_back_name` come from a plain string, so we double them in
the resulting f-string.

```py
logger.error(
    f"Failed to run task {task} for job"
    f"with id {str(job.id)}" # type: ignore[union-attr]
)

a = (10 +
     "Exception in {call_back_name} "
     f"'{msg}'"  # belongs to binary operation
)
```

```py {data-mdtest="snapshot"}
logger.error(
    f"Failed to run task {task} for jobwith id {str(job.id)}"  # type: ignore[union-attr]
)

a = (
    10 + f"Exception in {{call_back_name}} '{msg}'"  # belongs to binary operation
)
```

Here the parentheses enclose only the right operand of `+`. We keep its comment inside those
parentheses. In the assignment below, moving `# noqa` after the closing parenthesis would stop
it from suppressing the diagnostic on the last part.

```py
a = 10 + (
    "Exception in {call_back_name} "
    f"'{msg}'"  # belongs to f-string
)

self._attr_unique_id = (
    f"{self._device.temperature.group_address_state}_"
    f"{self._device.target_temperature.group_address_state}_"
    f"{self._device.target_temperature.group_address}_"
    f"{self._device._setpoint_shift.group_address}"  # noqa: SLF001
)
```

```py {data-mdtest="snapshot"}
a = 10 + (
    f"Exception in {{call_back_name}} '{msg}'"  # belongs to f-string
)

self._attr_unique_id = (
    f"{self._device.temperature.group_address_state}_"
    f"{self._device.target_temperature.group_address_state}_"
    f"{self._device.target_temperature.group_address}_"
    f"{self._device._setpoint_shift.group_address}"  # noqa: SLF001
)
```

In a `return` statement, moving the type suppression to the closing parenthesis could leave the
fields on the last line unsuppressed. We keep it next to `msg.topic` and `msg.payload`.

```py
return (
    f"Exception in {call_back_name} when handling msg on "
    f"'{msg.topic}': '{msg.payload}'"  # type: ignore[str-bytes-safe]
)
```

## Joining after a forced break in the target

```toml
line-width = 12
```

The trailing comma forces the call in the target to expand. Breaking at the last subscript
leaves room for the joined string on the same line as the equals sign.

```py
g[fn(i,)].key[z] = "a" "b"
```

```py {data-mdtest="snapshot"}
g[
    fn(
        i,
    )
].key[
    z
] = "ab"
```
