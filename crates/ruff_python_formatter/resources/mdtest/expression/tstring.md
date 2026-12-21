# Template string literals

```toml
target-version = "3.14"
```

The spelling of an interpolation is observable through its `expression` attribute.

## Adjacent strings and comments

Joining two adjacent template strings preserves the two interpolations in order. In preview we
drop the parentheses around the result.

```py
(
    t'{one}'
    t'{two}'
)
```

```py {data-mdtest="snapshot"}
# --- stable
(t"{one}{two}")

# --- preview
t"{one}{two}"
```

The escaped quote in this raw template string contributes a literal backslash to the value.

```py
rt"Not-so-tricky \"quote"
```

We add spaces around `+` in the interpolations. The parts containing `"{__file__}"` keep their
single quotes to avoid escaping the double quotes.

```py
result_f = (
    t'Traceback (most recent call last):\n'
    t'  File "{__file__}", line {lineno_f+5}, in _check_recursive_traceback_display\n'
    t'    f()\n'
    t'  File "{__file__}", line {lineno_f+1}, in f\n'
    t'    f()\n'
    t'  File "{__file__}", line {lineno_f+1}, in f\n'
    t'    f()\n'
    t'  File "{__file__}", line {lineno_f+1}, in f\n'
    t'    f()\n'
    # XXX: The following line changes depending on whether the tests
    # are run through the interactive interpreter or with -m
    # It also varies depending on the platform (stack size)
    # Fortunately, we don't care about exactness here, so we use regex
    rt'  \[Previous line repeated (\d+) more times\]' t'\n'
    t'RecursionError: maximum recursion depth exceeded\n'
)
```

```py {data-mdtest="snapshot"}
result_f = (
    t"Traceback (most recent call last):\n"
    t'  File "{__file__}", line {lineno_f + 5}, in _check_recursive_traceback_display\n'
    t"    f()\n"
    t'  File "{__file__}", line {lineno_f + 1}, in f\n'
    t"    f()\n"
    t'  File "{__file__}", line {lineno_f + 1}, in f\n'
    t"    f()\n"
    t'  File "{__file__}", line {lineno_f + 1}, in f\n'
    t"    f()\n"
    # XXX: The following line changes depending on whether the tests
    # are run through the interactive interpreter or with -m
    # It also varies depending on the platform (stack size)
    # Fortunately, we don't care about exactness here, so we use regex
    rt"  \[Previous line repeated (\d+) more times\]"
    t"\n"
    t"RecursionError: maximum recursion depth exceeded\n"
)
```

