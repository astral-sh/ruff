# Match statements

## Comments on match statements

```py
# leading match comment
match foo:  # dangling match comment
    case "bar":
        pass
```

The subject can have its own leading and trailing comments inside parentheses. The comment after
the colon stays outside them.

```py
# leading match comment
match (  # leading expr comment
    # another leading expr comment
    foo  # trailing expr comment
    # another trailing expr comment
):  # dangling match comment
    case "bar":
        pass
```

A comma makes the subject a one-element tuple. We move it next to `foo` and put both trailing
comments after it.

```py
# leading match comment
match (  # hello
    foo  # trailing expr comment
    ,  # another
):  # dangling match comment
    case "bar":
        pass
```

```py {data-mdtest="snapshot"}
# leading match comment
match (  # hello
    foo,  # trailing expr comment  # another
):  # dangling match comment
    case "bar":
        pass
```

When the subject is a list, we add a trailing comma after `third` and keep the comments on the
opening bracket and the colon separate.

```py
match [  # comment
    first,
    second,
    third
]:  # another comment
    case ["a", "b", "c"]:
        pass
```

```py {data-mdtest="snapshot"}
match [  # comment
    first,
    second,
    third,
]:  # another comment
    case ["a", "b", "c"]:
        pass
```

Here the comment is inside the parentheses around the string. The call to `.split()` stays
outside them, on the line with the colon.

```py
match (  # comment
    "a b c"
).split():  # another comment
    case ["a", "b", "c"]:
        pass
```

Here the subject is a `yield` expression. Its leading comments stay inside the parentheses,
separate from the comment after the colon.

```py
match (  # comment
    # let's go
    yield foo
):  # another comment
    case ["a", "b", "c"]:
        pass
```

A comment after the colon stays on the `match` header, even with a long subject or an extra
level of indentation.

```py
match aaaaaaaaahhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhh:  # comment
    case "sshhhhhhhh":
        pass


def foo():
    match inside_func:  # comment
        case "bar":
            pass
```

## Blank lines between cases

We remove the empty line before the first comment and limit each later gap to one blank line. We
don't insert a blank line before the final wildcard case.

```py
match newlines:

    # case 1 leading comment


    case "top level case comment with newlines":  # case dangling comment
        # pass leading comment
        pass
        # pass trailing comment


    # case 2 leading comment



    case "case comment with newlines" if foo == 2:  # second
        pass

    case "one", "newline" if (foo := 1):  # third
        pass


    case "two newlines":
        pass



    case "three newlines":
        pass
    case _:
        pass
```

```py {data-mdtest="snapshot"}
match newlines:
    # case 1 leading comment

    case "top level case comment with newlines":  # case dangling comment
        # pass leading comment
        pass
        # pass trailing comment

    # case 2 leading comment

    case "case comment with newlines" if foo == 2:  # second
        pass

    case "one", "newline" if foo := 1:  # third
        pass

    case "two newlines":
        pass

    case "three newlines":
        pass
    case _:
        pass
```

## Comments inside patterns

We wrap a long guard after `if`, keeping the comment beside the colon. A short assignment
expression can serve as the guard without any parentheses.

```py
match long_lines:
    case "this is a long line for if condition" if aaaaaaaaahhhhhhhh == 1 and bbbbbbaaaaaaaaaaa == 2:  # comment
        pass

    case "this is a long line for if condition with parentheses" if (aaaaaaaaahhhhhhhh == 1 and bbbbbbaaaaaaaaaaa == 2):  # comment
        pass

    case "named expressions aren't special" if foo := 1:
        pass

    case "named expressions aren't that special" if (foo := 1):
        pass

    case "but with already broken long lines" if (
        aaaaaaahhhhhhhhhhh == 1 and
        bbbbbbbbaaaaaahhhh == 2
    ):  # another comment
        pass

    case {
        "long_long_long_key": str(long_long_long_key)
    } if value := "long long long long long long long long long long long value":
        pass
```

