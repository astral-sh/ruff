# Formatted string literals

## Adjacent strings and comments

With no comment between the two f-strings, we can join them and keep both replacement fields
inside a single pair of quotes.

```py
(
    f'{one}'
    f'{two}'
)
```

```py {data-mdtest="snapshot"}
# --- stable
(f"{one}{two}")

# --- preview
f"{one}{two}"
```

In a raw f-string the backslash before a quote is part of the value. We keep it when choosing
the delimiter.

```py
rf"Not-so-tricky \"quote"
```

This traceback mixes plain strings, f-strings and a raw string. We can normalize quotes on each
part independently and add spaces around `+` in the replacement fields.

```py
result_f = (
    'Traceback (most recent call last):\n'
    f'  File "{__file__}", line {lineno_f+5}, in _check_recursive_traceback_display\n'
    '    f()\n'
    f'  File "{__file__}", line {lineno_f+1}, in f\n'
    '    f()\n'
    f'  File "{__file__}", line {lineno_f+1}, in f\n'
    '    f()\n'
    f'  File "{__file__}", line {lineno_f+1}, in f\n'
    '    f()\n'
    # XXX: The following line changes depending on whether the tests
    # are run through the interactive interpreter or with -m
    # It also varies depending on the platform (stack size)
    # Fortunately, we don't care about exactness here, so we use regex
    r'  \[Previous line repeated (\d+) more times\]' '\n'
    'RecursionError: maximum recursion depth exceeded\n'
)
```

```py {data-mdtest="snapshot"}
result_f = (
    "Traceback (most recent call last):\n"
    f'  File "{__file__}", line {lineno_f + 5}, in _check_recursive_traceback_display\n'
    "    f()\n"
    f'  File "{__file__}", line {lineno_f + 1}, in f\n'
    "    f()\n"
    f'  File "{__file__}", line {lineno_f + 1}, in f\n'
    "    f()\n"
    f'  File "{__file__}", line {lineno_f + 1}, in f\n'
    "    f()\n"
    # XXX: The following line changes depending on whether the tests
    # are run through the interactive interpreter or with -m
    # It also varies depending on the platform (stack size)
    # Fortunately, we don't care about exactness here, so we use regex
    r"  \[Previous line repeated (\d+) more times\]"
    "\n"
    "RecursionError: maximum recursion depth exceeded\n"
)
```

We used to lose comments between adjacent strings by attaching them to the expression inside a
replacement field. Here `# comment 1` belongs between the two literals, outside `{1}`.

```py
(
    f'{1}'
    # comment 1
    ''
)
```

```py {data-mdtest="snapshot"}
(
    f"{1}"
    # comment 1
    ""
)
```

A comment after the first f-string separates the two parts. A comment after the second can
follow the joined string instead.

```py
(
    f'{1}'  # comment 2
    f'{2}'
)

(
    f'{1}'
    f'{2}'  # comment 3
)
```

```py {data-mdtest="snapshot"}
(
    f"{1}"  # comment 2
    f"{2}"
)

(
    f"{1}{2}"  # comment 3
)
```

The comment after the inner opening parenthesis belongs with the second tuple element. We keep
those parentheses and put each element on its own line.

```py
(
    1, (  # comment 4
        f'{2}'
    )
)
```

```py {data-mdtest="snapshot"}
(
    1,
    (  # comment 4
        f"{2}"
    ),
)
```

This time the comment follows the first tuple element. Keeping its parentheses gives the comment
a line of its own before the comma.

```py
(
    (
        f'{1}'
        # comment 5
    ),
    2
)
```

```py {data-mdtest="snapshot"}
(
    (
        f"{1}"
        # comment 5
    ),
    2,
)
```

