# Joining adjacent string literals

We can often replace adjacent literals with a single string. The result has to fit, and we
need to preserve escapes, prefixes and comments.

A leading `...` keeps the following string from being treated as a module docstring.

## Quote characters

```py
"aaaaaaaaa" "bbbbbbbbbbbbbbbbbbbb" # Join

(
    "aaaaaaaaaaa" "bbbbbbbbbbbbbbbb"
) # join
```

```py {data-mdtest="snapshot"}
# --- stable
"aaaaaaaaabbbbbbbbbbbbbbbbbbbb"  # Join

("aaaaaaaaaaabbbbbbbbbbbbbbbb")  # join

# --- preview
"aaaaaaaaabbbbbbbbbbbbbbbbbbbb"  # Join

"aaaaaaaaaaabbbbbbbbbbbbbbbb"  # join
```

Different delimiters don’t prevent us from joining the shorter pair. With single quotes we only
need to escape the apostrophe.

```py
...
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
) # too long to join


"different '" 'quote "are fine"' # join
```

```py {data-mdtest="snapshot"}
...
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
)  # too long to join


'different \'quote "are fine"'  # join
```

We count quotes across all three parts. Each joined string needs two escapes with the chosen
delimiter and would need three with the other.

```py
...
"one single'" "two 'single'" ' two "double"'

'one double"' 'two "double"' " two 'single'"
```

```py {data-mdtest="snapshot"}
...
"one single'two 'single' two \"double\""

'one double"two "double" two \'single\''
```

When both delimiters need the same number of escapes, we prefer double quotes. The quotes around
`User` belong to the expression inside the f-string and need no escaping inside its
single-quoted literal.

```py
...
'two "double"' " two 'single'"

f"{'Hy \"User\"'}" 'more'

b"aaaaaaaaa" b"bbbbbbbbbbbbbbbbbbbb" # Join
```

```py {data-mdtest="snapshot"}
...
"two \"double\" two 'single'"

f"{'Hy "User"'}more"

b"aaaaaaaaabbbbbbbbbbbbbbbbbbbb"  # Join
```

Joining bytes literals leaves a single `b` prefix. If the result would be too long, each part
keeps its own prefix.

```py
(
    b"aaaaaaaaaaa" b"bbbbbbbbbbbbbbbb"
) # join


(
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
) # too long to join
```

```py {data-mdtest="snapshot"}
# --- stable
(b"aaaaaaaaaaabbbbbbbbbbbbbbbb")  # join


(
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
)  # too long to join

# --- preview
b"aaaaaaaaaaabbbbbbbbbbbbbbbb"  # join


(
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
)  # too long to join
```

We leave the literals separate when a comment refers to just one of them. Joining them could
change which parts a pragma applies to.

```py
...
(
    "fffffffffffff"
    "bbbbbbbbbbbbb" # comment
    "cccccccccccccc"
)
```

```py {data-mdtest="snapshot"}
...
(
    "fffffffffffff"
    "bbbbbbbbbbbbb"  # comment
    "cccccccccccccc"
)
```

## Intervening comments

A comment on its own line between the first two literals keeps all three separate, including the
two below it.

```py
...
(
    "fffffffffffff"
    # comment
    "bbbbbbbbbbbbb"
    "cccccccccccccc"
)
```

## Formatted strings

Joining the plain string into an f-string would turn `{not_a_variable}` into a replacement
field. We double its braces to keep them literal.

```py
"a {not_a_variable}" f"b {10}" "c"
```

```py {data-mdtest="snapshot"}
f"a {{not_a_variable}}b {10}c"
```

These expressions have no surrounding parentheses where we could break between literals. We join
the parts in both cases, but only the first f-string already has a line break inside a field
that we can use.

```py
f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" f"cccccccccccccccccccc {20999}" "more"

f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" f"cccccccccccccccccccc {20999}" "more"
```

```py {data-mdtest="snapshot"}
f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"

f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"
```

Here both fields can collapse onto the same line. Joining the literals also puts `flat` and
`can` next to each other without adding a space.

```py
f"test{
expression
}flat" f"can be {
joined
} together"
```

```py {data-mdtest="snapshot"}
f"test{expression}flatcan be {joined} together"
```

The joined string would leave too little room for the comment even on its own line. We keep the
two f-strings separate, but each field fits on one line.