```py {data-mdtest="snapshot"}
match long_lines:
    case "this is a long line for if condition" if (
        aaaaaaaaahhhhhhhh == 1 and bbbbbbaaaaaaaaaaa == 2
    ):  # comment
        pass

    case "this is a long line for if condition with parentheses" if (
        aaaaaaaaahhhhhhhh == 1 and bbbbbbaaaaaaaaaaa == 2
    ):  # comment
        pass

    case "named expressions aren't special" if foo := 1:
        pass

    case "named expressions aren't that special" if foo := 1:
        pass

    case "but with already broken long lines" if (
        aaaaaaahhhhhhhhhhh == 1 and bbbbbbbbaaaaaahhhh == 2
    ):  # another comment
        pass

    case {"long_long_long_key": str(long_long_long_key)} if (
        value := "long long long long long long long long long long long value"
    ):
        pass
```

We indent all three trailing comments with the capture pattern, including the last one that
started in the first column.

```py
match pattern_comments:
    case (
    only_trailing  # trailing 1
    # trailing 2
# trailing 3
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_comments:
    case (
        only_trailing  # trailing 1
        # trailing 2
        # trailing 3
    ):
        pass
```

A comment on the opening parenthesis is enough to keep the capture pattern on a separate line.

```py
match pattern_comments:
    case (  # leading
    only_leading
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_comments:
    case (  # leading
        only_leading
    ):
        pass
```

With comments on both sides of the capture, we align the leading comment and the two lines below
the pattern with its indentation.

```py
match pattern_comments:
    case (
    # leading
    leading_and_trailing  # trailing 1
    # trailing 2
# trailing 3
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_comments:
    case (
        # leading
        leading_and_trailing  # trailing 1
        # trailing 2
        # trailing 3
    ):
        pass
```

Without comments we can remove the parentheses and put the capture directly after `case`.

```py
match pattern_comments:
    case (
    no_comments
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_comments:
    case no_comments:
        pass
```

The pattern, `as` and the capture name each have their own trailing comment. The comments
between them keep all three on separate lines.

```py
match pattern_comments:
    case (
        # 1
        pattern  # 2
        # 3
        as  # 4
        # 5
        name  # 6
        # 7
    ):
        pass
```

Here comments separate the pattern from `as` and `as` from the capture name. We preserve their
order when fixing the indentation.

```py
match pattern_comments:
    case (
        pattern
        # 1
		as # 2
        # 3
		name #4
        # 5
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_comments:
    case (
        pattern
        # 1
        as  # 2
        # 3
        name  # 4
        # 5
    ):
        pass
```

Here the input uses tabs before `as` and the capture name. We align them with the pattern and
the surrounding comments.

```py
match pattern_comments:
    case (
        pattern
        # 1
		as
        # 2
		name
        # 3
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_comments:
    case (
        pattern
        # 1
        as
        # 2
        name
        # 3
    ):
        pass
```

When each part has just a trailing comment, we add a second space before each `#` and keep the
three lines separate.

```py
match subject:
    case (
        pattern # 1
        as # 2
        name # 3
    ):
        pass
```

```py {data-mdtest="snapshot"}
match subject:
    case (
        pattern  # 1
        as  # 2
        name  # 3
    ):
        pass
```

The parentheses around `a as b` are required to use that pattern on the left of a second `as`.

```py
match x:
    case (a as b) as c:
        pass
```

The singleton patterns `None`, `True` and `False` can stand alone. We keep parentheses when
they're needed to enclose comments.

```py
match pattern_singleton:
    case (
        # leading 1
        # leading 2
        None  # trailing
        # trailing own 1
        # trailing own 2
    ):
        pass
    case (
        True  # trailing
    ):
        pass
    case False:
        pass
```

A trailing comma can force an open sequence pattern to expand in parentheses. Square brackets
already delimit the sequence, so an extra pair of parentheses is redundant.

```py
match foo:
    case "a", "b":
        pass
    case "a", "b",:
        pass
    case ("a", "b"):
        pass
    case ["a", "b"]:
        pass
    case (["a", "b"]):
        pass
```

```py {data-mdtest="snapshot"}
match foo:
    case "a", "b":
        pass
    case (
        "a",
        "b",
    ):
        pass
    case ("a", "b"):
        pass
    case ["a", "b"]:
        pass
    case ["a", "b"]:
        pass
```

