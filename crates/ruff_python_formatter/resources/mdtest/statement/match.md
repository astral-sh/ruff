# Match statements

## Comments on match statements

```py
# leading match comment
match foo:  # dangling match comment
    case "bar":
        pass
```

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

```py
# leading match comment
match (  # hello
    foo  # trailing expr comment
    ,  # another
):  # dangling match comment
    case "bar":
        pass
```

```snapshot
# leading match comment
match (  # hello
    foo,  # trailing expr comment  # another
):  # dangling match comment
    case "bar":
        pass
```

```py
match [  # comment
    first,
    second,
    third
]:  # another comment
    case ["a", "b", "c"]:
        pass
```

```snapshot
match [  # comment
    first,
    second,
    third,
]:  # another comment
    case ["a", "b", "c"]:
        pass
```

```py
match (  # comment
    "a b c"
).split():  # another comment
    case ["a", "b", "c"]:
        pass
```

```py
match (  # comment
    # let's go
    yield foo
):  # another comment
    case ["a", "b", "c"]:
        pass
```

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

```snapshot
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

```snapshot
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

```py
match pattern_comments:
    case (
    only_trailing  # trailing 1
    # trailing 2
# trailing 3
    ):
        pass
```

```snapshot
match pattern_comments:
    case (
        only_trailing  # trailing 1
        # trailing 2
        # trailing 3
    ):
        pass
```

```py
match pattern_comments:
    case (  # leading
    only_leading
    ):
        pass
```

```snapshot
match pattern_comments:
    case (  # leading
        only_leading
    ):
        pass
```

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

```snapshot
match pattern_comments:
    case (
        # leading
        leading_and_trailing  # trailing 1
        # trailing 2
        # trailing 3
    ):
        pass
```

```py
match pattern_comments:
    case (
    no_comments
    ):
        pass
```

```snapshot
match pattern_comments:
    case no_comments:
        pass
```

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

```snapshot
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

```snapshot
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

```py
match subject:
    case (
        pattern # 1
        as # 2
        name # 3
    ):
        pass
```

```snapshot
match subject:
    case (
        pattern  # 1
        as  # 2
        name  # 3
    ):
        pass
```

```py
match x:
    case (a as b) as c:
        pass
```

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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

A comment between `**` and the name belongs to the capture as a whole. A comment after the
name stays with the name.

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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```py
# Unparenthesized tuples
match x:
    case Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc), Doc(aaaaa, bbbbbbbbbb, ddddddddddddd):
        pass
```

```snapshot
# Unparenthesized tuples
match x:
    case Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc), Doc(
        aaaaa, bbbbbbbbbb, ddddddddddddd
    ):
        pass
```

## Guards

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

```snapshot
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

```snapshot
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

```snapshot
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
