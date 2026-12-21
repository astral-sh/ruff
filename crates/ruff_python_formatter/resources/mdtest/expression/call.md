# Function calls

## Arguments and comments

We insert a second blank line after the definition of `f`. The calls below it stay on one line,
including the one that mixes positional and keyword arguments.

```py
from unittest.mock import MagicMock


def f(*args, **kwargs):
    pass

this_is_a_very_long_argument_asökdhflakjslaslhfdlaffahflahsöfdhasägporejfäalkdsjäfalisjäfdlkasjd = 1
session = MagicMock()
models = MagicMock()

f()

f(1)

f(x=2)

f(1, x=2)
```

```py {data-mdtest="snapshot"}
from unittest.mock import MagicMock


def f(*args, **kwargs):
    pass


this_is_a_very_long_argument_asökdhflakjslaslhfdlaffahflahsöfdhasägporejfäalkdsjäfalisjäfdlkasjd = 1
session = MagicMock()
models = MagicMock()

f()

f(1)

f(x=2)

f(1, x=2)
```

A single long name can force a break whether it's the argument itself or the name of a keyword
argument.

```py
f(
    this_is_a_very_long_argument_asökdhflakjslaslhfdlaffahflahsöfdhasägporejfäalkdsjäfalisjäfdlkasjd
)
f(
    this_is_a_very_long_keyword_argument_asökdhflakjslaslhfdlaffahflahsöfdhasägporejfäalkdsjäfalisjäfdlkasjd=1
)
```

The trailing comma keeps the short call expanded. In the longer call we can break inside the
parentheses around the subtraction. The string addition needs a break before `+`.

```py
f(
    1,
    mixed_very_long_arguments=1,
)

f(
    this_is_a_very_long_argument_asökdhflakjslaslhfdlaffahflahsöfdhasägporejfäalkdsjäfalisjäfdlkasjd,
    these_arguments_have_values_that_need_to_break_because_they_are_too_long1=(100000 - 100000000000),
    these_arguments_have_values_that_need_to_break_because_they_are_too_long2="akshfdlakjsdfad" + "asdfasdfa",
    these_arguments_have_values_that_need_to_break_because_they_are_too_long3=session,
)
```

```py {data-mdtest="snapshot"}
f(
    1,
    mixed_very_long_arguments=1,
)

f(
    this_is_a_very_long_argument_asökdhflakjslaslhfdlaffahflahsöfdhasägporejfäalkdsjäfalisjäfdlkasjd,
    these_arguments_have_values_that_need_to_break_because_they_are_too_long1=(
        100000 - 100000000000
    ),
    these_arguments_have_values_that_need_to_break_because_they_are_too_long2="akshfdlakjsdfad"
    + "asdfasdfa",
    these_arguments_have_values_that_need_to_break_because_they_are_too_long3=session,
)
```

A comment inside an empty argument list keeps the call expanded. Short keyword arguments without
a trailing comma can all move up to the first line.

```py
f(
    # dangling comment
)


f(
    only=1, short=1, arguments=1
)
```

```py {data-mdtest="snapshot"}
f(
    # dangling comment
)


f(only=1, short=1, arguments=1)
```

Even the first call's long keyword name fits beside the positional argument. The second call
needs one line per keyword and a trailing comma.

```py
f(
    hey_this_is_a_long_call, it_has_funny_attributes_that_breaks_into_three_lines=1
)

f(
    hey_this_is_a_very_long_call=1, it_has_funny_attributes_asdf_asdf=1, too_long_for_the_line=1, really=True
)
```

```py {data-mdtest="snapshot"}
f(hey_this_is_a_long_call, it_has_funny_attributes_that_breaks_into_three_lines=1)

f(
    hey_this_is_a_very_long_call=1,
    it_has_funny_attributes_asdf_asdf=1,
    too_long_for_the_line=1,
    really=True,
)
```