We align the comments on their own lines with the sequence elements. The comments after `[` and
the first comma stay on those lines.

```py
match foo:
    case [  # leading
# leading
    # leading
        # leading
        "a",  # trailing
# trailing
    # trailing
        # trailing
        "b",
    ]:
        pass
```

```py {data-mdtest="snapshot"}
match foo:
    case [  # leading
        # leading
        # leading
        # leading
        "a",  # trailing
        # trailing
        # trailing
        # trailing
        "b",
    ]:
        pass
```

We remove even two pairs of parentheses around a literal pattern. A comment inside the
parentheses keeps them in place whether it comes before or after the literal.

```py
match foo:
    case 1:
        y = 0
    case (1):
        y = 1
    case (("a")):
        y = 1
    case (  # comment
        1
    ):
        y = 1
    case (
        # comment
        1
    ):
        y = 1
    case (
        1  # comment
    ):
        y = 1
    case (
        1
        # comment
    ):
        y = 1
```

```py {data-mdtest="snapshot"}
match foo:
    case 1:
        y = 0
    case 1:
        y = 1
    case "a":
        y = 1
    case (  # comment
        1
    ):
        y = 1
    case (
        # comment
        1
    ):
        y = 1
    case (
        1  # comment
    ):
        y = 1
    case (
        1
        # comment
    ):
        y = 1
```

A comment after the star separates it from the capture name or wildcard. We expand the sequence
and leave the comment beside the star, even when the starred pattern comes first.

```py
match foo:
    case [1, 2, *rest]:
        pass
    case [1, 2, *_]:
        pass
    case [*rest, 1, 2]:
        pass
    case [*_, 1, 2]:
        pass
    case [
        1,
        2,
        *rest,
    ]:
        pass
    case [1, 2, * # comment
        rest]:
        pass
    case [1, 2, * # comment
        _]:
        pass
    case [* # comment
        rest, 1, 2]:
        pass
    case [* # comment
        _, 1, 2]:
        pass
    case [* # end of line
        # own line
        _, 1, 2]:
        pass
    case [* # end of line
        # own line
        _, 1, 2]:
        pass
```

```py {data-mdtest="snapshot"}
match foo:
    case [1, 2, *rest]:
        pass
    case [1, 2, *_]:
        pass
    case [*rest, 1, 2]:
        pass
    case [*_, 1, 2]:
        pass
    case [
        1,
        2,
        *rest,
    ]:
        pass
    case [
        1,
        2,
        *  # comment
        rest,
    ]:
        pass
    case [
        1,
        2,
        *  # comment
        _,
    ]:
        pass
    case [
        *  # comment
        rest,
        1,
        2,
    ]:
        pass
    case [
        *  # comment
        _,
        1,
        2,
    ]:
        pass
    case [
        *  # end of line
        # own line
        _,
        1,
        2,
    ]:
        pass
    case [
        *  # end of line
        # own line
        _,
        1,
        2,
    ]:
        pass
```

## Grouping and sequence patterns

We drop grouping parentheses around a literal used as the whole pattern. Inside a sequence we
keep explicit parentheses around individual patterns, including any comments they enclose.

```py
match foo:
    case (1):
        pass
    case ((1)):
        pass
    case [(1), 2]:
        pass
    case [(  # comment
        1
      ), 2]:
        pass
    case [  # outer
        (  # inner
        1
      ), 2]:
        pass
    case [
		( # outer
			[ # inner
				1,
			]
		)
	]:
        pass
    case [ # outer
		( # inner outer
			[ # inner
				1,
			]
		)
	]:
        pass
    case [ # outer
        # own line
		( # inner outer
			[ # inner
				1,
			]
		)
	]:
        pass
    case [(*rest), (a as b)]:
        pass
```

```py {data-mdtest="snapshot"}
match foo:
    case 1:
        pass
    case 1:
        pass
    case [(1), 2]:
        pass
    case [
        (  # comment
            1
        ),
        2,
    ]:
        pass
    case [  # outer
        (  # inner
            1
        ),
        2,
    ]:
        pass
    case [
        (  # outer
            [  # inner
                1,
            ]
        )
    ]:
        pass
    case [  # outer
        (  # inner outer
            [  # inner
                1,
            ]
        )
    ]:
        pass
    case [  # outer
        (
            # own line
            # inner outer
            [  # inner
                1,
            ]
        )
    ]:
        pass
    case [(*rest), (a as b)]:
        pass
```