The empty string inside the braces doesn't prevent us from using triple double quotes for `x`.
The literal `"""` in `y` does. In `z` we choose the delimiter for each part independently
([#6841](https://github.com/astral-sh/ruff/issues/6841)).

```py
x = f'''a{""}b'''
y = f'''c{1}d"""e'''
z = f'''a{""}b''' f'''c{1}d"""e'''
```

```py {data-mdtest="snapshot"}
x = f"""a{""}b"""
y = f'''c{1}d"""e'''
z = f"""a{""}b""" f'''c{1}d"""e'''
```

## Expressions inside replacement fields

A debug expression includes its source text in the result. We preserve its whitespace and
comments even where an ordinary replacement field would be reindented.

```py
x = f"{a}"
x = f"{
    a = }"
x = f"{ # comment 6
    a }"
x = f"{   # comment 7
    a = }"
```

```py {data-mdtest="snapshot"}
x = f"{a}"
x = f"{
    a = }"
x = f"{  # comment 6
    a
}"
x = f"{   # comment 7
    a = }"
```

Wrapping the assignment value in parentheses only helps if the f-string fits on an indented
line. The first string is still too long on its own.

```py
aaaaaaaaaaa = (
    f"asaaaaaaaaaaaaaaaa { aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd } cccccccccc"
)
aaaaaaaaaaa = f"asaaaaaaaaaaaaaaaa { aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc } cccccccccc"
aaaaaaaaaaa = (
    f"asaaaaaaaaaaaaaaaa { aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc } cccccccccc"
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = f"asaaaaaaaaaaaaaaaa {aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd} cccccccccc"
aaaaaaaaaaa = (
    f"asaaaaaaaaaaaaaaaa {aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc} cccccccccc"
)
aaaaaaaaaaa = (
    f"asaaaaaaaaaaaaaaaa {aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc} cccccccccc"
)
```

Adding `=` makes the expression’s spelling part of the debug output. We preserve its quotes,
spacing and comments, even where we would normally switch to single quotes and reindent the
expression.

```py
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" } ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 8
                                             "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" } ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb' = } ccccccccccccccc"
```

```py {data-mdtest="snapshot"}
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa {'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb'} ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa {  # comment 8
    'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb'
} ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb' = } ccccccccccccccc"
```

The first f-string stays on one line. Once either replacement field contains a line break, we
can split the rightmost field even if the original break was in the first.

```py
x = f"aaaaaaaaaaaa { bbbbbbbbbbbbbb } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"

x = f"aaaaaaaaaaaa {
        bbbbbbbbbbbbbb } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa { bbbbbbbbbbbbbb
                    } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa { bbbbbbbbbbbbbb } cccccccccccccccccccc {
        ddddddddddddddd } eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa { bbbbbbbbbbbbbb } cccccccccccccccccccc { ddddddddddddddd
                                                            } eeeeeeeeeeeeee"
```

```py {data-mdtest="snapshot"}
x = f"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {ddddddddddddddd} eeeeeeeeeeeeee"

x = f"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
```

A comment forces us to break in the field that contains it.

```py
x = f"aaaaaaaaaaaa { bbbbbbbbbbbbbb # comment 10
                    } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa { bbbbbbbbbbbbbb
                    } cccccccccccccccccccc { # comment 11
                                            ddddddddddddddd } eeeeeeeeeeeeee"
```

```py {data-mdtest="snapshot"}
x = f"aaaaaaaaaaaa {
    bbbbbbbbbbbbbb  # comment 10
} cccccccccccccccccccc {ddddddddddddddd} eeeeeeeeeeeeee"
x = f"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {  # comment 11
    ddddddddddddddd
} eeeeeeeeeeeeee"
```

## Braces inside a replacement field

A space before an opening brace can distinguish a set or a dictionary from an escaped brace.

```py
x = f"{ {'x': 1, 'y': 2} }"
x = f"{ {'x': 1, 'y': 2}}"
x = f"{ {'x': 1, 'y': 2} = }"
x = f"{  # comment 12
    {'x': 1, 'y': 2} }"
x = f"{    # comment 13
    {'x': 1, 'y': 2} = }"
x = f"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}!s} bbbbbb"
x = f"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}:.3f} bbbbbb"
```

```py {data-mdtest="snapshot"}
x = f"{ {'x': 1, 'y': 2} }"
x = f"{ {'x': 1, 'y': 2} }"
x = f"{ {'x': 1, 'y': 2} = }"
x = f"{  # comment 12
    {'x': 1, 'y': 2}
}"
x = f"{    # comment 13
    {'x': 1, 'y': 2} = }"
x = f"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}!s} bbbbbb"
x = f"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}:.3f} bbbbbb"
```

A line break also keeps the two opening braces apart.

```py
xxxxxxx = f"{
    {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbb', 'ccccccccccccccccccccc'}
}"
xxxxxxx = f"{
    {'aaaaaaaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'}
}"
```

```py {data-mdtest="snapshot"}
xxxxxxx = (
    f"{ {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbb', 'ccccccccccccccccccccc'} }"
)
xxxxxxx = f"{
    {
        'aaaaaaaaaaaaaaaaaaaaaaaaa',
        'bbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'cccccccccccccccccccccccccc',
    }
}"
```

## Quotes

We can change the outer quotes to avoid escaping a quote in the literal text. In the last
example we change the quotes around `bar` inside the replacement field instead.

```py
f"foo 'bar' {x}"
f"foo \"bar\" {x}"
f'foo "bar" {x}'
f'foo \'bar\' {x}'
f"foo {"bar"}"
```

```py {data-mdtest="snapshot"}
f"foo 'bar' {x}"
f'foo "bar" {x}'
f'foo "bar" {x}'
f"foo 'bar' {x}"
f"foo {'bar'}"
```

We choose the delimiter that needs fewer escapes across the literal parts. In a raw f-string,
adding a backslash to escape a quote would also add it to the value.

```py
f"single quoted '{x}' double quoted \"{x}\"" # Same number of quotes => use preferred quote style
f"single quote ' {x} double quoted \"{x}\""  # More double quotes => use single quotes
f"single quoted '{x}' double quote \" {x}"  # More single quotes => use double quotes

fr"single quotes ' {x}"  # Keep double because `'` can't be escaped
fr'double quotes " {x}'  # Keep single because `"` can't be escaped
fr'flip quotes {x}'  # Use preferred quotes, because raw string contains now quotes.
```

```py {data-mdtest="snapshot"}
f"single quoted '{x}' double quoted \"{x}\""  # Same number of quotes => use preferred quote style
f'single quote \' {x} double quoted "{x}"'  # More double quotes => use single quotes
f"single quoted '{x}' double quote \" {x}"  # More single quotes => use double quotes

rf"single quotes ' {x}"  # Keep double because `'` can't be escaped
rf'double quotes " {x}'  # Keep single because `"` can't be escaped
rf"flip quotes {x}"  # Use preferred quotes, because raw string contains now quotes.
```

## Escape sequences

In the first f-string, we remove the escapes around `bar` by switching the inner string to
double quotes. When targeting Python 3.11, Ruff now reports that the replacement field reuses
the outer quotes. We accept this diagnostic because the backslashes in the original replacement
field already require Python 3.12. Formatting doesn't raise the minimum Python version.

```py
f"foo {'\'bar\''}"
f"foo {'\"bar\"'}"

f'foo {10 + len("bar")}'
f"foo {10 + len('bar')}"
```

```snapshot
f"foo {"'bar'"}"
f"foo {'"bar"'}"

f"foo {10 + len('bar')}"
f"foo {10 + len('bar')}"

New unsupported syntax errors
error[invalid-syntax]: Cannot reuse outer quote character in f-strings on Python 3.11 (syntax was added in Python 3.12)
 --> fstring.md:1:8
  |
1 | f"foo {"'bar'"}"
  |        ^
warning: Only accept new syntax errors if they are also present in the input. The formatter should not introduce syntax errors.

```

We can’t change the quotes around `bar` in a debug expression because they appear in the output.
Before Python 3.12, that can also rule out changing the outer quotes. A single pair of quotes
inside triple quotes is fine.

```py
f'foo {10 + len("bar")=}'
f'''foo {10 + len('''bar''')=}'''
f'''foo {10 + len('bar')=}'''  # Fine to change the quotes because it uses triple quotes

f"""test {'inner'}"""
f"""test {"inner"}"""
f"""test {'''inner'''}"""
```

```py {data-mdtest="snapshot"}
f'foo {10 + len("bar")=}'
f"""foo {10 + len('''bar''')=}"""
f"""foo {10 + len('bar')=}"""  # Fine to change the quotes because it uses triple quotes

f"""test {"inner"}"""
f"""test {"inner"}"""
f"""test {'''inner'''}"""
```

Before Python 3.12 a double quote in the text of the inner string would end a double-quoted
f-string. Switching the inner delimiter to triple single quotes wouldn't remove that double
quote.

```py
f'{"""other " """}'
f'{"""other " """ + "more"}'
f'{b"""other " """}'
f'{f"""other " """}'
```

We can change the quotes around the inner f-string if they don't conflict with the innermost
string.

```py
f"""test {f'inner {'''inner inner'''}'}"""
f"""test {f'''inner {"""inner inner"""}'''}"""
```

```py {data-mdtest="snapshot"}
f"""test {f"inner {'''inner inner'''}"}"""
f"""test {f'''inner {"""inner inner"""}'''}"""
```

## Line breaks inside a field

We keep the list in a single-line field on one line even when the f-string exceeds the line
length.

```py
f"aaaaaaa {['aaaaaaaaaaaaaaa', 'bbbbbbbbbbbbb', 'ccccccccccccccccc', 'ddddddddddddddd', 'eeeeeeeeeeeeee']} aaaaaaa"
```

A trailing comma alone doesn't make us expand a single-line field. In the triple-quoted string
the list already spans several lines, so we can break at the braces too.

```py
f"aaaaaaa {['aaaaaaaaaaaaaaa', 'bbbbbbbbbbbbb', 'ccccccccccccccccc', 'ddddddddddddddd', 'eeeeeeeeeeeeee',]} aaaaaaa"

f"""aaaaaa {[
    xxxxxxxx,
    yyyyyyyy,
]} ccc"""
```

```py {data-mdtest="snapshot"}
f"aaaaaaa {['aaaaaaaaaaaaaaa', 'bbbbbbbbbbbbb', 'ccccccccccccccccc', 'ddddddddddddddd', 'eeeeeeeeeeeeee']} aaaaaaa"

f"""aaaaaa {
    [
        xxxxxxxx,
        yyyyyyyy,
    ]
} ccc"""
```

This field already spans several lines. The elements don’t fit on one line, so we add a trailing
comma.

```py
f"aaaaaa {[
    xxxxxxxxxxxx,
    xxxxxxxxxxxx,
    xxxxxxxxxxxx,
    xxxxxxxxxxxx,
    xxxxxxxxxxxx,
    xxxxxxxxxxxx,
    yyyyyyyyyyyy
]} ccccccc"
```

```py {data-mdtest="snapshot"}
f"aaaaaa {
    [
        xxxxxxxxxxxx,
        xxxxxxxxxxxx,
        xxxxxxxxxxxx,
        xxxxxxxxxxxx,
        xxxxxxxxxxxx,
        xxxxxxxxxxxx,
        yyyyyyyyyyyy,
    ]
} ccccccc"
```

The comment after the first operand keeps the addition on two lines. We can break inside the
braces, so the f-string no longer needs the surrounding parentheses.

```py
xxxxxxxxxxxxxxx = (
    f"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbb {
        xxxxxxxxxxx  # comment 14
        + yyyyyyyyyy
    } dddddddddd"
)
```

```py {data-mdtest="snapshot"}
xxxxxxxxxxxxxxx = f"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbb {
    xxxxxxxxxxx  # comment 14
    + yyyyyyyyyy
} dddddddddd"
```

We put two spaces before the comments after `{` and `foo`. The comment before `}` stays inside
the braces, while the one after the closing quote stays outside.

```py
f"{ # comment 15
    # comment 16
    foo # comment 17
    # comment 18
}"  # comment 19
# comment 20
```

```py {data-mdtest="snapshot"}
f"{  # comment 15
    # comment 16
    foo  # comment 17
    # comment 18
}"  # comment 19
# comment 20
```

The expression can start on its own line, but a newline between `.3f` and `}` would be part of
the format specifier. That’s invalid here because the string isn’t triple-quoted.

```py
f"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {variable
:.3f} ddddddddddddddd eeeeeeee"
```

```py {data-mdtest="snapshot"}
f"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {
    variable:.3f} ddddddddddddddd eeeeeeee"
