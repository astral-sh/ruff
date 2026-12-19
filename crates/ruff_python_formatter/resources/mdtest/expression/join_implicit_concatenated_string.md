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

```snapshot
"aaaaaaaaabbbbbbbbbbbbbbbbbbbb"  # Join

("aaaaaaaaaaabbbbbbbbbbbbbbbb")  # join
```

```py
...
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
) # too long to join


"different '" 'quote "are fine"' # join
```

```snapshot
...
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
)  # too long to join


'different \'quote "are fine"'  # join
```

```py
...
"one single'" "two 'single'" ' two "double"'

'one double"' 'two "double"' " two 'single'"
```

```snapshot
...
"one single'two 'single' two \"double\""

'one double"two "double" two \'single\''
```

```py
...
'two "double"' " two 'single'"

f"{'Hy \"User\"'}" 'more'

b"aaaaaaaaa" b"bbbbbbbbbbbbbbbbbbbb" # Join
```

```snapshot
...
"two \"double\" two 'single'"

f"{'Hy "User"'}more"

b"aaaaaaaaabbbbbbbbbbbbbbbbbbbb"  # Join
```

```py
(
    b"aaaaaaaaaaa" b"bbbbbbbbbbbbbbbb"
) # join


(
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
) # too long to join
```

```snapshot
(b"aaaaaaaaaaabbbbbbbbbbbbbbbb")  # join


(
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
)  # too long to join
```

```py
...
(
    "fffffffffffff"
    "bbbbbbbbbbbbb" # comment
    "cccccccccccccc"
)
```

```snapshot
...
(
    "fffffffffffff"
    "bbbbbbbbbbbbb"  # comment
    "cccccccccccccc"
)
```

## Intervening comments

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

```py
"a {not_a_variable}" f"b {10}" "c"
```

```snapshot
f"a {{not_a_variable}}b {10}c"
```

```py
f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" f"cccccccccccccccccccc {20999}" "more"

f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" f"cccccccccccccccccccc {20999}" "more"
```

```snapshot
f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"

f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"
```

```py
f"test{
expression
}flat" f"can be {
joined
} together"
```

```snapshot
f"test{expression}flatcan be {joined} together"
```