## Rest patterns in mappings

We keep `**rest` together and move a comment between `**` and `rest` above the capture. A
trailing comment stays after the name.

The comma after `(x)` matters on the second pass. The comment `# mid` now follows that comma, so
it stays above `**rest`. Moving it inside the parentheses around `x` would change the result on
the second pass ([#31754](https://github.com/astral-sh/ruff/pull/31754)).

```py
match foo:
    case {"a": 1, "b": 2}:
        pass

    case {
        # own line
        "a": 1,  # end-of-line
        # own line
        "b": 2,
    }:
        pass

    case {  # open
        1  # key
        :  # colon
            value  # value
    }:
        pass

    case {**d}:
        pass

    case {**rest,} as whole:
        pass

    case {
        **rest# trailing
    } as whole:
        pass

    case {1: (x), **  # keep with rest
          rest}:
        pass

    case {
        1: (x),  # v
        **  # mid
        rest
    }:
        pass

    case {
        1: (
            x
            # inside the pattern
        ),
        # before the capture
        **rest,
    }:
        pass

    case {
        **  # middle with single item
        b
    }:
        pass

    case {
        # before
        **  # between
        b,
    }:
        pass

    case {
        1: x,
        # foo
        ** # bop
        # before
        b, # boo
        # baz
    }:
        pass

    case {
        1: x
        # foo
        ,
        **
        b,
    }:
        pass
```

```py {data-mdtest="snapshot"}
match foo:
    case {"a": 1, "b": 2}:
        pass

    case {
        # own line
        "a": 1,  # end-of-line
        # own line
        "b": 2,
    }:
        pass

    case {  # open
        1: value  # key  # colon  # value
    }:
        pass

    case {**d}:
        pass

    case (
        {
            **rest,
        } as whole
    ):
        pass

    case {
        **rest  # trailing
    } as whole:
        pass

    case {
        1: (x),
        # keep with rest
        **rest,
    }:
        pass

    case {
        1: (
            x  # v
        ),
        # mid
        **rest,
    }:
        pass

    case {
        1: (
            x
            # inside the pattern
        ),
        # before the capture
        **rest,
    }:
        pass

    case {
        # middle with single item
        **b
    }:
        pass

    case {
        # before
        # between
        **b,
    }:
        pass

    case {
        1: x,
        # foo
        # bop
        # before
        **b,  # boo
        # baz
    }:
        pass

    case {
        1: x,
        # foo
        **b,
    }:
        pass
```

## Comments inside class patterns

A comment between `Point2D` and its argument list needs parentheses around the whole pattern.
Inside `A`, we move the comments on either side of `=` above the keyword pattern to keep `b=2`
together.

```py
match pattern_match_class:
    case Point2D(
            # own line
            ):
        pass

    case (
        Point2D
        # own line
        ()
    ):
        pass

    case Point2D(  # end of line line
            ):
        pass

    case Point2D(  # end of line
        0, 0
    ):
        pass

    case Point2D(0, 0):
        pass

    case Point2D(
        (  # end of line
        # own line
        0
        ), 0):
        pass

    case Point3D(x=0, y=0, z=000000000000000000000000000000000000000000000000000000000000000000000000000000000):
        pass

    case Bar(0, a=None, b="hello"):
        pass

    case FooBar(# leading
# leading
    # leading
        # leading
            0 # trailing
# trailing
    # trailing
        # trailing
            ):
        pass

    case A(
        b # b
        = # c
        2 # d
        # e
    ):
        pass

    case A(
        # a
        b # b
        = # c
        2 # d
        # e
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_match_class:
    case Point2D(
        # own line
    ):
        pass

    case (
        Point2D
        # own line
        ()
    ):
        pass

    case Point2D(  # end of line line
    ):
        pass

    case Point2D(  # end of line
        0, 0
    ):
        pass

    case Point2D(0, 0):
        pass

    case Point2D(
        (  # end of line
            # own line
            0
        ),
        0,
    ):
        pass

    case Point3D(
        x=0,
        y=0,
        z=000000000000000000000000000000000000000000000000000000000000000000000000000000000,
    ):
        pass

    case Bar(0, a=None, b="hello"):
        pass

    case FooBar(  # leading
        # leading
        # leading
        # leading
        0  # trailing
        # trailing
        # trailing
        # trailing
    ):
        pass

    case A(
        # b
        # c
        b=2  # d
        # e
    ):
        pass

    case A(
        # a
        # b
        # c
        b=2  # d
        # e
    ):
        pass
```

## OR patterns

A comment after `|` moves to the preceding alternative. Comments on their own lines stay between
alternatives, and the next line starts with `|`.

```py
match pattern_match_or:
    case ( # leading 1
          a # trailing 1
          # own line 1
          | # trailing 2
          # own line 2
          b # trailing 3
          # own line 3
          | # trailing 4
          # own line 4
          c # trailing 5
            ):
        pass

    case (
        (a)
        | # trailing
        ( b )
    ):
        pass

    case (a|b|c):
        pass

    case foo | bar | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaahhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhh:
        pass

    case ( # end of line
          a | b
    # own line
    ):
        pass
```

```py {data-mdtest="snapshot"}
match pattern_match_or:
    case (  # leading 1
        a  # trailing 1  # trailing 2
        # own line 1
        # own line 2
        | b  # trailing 3  # trailing 4
        # own line 3
        # own line 4
        | c  # trailing 5
    ):
        pass

    case (
        a  # trailing
    ) | (b):
        pass

    case a | b | c:
        pass

    case (
        foo
        | bar
        | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaahhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhh
    ):
        pass

    case (  # end of line
        a | b
        # own line
    ):
        pass
```

## Single-element tuples

The comma makes `(a,)` a sequence pattern. We add the parentheses around `a,` without expanding
it. After two items, the optional trailing comma forces a break.

```py
match pattern:
    case (a,):
        pass

    case (a, b):
        pass

    case (a, b,):
        pass

    case a,:
        pass

    case a, b:
        pass

    case a, b,:
        pass

    case (a,  # comment
        ):
        pass

    case (a, b  # comment
            ):
        pass

    case (a, b,  # comment
            ):
        pass

    case (  # comment
        a,
    ):
        pass

    case (  # comment
        a, b
    ):
        pass

    case (  # comment
        a, b,
    ):
        pass

    case (
        # comment
        a,):
        pass

    case (
        # comment
        a, b):
        pass

    case (
        # comment
        a, b,):
        pass
```

```py {data-mdtest="snapshot"}
match pattern:
    case (a,):
        pass

    case (a, b):
        pass

    case (
        a,
        b,
    ):
        pass

    case (a,):
        pass

    case a, b:
        pass

    case (
        a,
        b,
    ):
        pass

    case (
        a,  # comment
    ):
        pass

    case (
        a,
        b,  # comment
    ):
        pass

    case (
        a,
        b,  # comment
    ):
        pass

    case (  # comment
        a,
    ):
        pass

    case (  # comment
        a,
        b,
    ):
        pass

    case (  # comment
        a,
        b,
    ):
        pass

    case (
        # comment
        a,
    ):
        pass

    case (
        # comment
        a,
        b,
    ):
        pass

    case (
        # comment
        a,
        b,
    ):
        pass
```

## Tuple subjects

The commas already mark the tuple subject and the two-item sequence patterns. We can omit
parentheses on both sides of the match.

```py
match n % 3, n % 5:
    case 0, 0:
        # n is divisible by both 3 and 5
        print("FizzBuzz")
    case 0, _:
        # n is divisible by 3, but not 5
        print("Fizz")
    case _, 0:
        # n is divisible by 5, but not 3
        print("Buzz")
    case _:
        print(n)
```

We can split inside the final class pattern without wrapping the whole sequence in parentheses.

```py
# Unparenthesized tuples
match x:
    case Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc), Doc(aaaaa, bbbbbbbbbb, ddddddddddddd):
        pass
```

```py {data-mdtest="snapshot"}
# Unparenthesized tuples
match x:
    case Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc), Doc(
        aaaaa, bbbbbbbbbb, ddddddddddddd
    ):
        pass
```

## Guards

A comment after the opening parenthesis leaves room for both comparisons on the next line.
Moving a long comment beside the second comparison forces a break before `and`.

```py
match guard_comments:
    case "abcd" if (  # trailing open parentheses comment
        aaaaaaaaahhhhhhhh == 1 and bbbbbbaaaaaaaaaaa == 2
    ):
        pass

    case "bcdef" if (
        aaaaaaaaahhhhhhhh == 1 and bbbbbbaaaaaaaaaaa == 2 # trailing end of line comment
    ):  # comment
        pass

    case "efgh" if (
        # leading own line comment
        aaaaaahhhhhh == 1
    ):
        pass

    case "hijk" if (
        aaaaaaaaa == 1
        # trailing own line comment
    ):
        pass
```

```py {data-mdtest="snapshot"}
match guard_comments:
    case "abcd" if (  # trailing open parentheses comment
        aaaaaaaaahhhhhhhh == 1 and bbbbbbaaaaaaaaaaa == 2
    ):
        pass

    case "bcdef" if (
        aaaaaaaaahhhhhhhh == 1
        and bbbbbbaaaaaaaaaaa == 2  # trailing end of line comment
    ):  # comment
        pass

    case "efgh" if (
        # leading own line comment
        aaaaaahhhhhh == 1
    ):
        pass

    case "hijk" if (
        aaaaaaaaa == 1
        # trailing own line comment
    ):
        pass
```

## Aliases in long patterns

We try breaking inside `Class(...)` before wrapping the whole pattern. That usually leaves room
for `as capture` next to the closing parenthesis. The last capture name is too long even there.

```py
# regression tests from https://github.com/astral-sh/ruff/issues/17796
match class_pattern:
    case Class(xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx) as capture:
        pass
    case Class(
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ) as capture:
        pass
    case Class(
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ) as capture:
        pass
    case Class(
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ) as really_really_really_really_really_really_really_really_really_really_really_really_long_capture:
        pass
```

```py {data-mdtest="snapshot"}
# regression tests from https://github.com/astral-sh/ruff/issues/17796
match class_pattern:
    case Class(xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx) as capture:
        pass
    case Class(
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ) as capture:
        pass
    case Class(
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ) as capture:
        pass
    case (
        Class(
            xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
        ) as really_really_really_really_really_really_really_really_really_really_really_really_long_capture
    ):
        pass
```

A sequence pattern has square brackets we can break inside. We keep `as capture` beside `]`
without adding parentheses.

```py
match sequence_pattern_brackets:
    case [xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx] as capture:
        pass
    case [
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ] as capture:
        pass
    case [
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ] as capture:
        pass
```

In a class pattern, comments can belong to the arguments, the `as` pattern or the `case` header.
The capture name follows the closing parenthesis of the class pattern.

```py
match class_pattern:
    # 1
    case Class(xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx) as capture:  # 2
        # 3
        pass # 4
    # 5
    case Class( # 6
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx # 7
    ) as capture: # 8
        pass
    case Class( # 9
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx # 10
    ) as capture: # 11
        pass
    case Class( # 12
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx # 13
    ) as really_really_really_really_really_really_really_really_really_really_really_really_long_capture: # 14
        pass
    case Class( # 0
            # 1
            xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx # 2
            # 3
    ) as capture:
        pass
```

```py {data-mdtest="snapshot"}
match class_pattern:
    # 1
    case Class(
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    ) as capture:  # 2
        # 3
        pass  # 4
    # 5
    case Class(  # 6
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx  # 7
    ) as capture:  # 8
        pass
    case Class(  # 9
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx  # 10
    ) as capture:  # 11
        pass
    case (
        Class(  # 12
            xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx  # 13
        ) as really_really_really_really_really_really_really_really_really_really_really_really_long_capture
    ):  # 14
        pass
    case Class(  # 0
        # 1
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx  # 2
        # 3
    ) as capture:
        pass
```