```

## Format specifiers in triple-quoted strings

A newline in the format specifier is part of the string.

```py
f"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {variable
    :.3f} ddddddddddddddd eeeeeeee"""
f"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {variable:.3f
} ddddddddddddddd eeeeeeee"""
```

```py {data-mdtest="snapshot"}
f"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {
    variable:.3f} ddddddddddddddd eeeeeeee"""
f"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {
    variable:.3f
} ddddddddddddddd eeeeeeee"""
```

Before the colon, `# comment` is a Python comment. After the colon, the same text is part of the
format specifier, including the whitespace that precedes it.

```py
aaaaaaaaaaa = f"""asaaaaaaaaaaaaaaaa {
   aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd
   # comment
   :.3f} cccccccccc"""

aaaaaaaaaaa = f"""asaaaaaaaaaaaaaaaa {
        aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment
} cccccccccc"""
aaaaaaaaaaa = f"""asaaaaaaaaaaaaaaaa {
        aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment} cccccccccc"""
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = f"""asaaaaaaaaaaaaaaaa {
    aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd
    # comment
    :.3f} cccccccccc"""

aaaaaaaaaaa = f"""asaaaaaaaaaaaaaaaa {
    aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment
} cccccccccc"""
aaaaaaaaaaa = f"""asaaaaaaaaaaaaaaaa {
    aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment} cccccccccc"""
```