We keep the comment between the two literals. Attaching it to the expression inside the
preceding interpolation could cause us to lose it, as in the [corresponding f-string
examples](fstring.md#adjacent-strings-and-comments).

```py
(
    t'{1}'
    # comment 1
    t''
)
```

```py {data-mdtest="snapshot"}
(
    t"{1}"
    # comment 1
    t""
)
```

A comment after the first template string separates the two parts. A comment after the second
can follow the joined string instead.

```py
(
    t'{1}'  # comment 2
    t'{2}'
)

(
    t'{1}'
    t'{2}'  # comment 3
)
```

```py {data-mdtest="snapshot"}
(
    t"{1}"  # comment 2
    t"{2}"
)

(
    t"{1}{2}"  # comment 3
)
```

The comment after the inner opening parenthesis belongs with the second tuple element. We keep
those parentheses and put each element on its own line.

```py
(
    1, (  # comment 4
        t'{2}'
    )
)
```

```py {data-mdtest="snapshot"}
(
    1,
    (  # comment 4
        t"{2}"
    ),
)
```

This time the comment follows the first tuple element. Keeping its parentheses gives the comment
a line of its own before the comma.

```py
(
    (
        t'{1}'
        # comment 5
    ),
    2
)
```

```py {data-mdtest="snapshot"}
(
    (
        t"{1}"
        # comment 5
    ),
    2,
)
```

The empty string inside the braces doesn't prevent us from using triple double quotes for `x`.
The literal `"""` in `y` does. In `z` we choose the delimiter for each part independently
([#6841](https://github.com/astral-sh/ruff/issues/6841)).

```py
x = t'''a{""}b'''
y = t'''c{1}d"""e'''
z = t'''a{""}b''' t'''c{1}d"""e'''
```

```py {data-mdtest="snapshot"}
x = t"""a{""}b"""
y = t'''c{1}d"""e'''
z = t"""a{""}b""" t'''c{1}d"""e'''
```

## Expressions inside interpolations

The debug form includes the source text before the equals sign in the template. We preserve that
text, including spacing around the comment, while reindenting the ordinary interpolation.

```py
x = t"{a}"
x = t"{
    a = }"
x = t"{ # comment 6
    a }"
x = t"{   # comment 7
    a = }"
```

```py {data-mdtest="snapshot"}
x = t"{a}"
x = t"{
    a = }"
x = t"{  # comment 6
    a
}"
x = t"{   # comment 7
    a = }"
```

We only wrap the template string in parentheses if moving it to an indented line makes it fit.
The first string would still be too long.

```py
aaaaaaaaaaa = (
    t"asaaaaaaaaaaaaaaaa { aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd } cccccccccc"
)
aaaaaaaaaaa = t"asaaaaaaaaaaaaaaaa { aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc } cccccccccc"
aaaaaaaaaaa = (
    t"asaaaaaaaaaaaaaaaa { aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc } cccccccccc"
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = t"asaaaaaaaaaaaaaaaa {aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd} cccccccccc"
aaaaaaaaaaa = (
    t"asaaaaaaaaaaaaaaaa {aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc} cccccccccc"
)
aaaaaaaaaaa = (
    t"asaaaaaaaaaaaaaaaa {aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc} cccccccccc"
)
```

With `=`, the template includes the expression’s spelling in its literal text. We preserve the
quotes, spacing and comments that we would otherwise reformat.

```py
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" } ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 8
                                             "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" } ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb' = } ccccccccccccccc"
```

```py {data-mdtest="snapshot"}
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa {'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb'} ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa {  # comment 8
    'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb'
} ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" = } ccccccccccccccc"
x = t"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { # comment 9
                                             'bbbbbbbbbbbbbbbbbbbbbbbbbbbbb' = } ccccccccccccccc"
```

The first template stays on one line. Once either interpolation contains a line break, we can
split the rightmost interpolation even if the original break was in the first.

```py
x = t"aaaaaaaaaaaa { bbbbbbbbbbbbbb } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"

x = t"aaaaaaaaaaaa {
        bbbbbbbbbbbbbb } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa { bbbbbbbbbbbbbb
                    } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa { bbbbbbbbbbbbbb } cccccccccccccccccccc {
        ddddddddddddddd } eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa { bbbbbbbbbbbbbb } cccccccccccccccccccc { ddddddddddddddd
                                                            } eeeeeeeeeeeeee"
```

```py {data-mdtest="snapshot"}
x = t"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {ddddddddddddddd} eeeeeeeeeeeeee"

x = t"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {
    ddddddddddddddd
} eeeeeeeeeeeeee"
```

A comment determines which interpolation has to break.

```py
x = t"aaaaaaaaaaaa { bbbbbbbbbbbbbb # comment 10
                    } cccccccccccccccccccc { ddddddddddddddd } eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa { bbbbbbbbbbbbbb
                    } cccccccccccccccccccc { # comment 11
                                            ddddddddddddddd } eeeeeeeeeeeeee"
```

```py {data-mdtest="snapshot"}
x = t"aaaaaaaaaaaa {
    bbbbbbbbbbbbbb  # comment 10
} cccccccccccccccccccc {ddddddddddddddd} eeeeeeeeeeeeee"
x = t"aaaaaaaaaaaa {bbbbbbbbbbbbbb} cccccccccccccccccccc {  # comment 11
    ddddddddddddddd
} eeeeeeeeeeeeee"
```

## Braces inside an interpolation

A space separates the brace that starts the interpolation from the brace that starts a set or
a dictionary.

```py
x = t"{ {'x': 1, 'y': 2} }"
x = t"{ {'x': 1, 'y': 2}}"
x = t"{ {'x': 1, 'y': 2} = }"
x = t"{  # comment 12
    {'x': 1, 'y': 2} }"
x = t"{    # comment 13
    {'x': 1, 'y': 2} = }"
x = t"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}!s} bbbbbb"
x = t"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}:.3f} bbbbbb"
```

```py {data-mdtest="snapshot"}
x = t"{ {'x': 1, 'y': 2} }"
x = t"{ {'x': 1, 'y': 2} }"
x = t"{ {'x': 1, 'y': 2} = }"
x = t"{  # comment 12
    {'x': 1, 'y': 2}
}"
x = t"{    # comment 13
    {'x': 1, 'y': 2} = }"
x = t"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}!s} bbbbbb"
x = t"aaaaa { {'aaaaaa', 'bbbbbbb', 'ccccccccc'}:.3f} bbbbbb"
```

Splitting the interpolation across lines also separates the opening braces.

```py
xxxxxxx = t"{
    {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbb', 'ccccccccccccccccccccc'}
}"
xxxxxxx = t"{
    {'aaaaaaaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'}
}"
```

```py {data-mdtest="snapshot"}
xxxxxxx = (
    t"{ {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbb', 'ccccccccccccccccccccc'} }"
)
xxxxxxx = t"{
    {
        'aaaaaaaaaaaaaaaaaaaaaaaaa',
        'bbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'cccccccccccccccccccccccccc',
    }
}"
```

## Quotes

We can avoid escapes by changing the quotes around the template. In the last example we change
the quotes inside the interpolation instead.

```py
t"foo 'bar' {x}"
t"foo \"bar\" {x}"
t'foo "bar" {x}'
t'foo \'bar\' {x}'
t"foo {"bar"}"
```

```py {data-mdtest="snapshot"}
t"foo 'bar' {x}"
t'foo "bar" {x}'
t'foo "bar" {x}'
t"foo 'bar' {x}"
t"foo {'bar'}"
```

We count the quotes in the literal parts of the template. In the raw f-strings below, adding a
backslash to change the delimiter would change the value.

```py
t"single quoted '{x}' double quoted \"{x}\"" # Same number of quotes => use preferred quote style
t"single quote ' {x} double quoted \"{x}\""  # More double quotes => use single quotes
t"single quoted '{x}' double quote \" {x}"  # More single quotes => use double quotes

fr"single quotes ' {x}"  # Keep double because `'` can't be escaped
fr'double quotes " {x}'  # Keep single because `"` can't be escaped
fr'flip quotes {x}'  # Use preferred quotes, because raw string contains now quotes.
```

```py {data-mdtest="snapshot"}
t"single quoted '{x}' double quoted \"{x}\""  # Same number of quotes => use preferred quote style
t'single quote \' {x} double quoted "{x}"'  # More double quotes => use single quotes
t"single quoted '{x}' double quote \" {x}"  # More single quotes => use double quotes

rf"single quotes ' {x}"  # Keep double because `'` can't be escaped
rf'double quotes " {x}'  # Keep single because `"` can't be escaped
rf"flip quotes {x}"  # Use preferred quotes, because raw string contains now quotes.
```

## Escape sequences

A quote in the inner string can make reusing the outer quotes worthwhile. With `len`, single
quotes around `bar` avoid both escapes and quote reuse.

```py
t"foo {'\'bar\''}"
t"foo {'\"bar\"'}"

t'foo {10 + len("bar")}'
t"foo {10 + len('bar')}"
```

```py {data-mdtest="snapshot"}
t"foo {"'bar'"}"
t"foo {'"bar"'}"

t"foo {10 + len('bar')}"
t"foo {10 + len('bar')}"
```

In a debug interpolation we preserve the quotes around `bar`, but we can still change the outer
delimiter.

```py
t'foo {10 + len("bar")=}'
t'''foo {10 + len('''bar''')=}'''
t'''foo {10 + len('bar')=}'''  # Fine to change the quotes because it uses triple quotes

t"""test {'inner'}"""
t"""test {"inner"}"""
t"""test {'''inner'''}"""
```

```py {data-mdtest="snapshot"}
t"foo {10 + len("bar")=}"
t"""foo {10 + len('''bar''')=}"""
t"""foo {10 + len('bar')=}"""  # Fine to change the quotes because it uses triple quotes

t"""test {"inner"}"""
t"""test {"inner"}"""
t"""test {'''inner'''}"""
```

Template strings can reuse the outer quotes inside an interpolation. The inner text can still
contain a double quote when we switch the inner delimiter to triple single quotes.

```py
t'{"""other " """}'
t'{"""other " """ + "more"}'
t'{b"""other " """}'
t'{t"""other " """}'
```

```py {data-mdtest="snapshot"}
t"{'''other " '''}"
t"{'''other " ''' + 'more'}"
t"{b'''other " '''}"
t"{t'''other " '''}"
```

The inner template can use ordinary double quotes inside a triple-double-quoted template. When
both templates are triple-quoted we alternate delimiters, leaving the innermost string free to
use triple double quotes.

```py
t"""test {t'inner {'''inner inner'''}'}"""
t"""test {t'''inner {"""inner inner"""}'''}"""
```

```py {data-mdtest="snapshot"}
t"""test {t"inner {'''inner inner'''}"}"""
t"""test {t'''inner {"""inner inner"""}'''}"""
```

## Line breaks inside an interpolation

Even though the list takes the template past 88 columns, we keep the interpolation on one line
when it starts that way.

```py
t"aaaaaaa {['aaaaaaaaaaaaaaa', 'bbbbbbbbbbbbb', 'ccccccccccccccccc', 'ddddddddddddddd', 'eeeeeeeeeeeeee']} aaaaaaa"
```

A trailing comma alone doesn't make us expand the single-line interpolation. In the
triple-quoted string the list already spans several lines.

```py
t"aaaaaaa {['aaaaaaaaaaaaaaa', 'bbbbbbbbbbbbb', 'ccccccccccccccccc', 'ddddddddddddddd', 'eeeeeeeeeeeeee',]} aaaaaaa"

t"""aaaaaa {[
    xxxxxxxx,
    yyyyyyyy,
]} ccc"""
```

```py {data-mdtest="snapshot"}
t"aaaaaaa {['aaaaaaaaaaaaaaa', 'bbbbbbbbbbbbb', 'ccccccccccccccccc', 'ddddddddddddddd', 'eeeeeeeeeeeeee']} aaaaaaa"

t"""aaaaaa {
    [
        xxxxxxxx,
        yyyyyyyy,
    ]
} ccc"""
```

When the elements don’t fit on one line inside the brackets, we add the trailing comma.

```py
t"aaaaaa {[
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
t"aaaaaa {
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
braces, so the template string no longer needs the surrounding parentheses.

```py
xxxxxxxxxxxxxxx = (
    t"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbb {
        xxxxxxxxxxx  # comment 14
        + yyyyyyyyyy
    } dddddddddd"
)
```

```py {data-mdtest="snapshot"}
xxxxxxxxxxxxxxx = t"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbb {
    xxxxxxxxxxx  # comment 14
    + yyyyyyyyyy
} dddddddddd"
```

We put two spaces before the comments after `{` and `foo`. The comment before `}` stays inside
the braces, while the one after the closing quote stays outside.

```py
t"{ # comment 15
    # comment 16
    foo # comment 17
    # comment 18
}"  # comment 19
# comment 20
```

```py {data-mdtest="snapshot"}
t"{  # comment 15
    # comment 16
    foo  # comment 17
    # comment 18
}"  # comment 19
# comment 20
```

We can break before `variable`. Breaking between `.3f` and `}` would introduce a newline in the
format specifier, which requires triple quotes.

```py
t"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {
    variable
    :.3f} ddddddddddddddd eeeeeeee"
```

```py {data-mdtest="snapshot"}
t"aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {
    variable:.3f} ddddddddddddddd eeeeeeee"
```

## Format specifiers in triple-quoted strings

A newline in the format specifier is part of the string.

```py
t"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {variable
    :.3f} ddddddddddddddd eeeeeeee"""
t"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {variable
    :.3f
} ddddddddddddddd eeeeeeee"""
```

```py {data-mdtest="snapshot"}
t"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {
    variable:.3f} ddddddddddddddd eeeeeeee"""
t"""aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbb ccccccccccc {
    variable:.3f
} ddddddddddddddd eeeeeeee"""
```

Inside a triple-quoted string, even `# comment` is literal text if it follows the colon in the
interpolation.

```py
aaaaaaaaaaa = t"""asaaaaaaaaaaaaaaaa {
        aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment
} cccccccccc"""
aaaaaaaaaaa = t"""asaaaaaaaaaaaaaaaa {
        aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment} cccccccccc"""
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaa = t"""asaaaaaaaaaaaaaaaa {
    aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment
} cccccccccc"""
aaaaaaaaaaa = t"""asaaaaaaaaaaaaaaaa {
    aaaaaaaaaaaa + bbbbbbbbbbbb + ccccccccccccccc + dddddddd:.3f
     # comment} cccccccccc"""
```

## Debug expressions

The spaces on both sides of `=` appear in the debug text. We keep those spaces but drop the
spaces after `!r` and the newline after `!s`.

```py
x = t"aaaaaaaaa { x   = !r  }"

x = t"{x   =   !s
         :>0}"
```

```py {data-mdtest="snapshot"}
x = t"aaaaaaaaa { x   = !r}"

x = t"{x   =   !s:>0}"
```

These f-strings use the same Python 3.14 target as the template strings. Here a nested
replacement field contains a comment. We keep the closing braces together so the format
specifier doesn't gain a newline.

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

The outer interpolation is a debug expression. We leave its format specifier verbatim too,
including the comment and the indentation in the nested interpolation for `y`.

```py
x = t"""
{              # comment 22
 x =   :.0{y # comment 23
           }f}"""
```

The outer interpolation contains another template string. We keep the original spacing around
`x =` in the inner debug expression.

```py
x = t"""{"foo " +    # comment 24
    t"{   x =

       }"    # comment 25
 }
        """
```

```py {data-mdtest="snapshot"}
x = t"""{
    "foo "  # comment 24
    + t"{   x =

       }"  # comment 25
}
        """
```

We can now reindent the nested interpolation for `x`. The lines starting with `# comment 27` and
`# comment 28` are literal text in the format specifier, so we preserve their indentation.

```py
t"""{  # comment 26
    foo # after foo
   :>{
          x # after x
          }
    # comment 27
    # comment 28
} woah {x}"""
```

```py {data-mdtest="snapshot"}
t"""{  # comment 26
    foo  # after foo
    :>{
        x  # after x
    }
    # comment 27
    # comment 28
} woah {x}"""
```

## Template strings in assignments

If the template fits on an indented line, we wrap it in parentheses before trying to split an
interpolation.

```py
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"
)
```

When the set fits inside the braces on one line, we separate the two opening braces with a space
so they don’t become a literal brace. For the larger set we break between the braces and put
each element on its own line.

```py
xxxxxxx = t"{
    {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'}
}"

xxxxxxx = t"{
    {'aaaaaaaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'}
}"
```

```py {data-mdtest="snapshot"}
xxxxxxx = (
    t"{ {'aaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccc'} }"
)

xxxxxxx = t"{
    {
        'aaaaaaaaaaaaaaaaaaaaaaaaa',
        'bbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'cccccccccccccccccccccccccc',
    }
}"
```

The trailing comment has to fit on that line too. With the longer comment we break inside the
interpolation.

```py
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"  # comment

aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"  # comment loooooooong
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment
)

aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression
}moreeeeeeeeeeeeeeeee"  # comment loooooooong
```

Here the interpolation starts out on one line. We remove the parentheses and leave the line over
the limit.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment loooooooong
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment loooooooong
```

## Long interpolations

Once the list already spans multiple lines, its trailing comma forces a line per element. The
same layout works for a single name and an unpacking target.

```py
aaaa = t"aaaa {[
    1, 2,
]} bbbb"
aaaa, bbbb = t"aaaa {[
    1, 2,
]} bbbb"
```

```py {data-mdtest="snapshot"}
aaaa = t"aaaa {
    [
        1,
        2,
    ]
} bbbb"
aaaa, bbbb = t"aaaa {
    [
        1,
        2,
    ]
} bbbb"
```

With two targets, the template and its comment fit together on a line of their own.

```py
aaaaaaaaaaaaaaaaaa, bbbbbbbbbbb = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression}moreeeeeeeeeeeeeeeee"  # comment
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa, bbbbbbbbbbb = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeee"  # comment
)
```

Here the interpolation starts on one line, so we keep it on one line. The template takes
89 columns on an indented line. In preview we leave it next to `=` whether or not the input
includes parentheses.

```py
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    t"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = t"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
```

```py {data-mdtest="snapshot"}
# --- stable
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    t"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    t"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)