```py
aaaaaaaaaaa = f"test{
expression
}flat" f"cean beeeeeeee {
joined
} eeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = (
    f"test{expression}flat"
    f"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

We choose the delimiter for the joined f-string by counting the escapes it would need across
both parts. The configured quote style breaks a tie.

```py
f"single quoted '{x}'" f'double quoted "{x}"' # Same number of quotes => use preferred quote style
f"single quote ' {x}" f'double quoted "{x}"'  # More double quotes => use single quotes
f"single quoted '{x}'" f'double quote " {x}"'  # More single quotes => use double quotes
```

```py {data-mdtest="snapshot"}
f"single quoted '{x}'double quoted \"{x}\""  # Same number of quotes => use preferred quote style
f'single quote \' {x}double quoted "{x}"'  # More double quotes => use single quotes
f"single quoted '{x}'double quote \" {x}\""  # More single quotes => use double quotes
```

## Triple-quoted strings

In the first pair we can give both inner strings triple single quotes. In the remaining pairs
the embedded quotes prevent us from choosing one outer delimiter that works for both f-strings
before Python 3.12.

```py
f"{'''test'''}" f'{"""other"""}'

f"{'''test ' '''}" f'{"""other " """}'
f"{some_where_nested('''test ' ''')}" f'{"""other " """ + "more"}'
f"{b'''test ' '''}" f'{b"""other " """}'
f"{f'''test ' '''}" f'{f"""other " """}'
```

```py {data-mdtest="snapshot"}
f"{'''test'''}{'''other'''}"

f"{'''test ' '''}" f'{"""other " """}'
f"{some_where_nested('''test ' ''')}" f'{"""other " """ + "more"}'
f"{b'''test ' '''}" f'{b"""other " """}'
f"{f'''test ' '''}" f'{f"""other " """}'
```

## Debug expressions

The last two debug expressions use different quotes around `bar`. Before Python 3.12, neither
delimiter works for the joined f-string. Changing the quotes around `bar` would change the text
printed by `=`.

```py
f"{10 + len('bar')=}" f"{10 + len('bar')=}"
f"{10 + len('bar')=}" f'no debug{10}' f"{10 + len('bar')=}"

f"{10 + len('bar')=}" f'{10 + len("bar")=}'
```

```py {data-mdtest="snapshot"}
f"{10 + len('bar')=}{10 + len('bar')=}"
f"{10 + len('bar')=}no debug{10}{10 + len('bar')=}"

f"{10 + len('bar')=}" f'{10 + len("bar")=}'
```

## Template strings

The first interpolation already spans several lines. Keeping that break lets us join all three
template strings and still fit the rest on the last line.

```py
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" t"cccccccccccccccccccc {20999}" t"more"
```

```py {data-mdtest="snapshot"}
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"
```

## Line breaks inside interpolations

With no parentheses around the expression, we join the first three template strings even though
the result runs past the line limit. The second example fits on one line after joining.

```py
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" t"cccccccccccccccccccc {20999}" t"more"

t"test{
expression
}flat" t"can be {
joined
} together"
```

```py {data-mdtest="snapshot"}
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"