## Debug expressions

We preserve the spaces on both sides of `=` because they appear in the debug text. We can remove
the spaces after `!r` and the newline after `!s`.

```py
x = f"aaaaaaaaa { x   = !r  }"

x = f"{x   =   !s
         :>0}"
```

```py {data-mdtest="snapshot"}
x = f"aaaaaaaaa { x   = !r}"

x = f"{x   =   !s:>0}"
```

The nested replacement field contains a comment. We keep the closing braces together so the
format specifier doesn't gain a newline.

```py
x = f"{
    x!s:>{
        0
        # comment 21-2
    }}"
```

Even an empty format specifier needs its colon. A comment after the expression pushes the colon
onto the next line.

```py
f"{1
    # comment 21-3
:}"

f"{1 # comment 21-4
:} a"
```

```py {data-mdtest="snapshot"}
f"{
    1
    # comment 21-3
    :}"

f"{
    1  # comment 21-4
    :} a"
```

The outer field is a debug expression. We leave its format specifier verbatim too, including the
comment and the indentation in the nested field for `y`.

```py
x = f"""
{              # comment 22
 x =   :.0{y # comment 23
           }f}"""
```

Here the outer replacement field contains another f-string. We can reformat the addition while
preserving the whitespace in the inner debug expression.

```py
x = f"""{"foo " +    # comment 24
    f"{   x =

       }"    # comment 25
 }
        """
```

```py {data-mdtest="snapshot"}
x = f"""{
    "foo "  # comment 24
    + f"{   x =

       }"  # comment 25
}
        """
```

We can now reindent the nested field for `x`. The lines starting with `# comment 27` and
`# comment 28` are literal text in the format specifier, so we preserve their indentation.

```py
f"""{  # comment 26
    foo # after foo
   :>{
          x # after x
          }
    # comment 27
    # comment 28
} woah {x}"""
```

```py {data-mdtest="snapshot"}
f"""{  # comment 26
    foo  # after foo
    :>{
        x  # after x
    }
    # comment 27
    # comment 28
} woah {x}"""
```

The comment after `a` stays inside the nested field. We can move the colon up next to `foo`
because the whitespace before it is outside the format specifier.

```py
f"""{foo
      :a{
      a # comment 29
      # comment 30
      }
}"""
```

```py {data-mdtest="snapshot"}
f"""{
    foo:a{
        a  # comment 29
        # comment 30
    }
}"""
```

## A closing brace after a format specifier