# --- preview
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = t"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = t"aaaaaaaaaaaaaaaaaaa {aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
```

A line break inside the interpolation lets us drop the outer parentheses and break at the
braces. In the longer expression we also break before each `+`.

```py
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    t"aaaaaaaaaaaaaaaaaaa {
        aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc} ddddddddddddddddddd"
)
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = (
    t"aaaaaaaaaaaaaaaaaaa {
        aaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbb + cccccccccccccccccccccc + dddddddddddddddddddddddddddd} ddddddddddddddddddd"
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = t"aaaaaaaaaaaaaaaaaaa {
    aaaaaaaaa + bbbbbbbbbbb + cccccccccccccc
} ddddddddddddddddddd"
aaaaaaaaaaaa["bbbbbbbbbbbbbbbb"] = t"aaaaaaaaaaaaaaaaaaa {
    aaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbb
    + cccccccccccccccccccccc
    + dddddddddddddddddddddddddddd
} ddddddddddddddddddd"
```

## Implicit concatenation

Joining the two parts would take 88 columns for the template alone, leaving no room for
indentation. We give each part its own line and put the comment after the closing parenthesis.

```py
a = t"test{
    expression
}flat" t"can be {
    joined
} togethereeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
a = (
    t"test{expression}flat"
    t"can be {joined} togethereeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
)  # inline
```

With a shorter second literal the whole assignment takes exactly 88 columns, including the
comment. We can join the templates and remove the line breaks inside both interpolations.

```py
a = t"test{
    expression
}flat" t"can be {
    joined
} togethereeeeeeeeeeeeeeeeeeeeeeeeeee" # inline
```

```py {data-mdtest="snapshot"}
a = t"test{expression}flatcan be {joined} togethereeeeeeeeeeeeeeeeeeeeeeeeeee"  # inline
```

## Line breaks inside a single template string

The trailing comma expands the list inside the interpolation. We can keep the opening quote
beside the assignment target and the comment beside the closing quote.

```py
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment
```

Adding parentheses around the template doesn’t let us collapse `[a,]`. The trailing comma still
expands the list, so we remove the extra parentheses.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment
```