t"test{expression}flatcan be {joined} together"
```

The joined template and the comment don’t fit together on an indented line. We collapse both
interpolations, keep the templates separate and put the comment after the closing parenthesis.

```py
aaaaaaaaaaa = t"test{
expression
}flat" t"cean beeeeeeee {
joined
} eeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = (
    t"test{expression}flat"
    t"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

We choose the outer quotes using the literal parts of both templates. In the last pair we can
then use triple single quotes for both strings inside the interpolations.

```py
t"single quoted '{x}'" t'double quoted "{x}"' # Same number of quotes => use preferred quote style
t"single quote ' {x}" t'double quoted "{x}"'  # More double quotes => use single quotes
t"single quoted '{x}'" t'double quote " {x}"'  # More single quotes => use double quotes

t"{'''test'''}" t'{"""other"""}'
```

```py {data-mdtest="snapshot"}
t"single quoted '{x}'double quoted \"{x}\""  # Same number of quotes => use preferred quote style
t'single quote \' {x}double quoted "{x}"'  # More double quotes => use single quotes
t"single quoted '{x}'double quote \" {x}\""  # More single quotes => use double quotes

t"{'''test'''}{'''other'''}"
```

A double quote inside `other` can stay as it is when we change its delimiter to triple single
quotes. The same holds for a bytes literal or another template inside the interpolation.

```py
t"{'''test ' '''}" t'{"""other " """}'
t"{some_where_nested('''test ' ''')}" t'{"""other " """ + "more"}'
t"{b'''test ' '''}" t'{b"""other " """}'
t"{t'''test ' '''}" t'{t"""other " """}'
```

```py {data-mdtest="snapshot"}
t"{'''test ' '''}{'''other " '''}"
t"{some_where_nested('''test ' ''')}{'''other " ''' + 'more'}"
t"{b'''test ' '''}{b'''other " '''}"
t"{t'''test ' '''}{t'''other " '''}"
```

Template strings allow quote reuse, so we can join the last pair without changing either debug
expression.

```py
t"{10 + len('bar')=}" t"{10 + len('bar')=}"
t"{10 + len('bar')=}" t'no debug{10}' t"{10 + len('bar')=}"

t"{10 + len('bar')=}" t'{10 + len("bar")=}'
```

```py {data-mdtest="snapshot"}
t"{10 + len('bar')=}{10 + len('bar')=}"
t"{10 + len('bar')=}no debug{10}{10 + len('bar')=}"

t"{10 + len('bar')=}{10 + len("bar")=}"
```

## Raw strings

```py
...
r"a" "normal"
R"a" "normal"
```

A raw string stays separate from a non-raw string even when both are f-strings or both are
template strings. We put the raw prefix first.

```py
f"test" fr"test"
f"test" fR"test"

t"test" tr"test"
t"test" tR"test"
```

```py {data-mdtest="snapshot"}
f"test" rf"test"
f"test" Rf"test"

t"test" rt"test"
t"test" Rt"test"
```

## Triple-quoted strings that stay separate

```py
...
"single" """triple"""
```

Mixing single and triple delimiters also keeps these parts separate for f-strings, template
strings and bytes.

```py
"single" f""""single"""

t"single" t""""single"""

b"single" b"""triple"""
```

## Context managers

The joined string fits between `with` and the colon, so we can keep the context manager on the
same line.

```py
with "aa" "bbb" "cccccccccccccccccccccccccccccccccccccccccccccc":
    pass
```

```py {data-mdtest="snapshot"}
with "aabbbcccccccccccccccccccccccccccccccccccccccccccccc":
    pass
```

With four spaces of indentation, the joined string takes up exactly 88 columns. Adding one more
`c` forces us to put each part on a separate line.

```py
with "aa" "bbb" "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc":
    pass

with "aa" "bbb" "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc":
    pass
```

```py {data-mdtest="snapshot"}
with (
    "aabbbccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
):
    pass

with (
    "aa"
    "bbb"
    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
):
    pass
```

The plain string at the end becomes literal text after `{20999}`. The whole f-string fits on the
`with` line.

```py
with f"aaaaaaa{expression}bbbb" f"ccc {20999}" "more":
    pass
```

```py {data-mdtest="snapshot"}
with f"aaaaaaa{expression}bbbbccc {20999}more":
    pass
```

## Loops

A short iterable can be joined in place between `in` and the colon.

```py
for a in "aaaaaaaaa" "bbbbbbbbb" "ccccccccc" "dddddddddd":
    pass
```

```py {data-mdtest="snapshot"}
for a in "aaaaaaaaabbbbbbbbbcccccccccdddddddddd":
    pass
```

## Parentheses

The first joined iterable takes exactly 88 columns on an indented line. Adding two characters
puts it over the limit, so we give each literal a line of its own.

```py
for a in "aaaaaaaaa" "bbbbbbbbb" "ccccccccc" "dddddddddd" "eeeeeeeeeeeeeee" "fffffffffffff" "ggggggggggggggg" "hh":
    pass

for a in "aaaaaaaaa" "bbbbbbbbb" "ccccccccc" "dddddddddd" "eeeeeeeeeeeeeee" "fffffffffffff" "ggggggggggggggg" "hhhh":
    pass
```

```py {data-mdtest="snapshot"}
for a in (
    "aaaaaaaaabbbbbbbbbcccccccccddddddddddeeeeeeeeeeeeeeefffffffffffffggggggggggggggghh"
):
    pass

for a in (
    "aaaaaaaaa"
    "bbbbbbbbb"
    "ccccccccc"
    "dddddddddd"
    "eeeeeeeeeeeeeee"
    "fffffffffffff"
    "ggggggggggggggg"
    "hhhh"
):
    pass
```

## Assertions

We can join the two strings in the condition and the two in the message independently. Both
results fit on the same line.

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb", "cccccccccccccccc" "dddddddddddddddd"
```

```py {data-mdtest="snapshot"}
assert "aaaaaaaaabbbbbbbbbbbb", "ccccccccccccccccdddddddddddddddd"
```

Both conditions fit on the `assert` line. We put the message in parentheses and join its parts
only when they fit on the indented line.

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb", "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffff"

assert "aaaaaaaaa" "bbbbbbbbbbbb", "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff" "ggggggggggggg" "hhhhhhhhhhh"
```

```py {data-mdtest="snapshot"}
assert "aaaaaaaaabbbbbbbbbbbb", (
    "ccccccccccccccccddddddddddddddddeeeeeeeeeeeeefffffffffff"
)

assert "aaaaaaaaabbbbbbbbbbbb", (
    "cccccccccccccccc"
    "dddddddddddddddd"
    "eeeeeeeeeeeee"
    "fffffffffffffff"
    "ggggggggggggg"
    "hhhhhhhhhhh"
)
```

This time we wrap the condition. Moving it to its own line gives us just enough space to join
the first six parts. Adding a seventh makes the string too long.

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff", "ggggggggggggg" "hhhhhhhhhhh"

assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff" "ggggggggggggg", "hhhhhhhhhhh"
```

```py {data-mdtest="snapshot"}
assert (
    "aaaaaaaaabbbbbbbbbbbbccccccccccccccccddddddddddddddddeeeeeeeeeeeeefffffffffffffff"
), "ggggggggggggghhhhhhhhhhh"

assert (
    "aaaaaaaaa"
    "bbbbbbbbbbbb"
    "cccccccccccccccc"
    "dddddddddddddddd"
    "eeeeeeeeeeeee"
    "fffffffffffffff"
    "ggggggggggggg"
), "hhhhhhhhhhh"
```

The condition and the message each get their own parentheses. In the first assertion only the
condition fits on one indented line. In the second neither string fits.

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff", "ggggggggggggg" "hhhhhhhhhhh" "iiiiiiiiiiiiiiiiii" "jjjjjjjjjjjjj" "kkkkkkkkkkkkkkkkk" "llllllllllll"

assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff" "ggggggggggggg", "hhhhhhhhhhh" "iiiiiiiiiiiiiiiiii" "jjjjjjjjjjjjj" "kkkkkkkkkkkkkkkkk" "llllllllllll" "mmmmmmmmmmmmmm"
```

```py {data-mdtest="snapshot"}
assert (
    "aaaaaaaaabbbbbbbbbbbbccccccccccccccccddddddddddddddddeeeeeeeeeeeeefffffffffffffff"
), (
    "ggggggggggggg"
    "hhhhhhhhhhh"
    "iiiiiiiiiiiiiiiiii"
    "jjjjjjjjjjjjj"
    "kkkkkkkkkkkkkkkkk"
    "llllllllllll"
)

assert (
    "aaaaaaaaa"
    "bbbbbbbbbbbb"
    "cccccccccccccccc"
    "dddddddddddddddd"
    "eeeeeeeeeeeee"
    "fffffffffffffff"
    "ggggggggggggg"
), (
    "hhhhhhhhhhh"
    "iiiiiiiiiiiiiiiiii"
    "jjjjjjjjjjjjj"
    "kkkkkkkkkkkkkkkkk"
    "llllllllllll"
    "mmmmmmmmmmmmmm"
)
```

## Clause headers

Once we join the three literals on each side of `+`, we can break inside `len(...)`. We drop
the parentheses around the condition on the first pass so that formatting it again won't change
it.

```py
if (
    f"implicit"
    "concatenated"
    "string" + f"implicit"
               "concaddddddddddded"
               "ring"
    * len([aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd])
):
    pass
```

```py {data-mdtest="snapshot"}
# --- stable
if f"implicitconcatenatedstring" + f"implicitconcadddddddddddedring" * len(
    [aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd]
):
    pass

# --- preview
if f"implicitconcatenatedstring" + f"implicitconcadddddddddddedring" * len([
    aaaaaa,
    bbbbbbbbbbbbbbbb,
    cccccccccccccccccc,
    ddddddddddddddddddddddddddd,
]):
    pass
```

We don't join triple-quoted strings to adjacent literals. Here we keep the first group split
across lines and retain the parentheses around the condition.

```py
if (
    f"implicit"
    """concatenate
    d"""
    "string" + f"implicit"
               "concaddddddddddded"
               "ring"
    * len([aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd])
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    f"implicit"
    """concatenate
    d"""
    "string" + f"implicit"
    "concaddddddddddded"
    "ring"
    * len([aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd])
):
    pass
```

The list already spans multiple lines, but the string is too long to join even on a line of its
own. We keep the parentheses around the condition and align the second literal with `+`.

```py
if (
    [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]
    + "implicitconcat"
      "enatedstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiing"
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]
    + "implicitconcat"
    "enatedstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiing"
):
    pass
```

## Match statements

The shorter string pattern can be joined on either side of `|`. For the longer one we need to
split the alternatives and keep the two literals separate.

```py
match x:
    case "implicitconcat" "enatedstring" | [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]:
        pass

    case [
            aaaaaa,
            bbbbbbbbbbbbbbbb,
            cccccccccccccccccc,
            ddddddddddddddddddddddddddd,
        ] | "implicitconcat" "enatedstring" :
        pass

    case "implicitconcat" "enatedstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiing" | [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ]:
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

    case [
        aaaaaa,
        bbbbbbbbbbbbbbbb,
        cccccccccccccccccc,
        ddddddddddddddddddddddddddd,
    ] | "implicitconcatenatedstring":
        pass

    case (
        "implicitconcat"
        "enatedstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiing"
        | [
            aaaaaa,
            bbbbbbbbbbbbbbbb,
            cccccccccccccccccc,
            ddddddddddddddddddddddddddd,
        ]
    ):
        pass
```

## Docstrings

An implicitly concatenated string can be a docstring. Here we join its parts without adding
spaces between them.

```py
def short_docstring():
    "Implicit" "concatenated" "docstring"
```

```py {data-mdtest="snapshot"}
def short_docstring():
    "Implicitconcatenateddocstring"
```

We join the parts of a single-line docstring even if the result exceeds the line length. We trim
whitespace from the ends of the whole docstring, including any parts that consist entirely of
spaces.

```py
def long_docstring():
    "Loooooooooooooooooooooong" "doooooooooooooooooooocstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiing" "exceeding the line width" "but it should be concatenated anyways because it is single line"

def docstring_with_leading_whitespace():
    "    This is a " "implicit" "concatenated" "docstring"
```

```py {data-mdtest="snapshot"}
def long_docstring():
    "Loooooooooooooooooooooongdoooooooooooooooooooocstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiingexceeding the line widthbut it should be concatenated anyways because it is single line"


def docstring_with_leading_whitespace():
    "This is a implicitconcatenateddocstring"
```

We trim spaces at the end of the last part and skip empty or whitespace-only parts at the start.
The space after `a` is inside the joined docstring, so we keep it.

```py
def docstring_with_trailing_whitespace():
    "This is a " "implicit" "concatenated" "docstring    "

def docstring_with_leading_empty_parts():
    "       " "   " "" "This is a " "implicit" "concatenated" "docstring"
```

```py {data-mdtest="snapshot"}
def docstring_with_trailing_whitespace():
    "This is a implicitconcatenateddocstring"


def docstring_with_leading_empty_parts():
    "This is a implicitconcatenateddocstring"
```

Empty and whitespace-only parts at the end disappear too. When every part contains only spaces,
the result is an empty docstring.

```py
def docstring_with_trailing_empty_parts():
    "This is a " "implicit" "concatenated" "docstring" ""   "  " "           "

def all_empty():
    "          " "       " " "
```

```py {data-mdtest="snapshot"}
def docstring_with_trailing_empty_parts():
    "This is a implicitconcatenateddocstring"


def all_empty():
    ""
```

Neither a bytes literal nor an f-string can be a docstring, even as the first statement of a
function. We join the parts without trimming either end.

```py
def byte_string_in_docstring_position():
    b"  don't trim the" b"bytes literal "

def f_string_in_docstring_position():
    f"  don't trim the" "f-string literal "
```

```py {data-mdtest="snapshot"}
def byte_string_in_docstring_position():
    b"  don't trim thebytes literal "


def f_string_in_docstring_position():
    f"  don't trim thef-string literal "
```

Trimming the space after the backslash would leave it escaping the closing quote. In the second
function the comment between the literals prevents us from joining them.

```py
def single_quoted():
    ' content\ ' '     '
    return

def implicit_with_comment():
    (
        "a"
        # leading
        "the comment above"
    )
```

```py {data-mdtest="snapshot"}
def single_quoted():
    "content\ "
    return


def implicit_with_comment():
    (
        "a"
        # leading
        "the comment above"
    )
```

## Joining strings in larger expressions

A comment on the first set element keeps the set expanded. The two parts of the second element
can still be joined on the next line.

```py
LEEEEEEEEEEEEEEEEEEEEEEFT = RRRRRRRRIIIIIIIIIIIIGGGGGHHHT | {
    "entityNameeeeeeeeeeeeeeeeee",  # comment must be long enough to
    "some long implicit concatenated string" "that should join"
}
```

```py {data-mdtest="snapshot"}
LEEEEEEEEEEEEEEEEEEEEEEFT = RRRRRRRRIIIIIIIIIIIIGGGGGHHHT | {
    "entityNameeeeeeeeeeeeeeeeee",  # comment must be long enough to
    "some long implicit concatenated stringthat should join",
}
```

After joining the strings we can still break inside `.format(...)` without wrapping the whole
assertion message in parentheses. The subscript below gives us the same layout with a single
literal.

```py
assert False, "Implicit concatenated string" "uses {} layout on {} format".format(
    "Multiline", "first"
)
```

```py {data-mdtest="snapshot"}
assert False, "Implicit concatenated stringuses {} layout on {} format".format(
    "Multiline", "first"
)
```

Even with `await` before the string, the joined literal leaves room to open the call. We break
inside the argument list, just as we can break inside the brackets of a subscript.

```py
assert False, await "Implicit concatenated string" "uses {} layout on {} format".format(
    "Multiline", "first"
)

assert False, "Implicit concatenated stringuses {} layout on {} format"[
    aaaaaaaaa, bbbbbb
]
```

```py {data-mdtest="snapshot"}
assert False, await "Implicit concatenated stringuses {} layout on {} format".format(
    "Multiline", "first"
)

assert False, "Implicit concatenated stringuses {} layout on {} format"[
    aaaaaaaaa, bbbbbb
]
```

With unary `+` we can still join the strings and break inside the call. The operator stays next
to the opening quote.

```py
assert False, +"Implicit concatenated string" "uses {} layout on {} format".format(
    "Multiline", "first"
)
```

```py {data-mdtest="snapshot"}
assert False, +"Implicit concatenated stringuses {} layout on {} format".format(
    "Multiline", "first"
)
```

Regression test for [#13935](https://github.com/astral-sh/ruff/issues/13935).

```py
"a" f'{1=: "abcd \'\'}'
f'{1=: "abcd \'\'}' "a"
f'{1=: "abcd \'\'}' f"{1=: 'abcd \"\"}"
```

```py {data-mdtest="snapshot"}
f'a{1=: "abcd \'\'}'
f'{1=: "abcd \'\'}a'
f'{1=: "abcd \'\'}' f"{1=: 'abcd \"\"}"
```

An escaped newline doesn’t make a literal multiline. We can still join these strings.

```py
f"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbb" "cccccccccccccc \
               ddddddddddddddddddd"
b"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbb" b"cccccccccccccc \
               ddddddddddddddddddd"
f"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbb" "cccccccccccccc \
               ddddddddddddddddddd"  # comment 1
(f"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbb" "cccccccccccccc \
               ddddddddddddddddddd")  # comment 2
```

```py {data-mdtest="snapshot"}
f"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbbcccccccccccccc \
               ddddddddddddddddddd"
b"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbbcccccccccccccc \
               ddddddddddddddddddd"
f"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbbcccccccccccccc \
               ddddddddddddddddddd"  # comment 1
(
    f"aaaaaaaaaaaaaaaa \
        bbbbbbbbbbb"
    "cccccccccccccc \
               ddddddddddddddddddd"
)  # comment 2
```

Here each literal has its own trailing comment. We keep both parts separate and preserve the
spaces after each escaped newline.

```py
(
    f"aaaaaaaaaaaaaaaa \
            bbbbbbbbbbb" # comment 3
    "cccccccccccccc \
            ddddddddddddddddddd"  # comment 4
)
```

```py {data-mdtest="snapshot"}
(
    f"aaaaaaaaaaaaaaaa \
            bbbbbbbbbbb"  # comment 3
    "cccccccccccccc \
            ddddddddddddddddddd"  # comment 4
)
```