We keep the closing brace next to the `>`
([#18672](https://github.com/astral-sh/ruff/issues/18672)).

```py
f"{
    # comment 31
    foo
   :>}"
```

```py {data-mdtest="snapshot"}
f"{
    # comment 31
    foo:>}"
```

## Long replacement fields

If the string fits on its own line, we can wrap it in parentheses instead of breaking inside a
field.

```py
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"
)
```

When the set fits inside the braces on one line, we separate the two opening braces with a space
so they don’t become a literal brace. For the larger set we break between the braces and put
each element on its own line.

```py
xxxxxxx = f"{
    {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'}
}"

xxxxxxx = f"{
    {'aaaaaaaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'}
}"
```

```py {data-mdtest="snapshot"}
xxxxxxx = (
    f"{ {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'} }"
)

xxxxxxx = f"{
    {
        'aaaaaaaaaaaaaaaaaaaaaaaaa',
        'bbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'cccccccccccccccccccccccccc',
    }
}"
```

The shorter comment fits next to the f-string on an indented line. With the longer comment that
line would still be too long, so we split the field at the braces.

```py
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"  # comment

aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"  # comment loooooooong
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment
)

aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression
}moreeeeeeeeeeeeeeeee"  # comment loooooooong
```

Here the field starts out on one line. We drop the parentheses because they don’t help the
string and comment fit, but the field stays on one line.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment loooooooong
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment loooooooong
```

The trailing comma forces the list to expand. Wrapping the f-string won’t let us keep it on one
line, whether we’re assigning to a name or unpacking a tuple.

```py
aaaa = f"aaaa {[
    1, 2,
]} bbbb"
aaaa, bbbb = f"aaaa {[
    1, 2,
]} bbbb"
```

```py {data-mdtest="snapshot"}
aaaa = f"aaaa {
    [
        1,
        2,
    ]
} bbbb"
aaaa, bbbb = f"aaaa {
    [
        1,
        2,
    ]
} bbbb"
```

With two targets, the f-string and its comment fit together on a line of their own.

```py
aaaaaaaaaaaaaaaaaa, bbbbbbbbbbb = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"  # comment
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa, bbbbbbbbbbb = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment
)
```

Here the replacement field starts on one line, so we keep it on one line. The f-string takes
89 columns on an indented line. In preview we leave it next to `=` whether or not the input
includes parentheses.

```py
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    f"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = f"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
```

```py {data-mdtest="snapshot"}
# --- stable
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    f"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    f"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)

# --- preview
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = f"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = f"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
```

A line break inside the field gives us another option. We drop the outer parentheses and break
at the braces. In the longer expression we also break before each `+`.

```py
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    f"aaaaaaaaaaaaaaaaaaa {
        aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    f"aaaaaaaaaaaaaaaaaaa {
        aaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbb + cccccccccccccccccccccc + dddddddddddddddddddddddddddd} ddddddddddddddddddd"
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = f"aaaaaaaaaaaaaaaaaaa {
    aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc
} ddddddddddddddddddd"
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = f"aaaaaaaaaaaaaaaaaaa {
    aaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbb
    + cccccccccccccccccccccc
    + dddddddddddddddddddddddddddd
} ddddddddddddddddddd"
```

## Implicit concatenation

When the joined string would be too long, we can keep the two literals on separate lines
inside parentheses.

```py
a = f"test{
    expression
}flat" f"can be {
    joined
} togethereeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
a = (
    f"test{expression}flat"
    f"can be {joined} togethereeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

With a shorter second literal the whole assignment takes exactly 88 columns, including the
comment. We can join the f-strings and remove the line breaks inside both fields.

```py
a = f"test{
    expression
}flat" f"can be {
    joined
} togethereeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
a = f"test{expression}flatcan be {joined} togethereeeeeeeeeeeeeeeeeeeeeeeeeee"  # inline
```

## Line breaks inside a single f-string

The trailing comma expands the list inside the replacement field. Since the f-string already
breaks there, we can leave it beside the assignment target without wrapping it in parentheses.

```py
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment

aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment
```

A subscript gives us another place to break the assignment, but the trailing comma in `[a,]`
already forces the list to expand. We keep the target on one line and drop the optional
parentheses around the string.

```py
aaaaa[aaaaaaaaaaa] = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment

aaaaa[aaaaaaaaaaa] = (f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment

aaaaa[aaaaaaaaaaa] = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment
```

## Comments and line breaks inside replacement fields

A comment can force the field to span several lines. A newline inside a debug expression can
be part of the output.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a  # comment
    ]
}moreeeeeeeeeeeeeeeeeetest"  # comment
```

The comment after `a` keeps the list expanded. We can leave the subscript on one line and put
the second comment after the closing quote.

```py
aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a  # comment
    ]
}moreeeeeeeeeeeeeeeeeetest"  # comment
```

The newline before `a` appears in the debug output. Removing the parentheses around the string
must leave that newline and the spaces after it intact.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment
```

A newline in the middle of `a + b` or just before `=` also contributes to the debug text. We
keep it in its original position.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}moreeeeeeeeeeeeeeeeeetest"  # comment

aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
```

Here the target is a subscript. Whether the newline comes before or after `a`, we preserve it
and remove the parentheses around the f-string.

```py
aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaa[aaaaaaaaaaa] = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment

aaaaa[aaaaaaaaaaa] = f"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
```

## Multiline strings

The expression and its format specifier fit together inside the braces. Once that line break
disappears, we need parentheses to put the f-string and its comment below the assignment target.

```py
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeee{a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The newline after `.3f` is part of the format specifier. We have to keep it, even if the string
would fit without it.

```py
aaaaaaaaaaaaaaaaaa = f"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment

aaaaaaaaaaaaaaaaaa = (
    f"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = f"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment

aaaaaaaaaaaaaaaaaa = f"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment
```

The square brackets give the first comment a place to go. In the second assignment the comment
follows the f-string on its own line, so we keep the parentheses.

```py
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{[a, b,
    # comment
    ]}moee" # comment
)
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{[a, b,
    ]}moee"
    # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
        b,
        # comment
    ]
}moee"  # comment
aaaaaaaaaaaaaaaaaa = (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
            b,
        ]
    }moee"
    # comment
)
```

## Expressions containing f-strings

The second replacement field already spans several lines. The condition needs no extra
parentheses, and the colon stays beside the closing quote.

```py
if f"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}": pass
```

```py {data-mdtest="snapshot"}
if f"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

Parenthesizing the condition leaves less room for the long name. Removing the parentheses lets
it fit on its own line with one level of indentation.

```py
if (
    f"aaaaaaaaaaa {ttttteeeeeeeeest} more {
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    }"
): pass
```

```py {data-mdtest="snapshot"}
if f"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

The shorter name fits inside the `if` header. A comment after the opening brace forces the
expression onto the next line even at this length.

```py
if f"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}": pass

if f"aaaaaaaaaaa {ttttteeeeeeeeest} more {  # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}": pass
```

```py {data-mdtest="snapshot"}
if f"aaaaaaaaaaa {ttttteeeeeeeeest} more {aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa}":
    pass

if f"aaaaaaaaaaa {ttttteeeeeeeeest} more {  # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

With Python 3.11 as the target, we avoid introducing a line break in the first field even though
its list ends in a comma. The second field already spans lines, so we can keep the longer name
on its own line.

```py
if f"aaaaaaaaaaa {[ttttteeeeeeeeest,]} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass

if (
    f"aaaaaaaaaaa {[ttttteeeeeeeeest,]} more {
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    }"
):
    pass
```

```py {data-mdtest="snapshot"}
if f"aaaaaaaaaaa {[ttttteeeeeeeeest]} more {aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa}":
    pass

if f"aaaaaaaaaaa {[ttttteeeeeeeeest]} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

## Loops and context managers

Removing the newline inside the replacement field lets the first f-string fit beside `for a in`.
Ten more characters in the second f-string take it to exactly 88 columns on an indented line.

```py
for a in f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeee":
    pass

for a in f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass
```

```py {data-mdtest="snapshot"}
for a in f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeee":
    pass

for a in (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

The first iterable already breaks inside the field, so the opening quote can stay on the `for`
line. In the second loop we keep the parentheses to avoid splitting a single-line field.

```py
for a in f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