A subscript gives us another place to break the assignment, but the trailing comma in `[a,]`
already forces the list to expand. We keep the target on one line and drop the optional
parentheses around the string.

```py
aaaaa[aaaaaaaaaaa] = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment

aaaaa[aaaaaaaaaaa] = (t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
[a,]
}moreeeeeeeeeeeeeeeeeeee" # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment

aaaaa[aaaaaaaaaaa] = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
    ]
}moreeeeeeeeeeeeeeeeeeee"  # comment
```

Here a comment on the only list element forces the interpolation to span several lines. We keep
that comment with `a` and the other one after the template.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a  # comment
    ]
}moreeeeeeeeeeeeeeeeeetest"  # comment
```

The comment after `a` keeps the list expanded. We can leave the subscript on one line and put
the second comment after the closing quote.

```py
aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{[
        a  # comment
    ]}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a  # comment
    ]
}moreeeeeeeeeeeeeeeeeetest"  # comment
```

## Comments and line breaks inside interpolations

The newline in this debug interpolation is part of the text it produces. Keeping it leaves room
for the whole assignment without the outer parentheses.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment
```

A newline in the middle of `a + b` or just before `=` also contributes to the debug text. We
keep it in its original position.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeee{a +
    b=}moreeeeeeeeeeeeeeeeeetest"  # comment

aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
```

Here the target is a subscript. Whether the newline comes before or after `a`, we preserve it
and remove the parentheses around the template.

```py
aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaa[aaaaaaaaaaa] = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaa[aaaaaaaaaaa] = t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a=}moreeeeeeeeeeeeeeeeeetest"  # comment

aaaaa[aaaaaaaaaaa] = t"testeeeeeeeeeeeeeeeeeeeeeeeee{a
    =}moreeeeeeeeeeeeeeeeeetest"  # comment
```

## Multiline strings

The format specifier fits beside `a`. After joining those lines we need to move the template
string and its comment below the assignment target.

```py
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment

aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment
)

aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeee{a:.3f}moreeeeeeeeeeeeeeeeeetest"  # comment
)
```

The newline after `.3f` is part of the format specifier and has to stay.

```py
aaaaaaaaaaaaaaaaaa = t"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment

aaaaaaaaaaaaaaaaaa = (
    t"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment

aaaaaaaaaaaaaaaaaa = t"""testeeeeeeeeeeeeeeeeeeeeeeeee{
    a:.3f
    }moreeeeeeeeeeeeeeeeeetest"""  # comment
```

We can remove the parentheses when the comment is inside the list. We still need them when the
comment follows the template on its own line.

```py
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{[a, b,
    # comment
    ]}moee" # comment
)
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{[a, b,
    ]}moee"
    # comment
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaa = t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    [
        a,
        b,
        # comment
    ]
}moee"  # comment
aaaaaaaaaaaaaaaaaa = (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        [
            a,
            b,
        ]
    }moee"
    # comment
)
```

The long name needs a line of its own inside the interpolation. With the break inside the braces
we can omit the parentheses around the condition in both cases.

```py
if t"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}": pass