In stable mode the first call in this
[chain](https://black.readthedocs.io/en/stable/the_black_code_style/current_style.html#call-chains)
stays on the line with `session`. In preview we break before `.query` too.

```py
result = (
    session.query(models.Customer.id)
    .filter(
        models.Customer.account_id == 10000,
        models.Customer.email == "user@example.org",
    )
    .order_by(models.Customer.id.asc())
    .all()
)
```

```py {data-mdtest="snapshot"}
# --- preview
result = (
    session
    .query(models.Customer.id)
    .filter(
        models.Customer.account_id == 10000,
        models.Customer.email == "user@example.org",
    )
    .order_by(models.Customer.id.asc())
    .all()
)
```

All seven arguments fit on one line with `f(` and the closing parenthesis. Without a trailing
comma, we collapse the call in both modes.

```py
f(
    "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa"
)
```

```py {data-mdtest="snapshot"}
f("aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa")
```

A comment between `**` and `dict()` moves above the unpacking, whether it starts on the same
line as `**` or the next one.

```py
f(
    session,
    b=1,
    ** # oddly placed end-of-line comment
    dict()
)
f(
    session,
    b=1,
    **
    # oddly placed own line comment
    dict()
)
```

```py {data-mdtest="snapshot"}
f(
    session,
    b=1,
    # oddly placed end-of-line comment
    **dict(),
)
f(
    session,
    b=1,
    # oddly placed own line comment
    **dict(),
)
```

With parentheses around `dict()`, the comment can stay inside them. We put the opening
parenthesis directly after `**`.

```py
f(
    session,
    b=1,
    **(# oddly placed own line comment
    dict()
    )
)
f(
    session,
    b=1,
    **(
        # oddly placed own line comment
    dict()
    )
)
```

```py {data-mdtest="snapshot"}
f(
    session,
    b=1,
    **(  # oddly placed own line comment
        dict()
    ),
)
f(
    session,
    b=1,
    **(
        # oddly placed own line comment
        dict()
    ),
)
```

In this [example from Django](https://github.com/django/django/blob/7eeadc82c2f7d7a778e3bb43c34d642e6275dacf/django/contrib/admin/checks.py#L674-L681),
the inner call is long enough to force `f(` onto its own line. Adding a comma after the only
argument would force that layout even if the name were shortened.

```py
f(
    a.very_long_function_function_that_is_so_long_that_it_expands_the_parent_but_its_only_a_single_argument()
)
```

An empty argument list can still span several lines when it contains comments. There's no
argument to put a comma after.

```py
f( # abc
)

f( # abc
    # abc
)
```

```py {data-mdtest="snapshot"}
f(  # abc
)

f(  # abc
    # abc
)
```

A comment immediately after the opening parenthesis stays on that line. A comment on its own
line inside an empty call stays indented.

```py
f(
    # abc
)

f ( # abc
    1
)
```

```py {data-mdtest="snapshot"}
f(
    # abc
)

f(  # abc
    1
)
```

A comment on its own line can come before or after the sole argument. Neither position requires
a trailing comma.

```py
f (
    # abc
    1
)

f (
    1
    # abc
)
```

```py {data-mdtest="snapshot"}
f(
    # abc
    1
)

f(
    1
    # abc
)
```

The argument to `timedelta` starts below the comment on the opening parenthesis. The call to
`func` fits on one line. In preview the generator shares the parentheses of the call.

```py
threshold_date = datetime.datetime.now() - datetime.timedelta(  # comment
    days=threshold_days_threshold_days
)

func(
    (x for x in y)
)
```

```py {data-mdtest="snapshot"}
# --- stable
threshold_date = datetime.datetime.now() - datetime.timedelta(  # comment
    days=threshold_days_threshold_days
)

func((x for x in y))

# --- preview
threshold_date = datetime.datetime.now() - datetime.timedelta(  # comment
    days=threshold_days_threshold_days
)

func(x for x in y)
```

A comment on the call's opening parenthesis leaves the generator on one line. A comment on the
generator's own opening parenthesis pushes the element and `for` clause down together.

```py
func(  # outer comment
    (x for x in y)
)

func(
    ( # inner comment
        x for x in y
    )
)
```

```py {data-mdtest="snapshot"}
# --- stable
func(  # outer comment
    (x for x in y)
)

func(
    (  # inner comment
        x for x in y
    )
)

# --- preview
func(  # outer comment
    x for x in y
)

func(  # inner comment
    x for x in y
)
```

When the inner comment occupies its own line, stable puts the element and `for` clause on
separate lines. Preview keeps them together below the comment.

```py
func(
    (
        # inner comment
        x for x in y
    )
)
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    (
        # inner comment
        x
        for x in y
    )
)

# --- preview
func(
    # inner comment
    x for x in y
)
```

The call and the parenthesized argument each have a comment on their opening parenthesis. We
keep the two comments at different indentation levels.

```py
func(  # outer comment
    (  # inner comment
        1
    )
)
```

A sole generator expression can usually share the call's parentheses. Here the inner pair
carries its own comment.

```py
func(
    # outer comment
    ( # inner comment
        x for x in y
    )
)
```

```py {data-mdtest="snapshot"}
func(
    # outer comment
    (  # inner comment
        x for x in y
    )
)
```

The comment belongs to the opening parenthesis around the empty list. We keep it outside the
square brackets.

```py
func(
    ( # inner comment
        []
    )
)
```

```py {data-mdtest="snapshot"}
func(
    (  # inner comment
        []
    )
)
```

The outer comment precedes the parenthesized argument. We move it inside the parentheses and
keep it above the inner comment.

```py
func(
    # outer comment
    ( # inner comment
        []
    )
)
```

```py {data-mdtest="snapshot"}
func(
    (
        # outer comment
        # inner comment
        []
    )
)
```

A comment between the function name and `()` keeps them on separate lines. The attribute follows
`()` directly, even when the name has leading or trailing comments of its own.

```py
aaa = (
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    # awkward comment
    ()
    .bbbbbbbbbbbbbbbb
)

aaa = (
    # bar
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    # awkward comment
    ()
    .bbbbbbbbbbbbbbbb
)


aaa = (
    # bar
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb # baz
    # awkward comment
    ()
    .bbbbbbbbbbbbbbbb
)
```

```py {data-mdtest="snapshot"}
aaa = (
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    # awkward comment
    ().bbbbbbbbbbbbbbbb
)

aaa = (
    # bar
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    # awkward comment
    ().bbbbbbbbbbbbbbbb
)


aaa = (
    # bar
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  # baz
    # awkward comment
    ().bbbbbbbbbbbbbbbb
)
```

When the comment is inside the parentheses around the name, we keep that pair and drop the one
around the whole expression. Whether the comment follows the name or sits on its own line, the
call and attribute follow `)` directly.

```py
aaa = (
    (foo # awkward comment
        )
    ()
    .bbbbbbbbbbbbbbbb
)

aaa = (
    (
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
        # awkward comment
    )
    ()
    .bbbbbbbbbbbbbbbb
)
```

```py {data-mdtest="snapshot"}
aaa = (
    foo  # awkward comment
)().bbbbbbbbbbbbbbbb

aaa = (
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    # awkward comment
)().bbbbbbbbbbbbbbbb
```

A comment on either side of the equals sign moves above the entire keyword argument, keeping
`x=1` together.

```py
f(x= # comment
  1)

f(x # comment
 =
  1)
```

```py {data-mdtest="snapshot"}
f(
    # comment
    x=1
)

f(
    # comment
    x=1
)
```

The comment after `x=` moves above the argument unless the value has its own parentheses to hold
the comment.

```py
f(x=
  # comment
  1)

f(x=(# comment
  1
))
```

```py {data-mdtest="snapshot"}
f(
    # comment
    x=1
)

f(
    x=(  # comment
        1
    )
)
```

A comment on its own line inside the value's parentheses stays indented with the value.

```py
f(x=(
  # comment
  1
))

args = [2]
args2 = [3]
kwargs = {"4": 5}
```

```py {data-mdtest="snapshot"}
f(
    x=(
        # comment
        1
    )
)

args = [2]
args2 = [3]
kwargs = {"4": 5}
```

Regression test for [#6498](https://github.com/astral-sh/ruff/issues/6498).

```py
f(a=1, *args, **kwargs)
f(*args, a=1, **kwargs)
f(*args, a=1, *args2, **kwargs)
```

We move `# b` and `# f` above the starred arguments. There's no comma after `args2`, so `**` is
exponentiation here. The comment after it stays in place.

```py
f(  # a
    *  # b
    args
    # c
    ,  # d
    a=1,
    # e
    *  # f
    args2
    # g
    **  # h
    kwargs,
)
```

```py {data-mdtest="snapshot"}
f(  # a
    # b
    *args,  # d
    # c
    a=1,
    # e
    # f
    *args2
    # g
    **  # h
    kwargs,
)
```

## A parenthesized receiver

Regression test for [#7370](https://github.com/astral-sh/ruff/issues/7370).

```py
result = (
    f(111111111111111111111111111111111111111111111111111111111111111111111111111111111)
    + 1
)()
```

Here the object being called is a parenthesized subscript. We keep that pair as the call
continues into a longer chain.

```py
result = (object[complicate_caller])("argument").a["b"].test(argument)
```