```py
aaaaaaaaaaa = f"test{
expression
}flat" f"cean beeeeeeee {
joined
} eeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```snapshot
aaaaaaaaaaa = (
    f"test{expression}flat"
    f"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

```py
f"single quoted '{x}'" f'double quoted "{x}"' # Same number of quotes => use preferred quote style
f"single quote ' {x}" f'double quoted "{x}"'  # More double quotes => use single quotes
f"single quoted '{x}'" f'double quote " {x}"'  # More single quotes => use double quotes
```

```snapshot
f"single quoted '{x}'double quoted \"{x}\""  # Same number of quotes => use preferred quote style
f'single quote \' {x}double quoted "{x}"'  # More double quotes => use single quotes
f"single quoted '{x}'double quote \" {x}\""  # More single quotes => use double quotes
```

## Triple-quoted strings

```py
f"{'''test'''}" f'{"""other"""}'

f"{'''test ' '''}" f'{"""other " """}'
f"{some_where_nested('''test ' ''')}" f'{"""other " """ + "more"}'
f"{b'''test ' '''}" f'{b"""other " """}'
f"{f'''test ' '''}" f'{f"""other " """}'
```

```snapshot
f"{'''test'''}{'''other'''}"

f"{'''test ' '''}" f'{"""other " """}'
f"{some_where_nested('''test ' ''')}" f'{"""other " """ + "more"}'
f"{b'''test ' '''}" f'{b"""other " """}'
f"{f'''test ' '''}" f'{f"""other " """}'
```

```py
f"{10 + len('bar')=}" f"{10 + len('bar')=}"
f"{10 + len('bar')=}" f'no debug{10}' f"{10 + len('bar')=}"

f"{10 + len('bar')=}" f'{10 + len("bar")=}'
```

```snapshot
f"{10 + len('bar')=}{10 + len('bar')=}"
f"{10 + len('bar')=}no debug{10}{10 + len('bar')=}"

f"{10 + len('bar')=}" f'{10 + len("bar")=}'
```

## Template strings

```py
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" t"cccccccccccccccccccc {20999}" t"more"
```

```snapshot
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"
```

## Line breaks inside interpolations

```py
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" t"cccccccccccccccccccc {20999}" t"more"

t"test{
expression
}flat" t"can be {
joined
} together"
```

```snapshot
t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcccccccccccccccccccc {20999}more"

t"test{expression}flatcan be {joined} together"
```

```py
aaaaaaaaaaa = t"test{
expression
}flat" t"cean beeeeeeee {
joined
} eeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```snapshot
aaaaaaaaaaa = (
    t"test{expression}flat"
    t"cean beeeeeeee {joined} eeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

```py
t"single quoted '{x}'" t'double quoted "{x}"' # Same number of quotes => use preferred quote style
t"single quote ' {x}" t'double quoted "{x}"'  # More double quotes => use single quotes
t"single quoted '{x}'" t'double quote " {x}"'  # More single quotes => use double quotes

t"{'''test'''}" t'{"""other"""}'
```

```snapshot
t"single quoted '{x}'double quoted \"{x}\""  # Same number of quotes => use preferred quote style
t'single quote \' {x}double quoted "{x}"'  # More double quotes => use single quotes
t"single quoted '{x}'double quote \" {x}\""  # More single quotes => use double quotes

t"{'''test'''}{'''other'''}"
```

```py
t"{'''test ' '''}" t'{"""other " """}'
t"{some_where_nested('''test ' ''')}" t'{"""other " """ + "more"}'
t"{b'''test ' '''}" t'{b"""other " """}'
t"{t'''test ' '''}" t'{t"""other " """}'
```

```snapshot
t"{'''test ' '''}{'''other " '''}"
t"{some_where_nested('''test ' ''')}{'''other " ''' + 'more'}"
t"{b'''test ' '''}{b'''other " '''}"
t"{t'''test ' '''}{t'''other " '''}"
```

```py
t"{10 + len('bar')=}" t"{10 + len('bar')=}"
t"{10 + len('bar')=}" t'no debug{10}' t"{10 + len('bar')=}"

t"{10 + len('bar')=}" t'{10 + len("bar")=}'
```

```snapshot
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

```py
f"test" fr"test"
f"test" fR"test"

t"test" tr"test"
t"test" tR"test"
```

```snapshot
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

```py
"single" f""""single"""

t"single" t""""single"""

b"single" b"""triple"""
```

## Context managers

```py
with "aa" "bbb" "cccccccccccccccccccccccccccccccccccccccccccccc":
    pass
```

```snapshot
with "aabbbcccccccccccccccccccccccccccccccccccccccccccccc":
    pass
```

```py
with "aa" "bbb" "ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc":
    pass

with "aa" "bbb" "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc":
    pass
```

```snapshot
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

```py
with f"aaaaaaa{expression}bbbb" f"ccc {20999}" "more":
    pass
```

```snapshot
with f"aaaaaaa{expression}bbbbccc {20999}more":
    pass
```

## Loops

```py
for a in "aaaaaaaaa" "bbbbbbbbb" "ccccccccc" "dddddddddd":
    pass
```

```snapshot
for a in "aaaaaaaaabbbbbbbbbcccccccccdddddddddd":
    pass
```

## Parentheses

```py
for a in "aaaaaaaaa" "bbbbbbbbb" "ccccccccc" "dddddddddd" "eeeeeeeeeeeeeee" "fffffffffffff" "ggggggggggggggg" "hh":
    pass

for a in "aaaaaaaaa" "bbbbbbbbb" "ccccccccc" "dddddddddd" "eeeeeeeeeeeeeee" "fffffffffffff" "ggggggggggggggg" "hhhh":
    pass
```

```snapshot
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

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb", "cccccccccccccccc" "dddddddddddddddd"
```

```snapshot
assert "aaaaaaaaabbbbbbbbbbbb", "ccccccccccccccccdddddddddddddddd"
```

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb", "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffff"

assert "aaaaaaaaa" "bbbbbbbbbbbb", "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff" "ggggggggggggg" "hhhhhhhhhhh"
```

```snapshot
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

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff", "ggggggggggggg" "hhhhhhhhhhh"

assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff" "ggggggggggggg", "hhhhhhhhhhh"
```

```snapshot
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

```py
assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff", "ggggggggggggg" "hhhhhhhhhhh" "iiiiiiiiiiiiiiiiii" "jjjjjjjjjjjjj" "kkkkkkkkkkkkkkkkk" "llllllllllll"

assert "aaaaaaaaa" "bbbbbbbbbbbb" "cccccccccccccccc" "dddddddddddddddd" "eeeeeeeeeeeee" "fffffffffffffff" "ggggggggggggg", "hhhhhhhhhhh" "iiiiiiiiiiiiiiiiii" "jjjjjjjjjjjjj" "kkkkkkkkkkkkkkkkk" "llllllllllll" "mmmmmmmmmmmmmm"
```

```snapshot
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

The decision to add parentheses needs to be stable even when we join two literals into one.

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

```snapshot
--- stable
if f"implicitconcatenatedstring" + f"implicitconcadddddddddddedring" * len(
    [aaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccccc, ddddddddddddddddddddddddddd]
):
    pass

--- preview
if f"implicitconcatenatedstring" + f"implicitconcadddddddddddedring" * len([
    aaaaaa,
    bbbbbbbbbbbbbbbb,
    cccccccccccccccccc,
    ddddddddddddddddddddddddddd,
]):
    pass
```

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

```snapshot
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

```snapshot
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

```snapshot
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

```py
def short_docstring():
    "Implicit" "concatenated" "docstring"
```

```snapshot
def short_docstring():
    "Implicitconcatenateddocstring"
```

```py
def long_docstring():
    "Loooooooooooooooooooooong" "doooooooooooooooooooocstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiing" "exceeding the line width" "but it should be concatenated anyways because it is single line"

def docstring_with_leading_whitespace():
    "    This is a " "implicit" "concatenated" "docstring"
```

```snapshot
def long_docstring():
    "Loooooooooooooooooooooongdoooooooooooooooooooocstriiiiiiiiiiiiiiiiiiiiiiiiiiiiiiingexceeding the line widthbut it should be concatenated anyways because it is single line"


def docstring_with_leading_whitespace():
    "This is a implicitconcatenateddocstring"
```

```py
def docstring_with_trailing_whitespace():
    "This is a " "implicit" "concatenated" "docstring    "

def docstring_with_leading_empty_parts():
    "       " "   " "" "This is a " "implicit" "concatenated" "docstring"
```

```snapshot
def docstring_with_trailing_whitespace():
    "This is a implicitconcatenateddocstring"


def docstring_with_leading_empty_parts():
    "This is a implicitconcatenateddocstring"
```

```py
def docstring_with_trailing_empty_parts():
    "This is a " "implicit" "concatenated" "docstring" ""   "  " "           "

def all_empty():
    "          " "       " " "
```

```snapshot
def docstring_with_trailing_empty_parts():
    "This is a implicitconcatenateddocstring"


def all_empty():
    ""
```

```py
def byte_string_in_docstring_position():
    b"  don't trim the" b"bytes literal "

def f_string_in_docstring_position():
    f"  don't trim the" "f-string literal "
```

```snapshot
def byte_string_in_docstring_position():
    b"  don't trim thebytes literal "


def f_string_in_docstring_position():
    f"  don't trim thef-string literal "
```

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

```snapshot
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

```py
LEEEEEEEEEEEEEEEEEEEEEEFT = RRRRRRRRIIIIIIIIIIIIGGGGGHHHT | {
    "entityNameeeeeeeeeeeeeeeeee",  # comment must be long enough to
    "some long implicit concatenated string" "that should join"
}
```

```snapshot
LEEEEEEEEEEEEEEEEEEEEEEFT = RRRRRRRRIIIIIIIIIIIIGGGGGHHHT | {
    "entityNameeeeeeeeeeeeeeeeee",  # comment must be long enough to
    "some long implicit concatenated stringthat should join",
}
```

Formatting a second time gives the same result even if joining the strings changes where we
can break the expression.

```py
assert False, "Implicit concatenated string" "uses {} layout on {} format".format(
    "Multiline", "first"
)
```

```snapshot
assert False, "Implicit concatenated stringuses {} layout on {} format".format(
    "Multiline", "first"
)
```

```py
assert False, await "Implicit concatenated string" "uses {} layout on {} format".format(
    "Multiline", "first"
)

assert False, "Implicit concatenated stringuses {} layout on {} format"[
    aaaaaaaaa, bbbbbb
]
```

```snapshot
assert False, await "Implicit concatenated stringuses {} layout on {} format".format(
    "Multiline", "first"
)

assert False, "Implicit concatenated stringuses {} layout on {} format"[
    aaaaaaaaa, bbbbbb
]
```

```py
assert False, +"Implicit concatenated string" "uses {} layout on {} format".format(
    "Multiline", "first"
)
```

```snapshot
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

```snapshot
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

```snapshot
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

```py
(
    f"aaaaaaaaaaaaaaaa \
            bbbbbbbbbbb" # comment 3
    "cccccccccccccc \
            ddddddddddddddddddd"  # comment 4
)
```

```snapshot
(
    f"aaaaaaaaaaaaaaaa \
            bbbbbbbbbbb"  # comment 3
    "cccccccccccccc \
            ddddddddddddddddddd"  # comment 4
)
```