if (
    t"aaaaaaaaaaa {ttttteeeeeeeeest} more {
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    }"
): pass
```

```py {data-mdtest="snapshot"}
if t"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass

if t"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

The shorter name fits inside the `if` header. A comment after the opening brace forces the
expression onto the next line even at this length.

```py
if t"aaaaaaaaaaa {ttttteeeeeeeeest} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}": pass

if t"aaaaaaaaaaa {ttttteeeeeeeeest} more {  # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}": pass
```

```py {data-mdtest="snapshot"}
if t"aaaaaaaaaaa {ttttteeeeeeeeest} more {aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa}":
    pass

if t"aaaaaaaaaaa {ttttteeeeeeeeest} more {  # comment
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

The second interpolation already spans multiple lines. On Python 3.14 this also lets us expand
the list in the first interpolation in response to its trailing comma. Only the longer name
needs a line of its own.

```py
if t"aaaaaaaaaaa {[ttttteeeeeeeeest,]} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass

if (
    t"aaaaaaaaaaa {[ttttteeeeeeeeest,]} more {
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    }"
):
    pass
```

```py {data-mdtest="snapshot"}
if t"aaaaaaaaaaa {
    [
        ttttteeeeeeeeest,
    ]
} more {aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa}":
    pass

if t"aaaaaaaaaaa {
    [
        ttttteeeeeeeeest,
    ]
} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

Starting without parentheses around the longer condition gives the same result. The list expands
and the long name stays on its own line.

```py
if t"aaaaaaaaaaa {[ttttteeeeeeeeest,]} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

```py {data-mdtest="snapshot"}
if t"aaaaaaaaaaa {
    [
        ttttteeeeeeeeest,
    ]
} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

## Loops and context managers

Removing the newline inside the interpolation lets the first template fit beside `for a in`. Ten
more characters in the second template take it to exactly 88 columns on an indented line.

```py
for a in t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeee":
    pass

for a in t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass
```

```py {data-mdtest="snapshot"}
for a in t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeee":
    pass

for a in (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

The first iterable already breaks inside the interpolation, so the opening quote can stay on the
`for` line. In the second loop we keep the parentheses to avoid splitting a single-line
interpolation.

```py
for a in t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

for a in (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

```py {data-mdtest="snapshot"}
for a in t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression
}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

for a in (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

The shorter context manager fits on the `with` line once we remove the newline inside the
interpolation. For the longer one we add parentheses and move the whole template string to the
next line.

```py
with t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeee":
    pass

with t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass
```

```py {data-mdtest="snapshot"}
with t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeee":
    pass

with (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

When the longer string already has a multiline interpolation, we can break there instead. The
second string has no break inside its interpolation, so we keep the parentheses.

```py
with t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
        expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

with (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

```py {data-mdtest="snapshot"}
with t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{
    expression
}moreeeeeeeeeeeeeeeeeeeeeeeeeeeeee":
    pass

with (
    t"testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee{expression}moreeeeeeeeeeeeeeeeeeeeeeeeeeeee"
):
    pass
```

## Assertions and calls

The first condition and message fit together after we remove the line breaks in their
interpolations. In the longer message we still need a break inside the braces.

```py
assert t"aaaaaaaaa{
        expression}bbbbbbbbbbbb", t"cccccccccc{
                expression}dddddddddd"

assert t"aaaaaaaaa{expression}bbbbbbbbbbbb", t"cccccccccccccccc{
        expression}dddddddddddddddd"
```

```py {data-mdtest="snapshot"}
assert t"aaaaaaaaa{expression}bbbbbbbbbbbb", t"cccccccccc{expression}dddddddddd"