for a in (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

```py {data-mdtest="snapshot"}
for a in f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression
}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

for a in (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

The shorter context manager fits on the `with` line once we remove the newline inside the field.
For the longer one we add parentheses and move the whole f-string to the next line.

```py
with f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeee":
    pass

with f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass
```

```py {data-mdtest="snapshot"}
with f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeee":
    pass

with (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

When the longer string already has a multiline field, we can break there instead. The second
string has no break inside its field, so we keep the parentheses.

```py
with f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

with (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

```py {data-mdtest="snapshot"}
with f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression
}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

with (
    f"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

## Assertions and calls

Both the condition and the message fit on one line in the first assertion. With a longer
message, we keep the break inside its replacement field.

```py
assert f"aaaaaaaaa{
        expression}bbbbbbbbbbbb", f"cccccccccc{
                expression}dddddddddd"

assert f"aaaaaaaaa{expression}bbbbbbbbbbbb", f"cccccccccccccccc{
        expression}dddddddddddddddd"
```

```py {data-mdtest="snapshot"}
assert f"aaaaaaaaa{expression}bbbbbbbbbbbb", f"cccccccccc{expression}dddddddddd"

assert f"aaaaaaaaa{expression}bbbbbbbbbbbb", f"cccccccccccccccc{
    expression
}dddddddddddddddd"
```

In the first assertion only the message needs parentheses. When the condition itself is too
long, we break inside its field if it already spans lines. Otherwise we parenthesize the
condition.

```py
assert f"aaaaaaaaa{expression}bbbbbbbbbbbb", f"cccccccccccccccc{expression}dddddddddddddddd"

assert f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
        expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", f"ccccccc{expression}dddddddddd"

assert f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", f"ccccccc{expression}dddddddddd"
```

```py {data-mdtest="snapshot"}
assert f"aaaaaaaaa{expression}bbbbbbbbbbbb", (
    f"cccccccccccccccc{expression}dddddddddddddddd"
)

assert f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", f"ccccccc{expression}dddddddddd"

assert (
    f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
), f"ccccccc{expression}dddddddddd"
```

Now both the condition and the message need to break. Each string can use its existing multiline
field, or get its own parentheses if its field started on one line.

```py
assert f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
        expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", f"ccccccccccccccccccccc {
                expression} dddddddddddddddddddddddddd"

assert f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", f"cccccccccccccccccccccccccccccccc {expression} ddddddddddddddddddddddddddddddddddddd"
```

```py {data-mdtest="snapshot"}
assert f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", f"ccccccccccccccccccccc {
    expression
} dddddddddddddddddddddddddd"

assert (
    f"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
), (
    f"cccccccccccccccccccccccccccccccc {expression} ddddddddddddddddddddddddddddddddddddd"
)
```

Both fields fit on one line by themselves. Only the shorter string also leaves room for the
surrounding `call(...)`.

```py
call(f"{
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
}")

call(f"{
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
}")
```

```py {data-mdtest="snapshot"}
call(f"{testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}")

call(
    f"{testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}"
)
```

A comment keeps the first call’s argument multiline. In the second call the triple-quoted string
has no line breaks to start with. We move it to its own line and leave it overlong.

```py
call(f"{  # comment
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
}")

call(f"""aaaaaaaaaaaaaaaa bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}""")
```

```py {data-mdtest="snapshot"}
call(
    f"{  # comment
        testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    }"
)

call(
    f"""aaaaaaaaaaaaaaaa bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}"""
)
```

When the call has a single argument, we can keep the opening quotes next to `call(` if the
triple-quoted string itself spans several lines. A line break inside a replacement field alone
doesn’t count.

```py
call(f"""aaaaaaaaaaaaaaaa bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
                }""")

call(f"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
                }""")
```

```py {data-mdtest="snapshot"}
call(
    f"""aaaaaaaaaaaaaaaa bbbbbbbbbb {
        testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    }"""
)

call(f"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}""")
```

We also respect a line break between `call(` and the opening quotes.

```py
call(f"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
                }""")

call(
    f"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
                }"""
)
```

```py {data-mdtest="snapshot"}
call(f"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
}""")

call(
    f"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {
        testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
    }"""
)
```

The multiline literal belongs to the expression inside the braces. We break after `call(` and
indent the addition without changing the spaces before `more` inside the literal.

```py
call(f"{
    aaaaaa
    + '''test
    more'''
}")
```

```py {data-mdtest="snapshot"}
call(
    f"{
        aaaaaa
        + '''test
    more'''
    }"
)
```

## Indentation

The literal `hello` starts in column one. We [indent the
expression](https://github.com/astral-sh/ruff/discussions/9785#discussioncomment-8470590)
relative to the statement containing the f-string, one level deeper than `foo`.

```py
if indent0:
    if indent1:
        if indent2:
            foo = f"""hello world
hello {
          f"aaaaaaa {
              [
                  'aaaaaaaaaaaaaaaaaaaaa',
                  'bbbbbbbbbbbbbbbbbbbbb',
                  'ccccccccccccccccccccc',
                  'ddddddddddddddddddddd'
              ]
          } bbbbbbbb" +
          [
              'aaaaaaaaaaaaaaaaaaaaa',
              'bbbbbbbbbbbbbbbbbbbbb',
              'ccccccccccccccccccccc',
              'ddddddddddddddddddddd'
          ]
      } --------
"""
```

```py {data-mdtest="snapshot"}
if indent0:
    if indent1:
        if indent2:
            foo = f"""hello world
hello {
                f"aaaaaaa {
                    [
                        'aaaaaaaaaaaaaaaaaaaaa',
                        'bbbbbbbbbbbbbbbbbbbbb',
                        'ccccccccccccccccccccc',
                        'ddddddddddddddddddddd',
                    ]
                } bbbbbbbb"
                + [
                    "aaaaaaaaaaaaaaaaaaaaa",
                    "bbbbbbbbbbbbbbbbbbbbb",
                    "ccccccccccccccccccccc",
                    "ddddddddddddddddddddd",
                ]
            } --------
"""
```

## Implicit concatenation across lines

The apostrophe in `it's` would need escaping inside a single-quoted string. We keep the double
quotes around that string even when we switch all three outer strings to double quotes.

```py
_ = (
    'This string should change its quotes to double quotes'
    f'This string uses double quotes in an expression {"it's a quote"}'
    f'This f-string does not use any quotes.'
)
```

```py {data-mdtest="snapshot"}
_ = (
    "This string should change its quotes to double quotes"
    f"This string uses double quotes in an expression {"it's a quote"}"
    f"This f-string does not use any quotes."
)
```

## Expressions in long strings

Even when the string exceeds the line length, the power expression stays on one line without
spaces around `**` ([#14487](https://github.com/astral-sh/ruff/issues/14487)).

```py
f"aaaaaaaaaaaaaaaaaaaaaaaaaa {10**27} bbbbbbbbbbbbbbbbbbbbbbbbbb ccccccccccccccccccccccccc"
```

Joining adjacent literals used to drop the entire first branch of the conditional in the longer
example, leaving `{ if True else ''}`
([#14778](https://github.com/astral-sh/ruff/issues/14778)).

```py
f"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' 'a' if True else ""}"
f"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' 'a' if True else ""}"
```

```py {data-mdtest="snapshot"}
f"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' if True else ''}"
f"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' if True else ''}"
```

## Quote reuse

With double quotes around the f-string, a plain string inside a replacement field can use single
quotes even on Python 3.11.

```py
f"{'a'}"
```

Changing the quotes inside a debug expression would change the text it prints. With Python 3.11
as the target, we also have to avoid reusing those quotes for the enclosing f-string.

```py
f'foo {10 + len("bar")=}'
f'''foo {10 + len("""bar""")=}'''
```

## Nested strings

Regression test for [#13935](https://github.com/astral-sh/ruff/issues/13935).

```py
f'{1: hy "user"}'
f'{1:hy "user"}'
f'{1: abcd "{1}" }'
f'{1: abcd "{'aa'}" }'
f'{1=: "abcd {'aa'}}'
f'{x:a{z:hy "user"}} \'\'\''
```

```py {data-mdtest="snapshot"}
f'{1: hy "user"}'
f'{1:hy "user"}'
f'{1: abcd "{1}" }'
f'{1: abcd "{"aa"}" }'
f'{1=: "abcd {'aa'}}'
f"{x:a{z:hy \"user\"}} '''"
```

In the first example the format specifier belongs to a nested f-string. Its quotes don’t prevent
us from changing the outer quotes. A replacement field within a format specifier still belongs
to the same f-string.

```py
f'{f'{z=:hy "user"}'} \'\'\''


f'{1=: "abcd \'\'}'  # Don't change the outer quotes, or it results in a syntax error
f'{1=: abcd \'\'}'  # Changing the quotes here is fine because the inner quotes aren't the opposite quotes
f'{1=: abcd \"\"}'  # Changing the quotes here is fine because the inner quotes are escaped
f'{x=:hy "user"} \'\'\''
f'{x=:a{y:hy "user"}} \'\'\''
f'{x=:a{y:{z:hy "user"}}} \'\'\''
f'{x:a{y=:{z:hy "user"}}} \'\'\''
```

```py {data-mdtest="snapshot"}
f"{f'{z=:hy "user"}'} '''"


f'{1=: "abcd \'\'}'  # Don't change the outer quotes, or it results in a syntax error
f"{1=: abcd \'\'}"  # Changing the quotes here is fine because the inner quotes aren't the opposite quotes
f"{1=: abcd \"\"}"  # Changing the quotes here is fine because the inner quotes are escaped
f'{x=:hy "user"} \'\'\''
f'{x=:a{y:hy "user"}} \'\'\''
f'{x=:a{y:{z:hy "user"}}} \'\'\''
f'{x:a{y=:{z:hy "user"}}} \'\'\''
```

The quotes around `this` can’t close a triple-quoted f-string. In the last example we keep the
outer single quotes because the Python 3.11 target makes us check the entire debug field for
double quotes.

```py
f"""{1=: "this" is fine}"""
f'''{1=: "this" is fine}'''  # Change quotes to double quotes because they're preferred
f'{1=: {'ab"cd"'}}'  # It's okay if the quotes are in an expression part.
```

```py {data-mdtest="snapshot"}
f"""{1=: "this" is fine}"""
f"""{1=: "this" is fine}"""  # Change quotes to double quotes because they're preferred
f'{1=: {'ab"cd"'}}'  # It's okay if the quotes are in an expression part.
```

## Braces around expressions

The first character of the formatted expression matters. We need a space before a set or a
dictionary to avoid writing `{{`, which would mean a literal brace. A parenthesized set already
starts with `(` ([#15459](https://github.com/astral-sh/ruff/issues/15459)).

```py
print(f"{ {1, 2, 3} - {2} }")
print(f"{ {1: 2}.keys() }")
print(f"{({1, 2, 3}) - ({2})}")
print(f"{1, 2, {3} }")
print(f"{(1, 2, {3})}")
```

```py {data-mdtest="snapshot"}
print(f"{ {1, 2, 3} - {2} }")
print(f"{ {1: 2}.keys() }")
print(f"{({1, 2, 3}) - ({2})}")
print(f"{1, 2, {3}}")
print(f"{(1, 2, {3})}")
```

A one-element tuple gets parentheses, so its opening brace no longer needs a space. A pair of
values can stay unparenthesized on one line and still needs the space before the dictionary
([#15535](https://github.com/astral-sh/ruff/issues/15535)).

```py
print(f"{ {}, }")  # A single item tuple gets parenthesized
print(f"{ {}.values(), }")
print(f"{ {}, 1 }")  # A tuple with multiple elements doesn't get parenthesized
print(f"{  # Tuple with multiple elements that doesn't fit on a single line gets parenthesized
    {}, 1,
}")
```

```py {data-mdtest="snapshot"}
print(f"{({},)}")  # A single item tuple gets parenthesized
print(f"{({}.values(),)}")
print(f"{ {}, 1 }")  # A tuple with multiple elements doesn't get parenthesized
print(
    f"{  # Tuple with multiple elements that doesn't fit on a single line gets parenthesized
        (
            {},
            1,
        )
    }"
)
```

We drop the trailing comma here. It shouldn't force the enclosing `print` call to expand
([#15536](https://github.com/astral-sh/ruff/issues/15536)).

```py
print(f"{ {}, 1, }")
```

```py {data-mdtest="snapshot"}
print(f"{ {}, 1 }")
```

## Quotes inside a nested f-string

Before Python 3.12, changing the quotes around `'nested'` to double quotes would end the outer
f-string, even though the inner f-string uses triple quotes
([#20774](https://github.com/astral-sh/ruff/issues/20774)).

```py
f"{f'''{'nested'} inner'''} outer"
```