assert t"aaaaaaaaa{expression}bbbbbbbbbbbb", t"cccccccccccccccc{
    expression
}dddddddddddddddd"
```

In the first assertion only the message needs parentheses. When the condition itself is too
long, we break inside its interpolation if it already spans lines. Otherwise we parenthesize the
condition.

```py
assert t"aaaaaaaaa{expression}bbbbbbbbbbbb", t"cccccccccccccccc{expression}dddddddddddddddd"

assert t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
        expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", t"ccccccc{expression}dddddddddd"

assert t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", t"ccccccc{expression}dddddddddd"
```

```py {data-mdtest="snapshot"}
assert t"aaaaaaaaa{expression}bbbbbbbbbbbb", (
    t"cccccccccccccccc{expression}dddddddddddddddd"
)

assert t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", t"ccccccc{expression}dddddddddd"

assert (
    t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
), t"ccccccc{expression}dddddddddd"
```

Now both the condition and the message need to break. Each string can use its existing multiline
interpolation, or get its own parentheses if its interpolation started on one line.

```py
assert t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
        expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", t"ccccccccccccccccccccc {
                expression} dddddddddddddddddddddddddd"

assert t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", t"cccccccccccccccccccccccccccccccc {expression} ddddddddddddddddddddddddddddddddddddd"
```

```py {data-mdtest="snapshot"}
assert t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{
    expression
}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", t"ccccccccccccccccccccc {
    expression
} dddddddddddddddddddddddddd"

assert (
    t"aaaaaaaaaaaaaaaaaaaaaaaaaaa{expression}bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
), (
    t"cccccccccccccccccccccccccccccccc {expression} ddddddddddddddddddddddddddddddddddddd"
)
```

Both interpolations fit on one line by themselves. Only the shorter string also leaves room for
the surrounding `call(...)`.

```py
call(t"{
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
}")

call(t"{
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
}")
```

```py {data-mdtest="snapshot"}
call(t"{testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}")

call(
    t"{testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}"
)
```

A comment keeps the first call’s argument multiline. In the second call the triple-quoted string
has no line breaks to start with. We move it to its own line and leave it overlong.

```py
call(t"{  # comment
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
}")

call(t"""aaaaaaaaaaaaaaaa bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}""")
```

```py {data-mdtest="snapshot"}
call(
    t"{  # comment
        testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    }"
)

call(
    t"""aaaaaaaaaaaaaaaa bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}"""
)
```

We keep the opening quotes next to `call(` when the template is the only argument and the
triple-quoted string itself contains a line break. A newline inside an interpolation alone
doesn’t qualify.

```py
call(t"""aaaaaaaaaaaaaaaa bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
                }""")

call(t"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
                }""")
```

```py {data-mdtest="snapshot"}
call(
    t"""aaaaaaaaaaaaaaaa bbbbbbbbbb {
        testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    }"""
)

call(t"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee}""")
```

An existing line break after `call(` keeps the argument on its own line.

```py
call(t"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
                }""")

call(
    t"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
                }"""
)
```

```py {data-mdtest="snapshot"}
call(t"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {
    testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
}""")

call(
    t"""aaaaaaaaaaaaaaaa
     bbbbbbbbbb {
        testeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee  # comment
    }"""
)
```

The multiline literal belongs to the expression inside the braces. We break after `call(` and
indent the addition without changing the spaces before `more` inside the literal.

```py
call(t"{
    aaaaaa
    + '''test
    more'''
}")
```

```py {data-mdtest="snapshot"}
call(
    t"{
        aaaaaa
        + '''test
    more'''
    }"
)
```

## Indentation

The literal `hello` starts in column one. We [indent the
expression](https://github.com/astral-sh/ruff/discussions/9785#discussioncomment-8470590)
relative to the statement containing the template, one level deeper than `foo`.

```py
if indent0:
    if indent1:
        if indent2:
            foo = t"""hello world
hello {
          t"aaaaaaa {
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
            foo = t"""hello world
hello {
                t"aaaaaaa {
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
quotes around that string even when we switch all three templates to double quotes.

```py
_ = (
    t'This string should change its quotes to double quotes'
    t'This string uses double quotes in an expression {"it's a quote"}'
    t'This t-string does not use any quotes.'
)
```

```py {data-mdtest="snapshot"}
_ = (
    t"This string should change its quotes to double quotes"
    t"This string uses double quotes in an expression {"it's a quote"}"
    t"This t-string does not use any quotes."
)
```

## Expressions in long strings

Even when the string exceeds the line length, the power expression stays on one line without
spaces around `**` ([#14487](https://github.com/astral-sh/ruff/issues/14487)).

```py
t"aaaaaaaaaaaaaaaaaaaaaaaaaa {10**27} bbbbbbbbbbbbbbbbbbbbbbbbbb ccccccccccccccccccccccccc"
```

Joining adjacent literals keeps the entire first branch of the conditional even when the
template is too long for one line. The corresponding f-string used to lose that branch
([#14778](https://github.com/astral-sh/ruff/issues/14778)).

```py
t"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' 'a' if True else ""}"
t"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' 'a' if True else ""}"
```

```py {data-mdtest="snapshot"}
t"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' if True else ''}"
t"{'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' if True else ''}"
```

## Quote reuse

With double quotes around the template, we prefer single quotes for a plain string in the
interpolation.

```py
t"{'a'}"
```

Template strings can reuse the outer quotes. We can switch to double quotes without changing the
text of either debug expression.

```py
t'foo {10 + len("bar")=}'
t'''foo {10 + len("""bar""")=}'''
```

```py {data-mdtest="snapshot"}
t"foo {10 + len("bar")=}"
t"""foo {10 + len("""bar""")=}"""
```

## Nested strings

Regression test for [#13935](https://github.com/astral-sh/ruff/issues/13935).

```py
t'{1: hy "user"}'
t'{1:hy "user"}'
t'{1: abcd "{1}" }'
t'{1: abcd "{'aa'}" }'
t'{1=: "abcd {'aa'}}'
t'{x:a{z:hy "user"}} \'\'\''
```

```py {data-mdtest="snapshot"}
t'{1: hy "user"}'
t'{1:hy "user"}'
t'{1: abcd "{1}" }'
t'{1: abcd "{"aa"}" }'
t'{1=: "abcd {'aa'}}'
t"{x:a{z:hy \"user\"}} '''"
```

A nested template gets its own delimiter. An interpolation inside a format specifier still
belongs to the enclosing template.

```py
t'{t'{z=:hy "user"}'} \'\'\''


t'{1=: "abcd \'\'}'  # Don't change the outer quotes, or it results in a syntax error
t'{1=: abcd \'\'}'  # Changing the quotes here is fine because the inner quotes aren't the opposite quotes
t'{1=: abcd \"\"}'  # Changing the quotes here is fine because the inner quotes are escaped
t'{x=:hy "user"} \'\'\''
t'{x=:a{y:hy "user"}} \'\'\''
t'{x=:a{y:{z:hy "user"}}} \'\'\''
t'{x:a{y=:{z:hy "user"}}} \'\'\''
```

```py {data-mdtest="snapshot"}
t"{t'{z=:hy "user"}'} '''"


t'{1=: "abcd \'\'}'  # Don't change the outer quotes, or it results in a syntax error
t"{1=: abcd \'\'}"  # Changing the quotes here is fine because the inner quotes aren't the opposite quotes
t"{1=: abcd \"\"}"  # Changing the quotes here is fine because the inner quotes are escaped
t'{x=:hy "user"} \'\'\''
t'{x=:a{y:hy "user"}} \'\'\''
t'{x=:a{y:{z:hy "user"}}} \'\'\''
t'{x:a{y=:{z:hy "user"}}} \'\'\''
```

The quotes around `this` can’t close a triple-quoted template. In the last example the double
quotes occur inside a nested interpolation, where Python 3.14 allows us to reuse the outer
delimiter.

```py
t"""{1=: "this" is fine}"""
t'''{1=: "this" is fine}'''  # Change quotes to double quotes because they're preferred
t'{1=: {'ab"cd"'}}'  # It's okay if the quotes are in an expression part.
```

```py {data-mdtest="snapshot"}
t"""{1=: "this" is fine}"""
t"""{1=: "this" is fine}"""  # Change quotes to double quotes because they're preferred
t"{1=: {'ab"cd"'}}"  # It's okay if the quotes are in an expression part.
```

## Braces around expressions

The first character of the formatted expression matters. We need a space before a set or a
dictionary to avoid writing `{{`, which would mean a literal brace. A parenthesized set already
starts with `(` ([#15459](https://github.com/astral-sh/ruff/issues/15459)).

```py
print(t"{ {1, 2, 3} - {2} }")
print(t"{ {1: 2}.keys() }")
print(t"{({1, 2, 3}) - ({2})}")
print(t"{1, 2, {3} }")
print(t"{(1, 2, {3})}")
```

```py {data-mdtest="snapshot"}
print(t"{ {1, 2, 3} - {2} }")
print(t"{ {1: 2}.keys() }")
print(t"{({1, 2, 3}) - ({2})}")
print(t"{1, 2, {3}}")
print(t"{(1, 2, {3})}")
```

A one-element tuple gets parentheses, so its opening brace no longer needs a space. A pair of
values can stay unparenthesized on one line and still needs the space before the dictionary
([#15535](https://github.com/astral-sh/ruff/issues/15535)).

```py
print(t"{ {}, }")  # A single item tuple gets parenthesized
print(t"{ {}.values(), }")
print(t"{ {}, 1 }")  # A tuple with multiple elements doesn't get parenthesized
print(t"{  # Tuple with multiple elements that doesn't fit on a single line gets parenthesized
    {}, 1,
}")
```

```py {data-mdtest="snapshot"}
print(t"{({},)}")  # A single item tuple gets parenthesized
print(t"{({}.values(),)}")
print(t"{ {}, 1 }")  # A tuple with multiple elements doesn't get parenthesized
print(
    t"{  # Tuple with multiple elements that doesn't fit on a single line gets parenthesized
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
print(t"{ {}, 1, }")
```

```py {data-mdtest="snapshot"}
print(t"{ {}, 1 }")
```
