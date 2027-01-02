# Binary expressions

## Comments around operators

A comment after `+` prevents us from putting `+ b` on one line. A comment introducing `b` stays
below the comment on the operator.

```py
(aaaaaaaa
    + # trailing operator comment
    b # trailing right comment
)
```

```py {data-mdtest="snapshot"}
(
    aaaaaaaa
    +  # trailing operator comment
    b  # trailing right comment
)
```

With a comment on the left operand too, we put the operator on a new line and keep its own
comment beside it.

```py
(aaaaaaaa # trailing left comment
    +  # trailing operator comment
    # leading right comment
    b
)
```

```py {data-mdtest="snapshot"}
(
    aaaaaaaa  # trailing left comment
    +  # trailing operator comment
    # leading right comment
    b
)
```

In a longer chain, the comments after `b` stay between that operand and the next `+`. Each
operator keeps its own end-of-line comment.

```py
(
    # leading left most comment
    aaaaaaaa
    +  # trailing operator comment
    # leading b comment
    b # trailing b comment
    # trailing b ownline comment
    +  # trailing second operator comment
    # leading c comment
    c # trailing c comment
    # trailing own line comment
 )
```

```py {data-mdtest="snapshot"}
(
    # leading left most comment
    aaaaaaaa
    +  # trailing operator comment
    # leading b comment
    b  # trailing b comment
    # trailing b ownline comment
    +  # trailing second operator comment
    # leading c comment
    c  # trailing c comment
    # trailing own line comment
)
```

Like Black, we first try to split the call, collection or comprehension on the right. That
lets us keep `+` on the first line without wrapping the sum.

```py
aaaaaaaaaaaaaa + caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaal(argument1, argument2, argument3)
aaaaaaaaaaaaaa + [bbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccc, dddddddddddddddd, eeeeeee]
aaaaaaaaaaaaaa + (bbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccc, dddddddddddddddd, eeeeeee)
aaaaaaaaaaaaaa + { key1:bbbbbbbbbbbbbbbbbbbbbb, key2: ccccccccccccccccccccc, key3: dddddddddddddddd, key4: eeeeeee }
aaaaaaaaaaaaaa + { bbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccc, dddddddddddddddd, eeeeeee }
aaaaaaaaaaaaaa + [a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ]
aaaaaaaaaaaaaa + (a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb )
aaaaaaaaaaaaaa + {a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb}
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaa + caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaal(
    argument1, argument2, argument3
)
aaaaaaaaaaaaaa + [
    bbbbbbbbbbbbbbbbbbbbbb,
    ccccccccccccccccccccc,
    dddddddddddddddd,
    eeeeeee,
]
aaaaaaaaaaaaaa + (
    bbbbbbbbbbbbbbbbbbbbbb,
    ccccccccccccccccccccc,
    dddddddddddddddd,
    eeeeeee,
)
aaaaaaaaaaaaaa + {
    key1: bbbbbbbbbbbbbbbbbbbbbb,
    key2: ccccccccccccccccccccc,
    key3: dddddddddddddddd,
    key4: eeeeeee,
}
aaaaaaaaaaaaaa + {
    bbbbbbbbbbbbbbbbbbbbbb,
    ccccccccccccccccccccc,
    dddddddddddddddd,
    eeeeeee,
}
aaaaaaaaaaaaaa + [
    a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
]
aaaaaaaaaaaaaa + (
    a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
)
aaaaaaaaaaaaaa + {
    a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
}
```

The left operand alone takes 85 columns. Breaking before `+` lets us put the whole list on the
next line and leave the comment after the closing parenthesis.

```py
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + [
    bbbbbbbbbbbbbbbbbbbbbb,
    ccccccccccccccccccccc,
    dddddddddddddddd,
    eee
] # comment
```

```py {data-mdtest="snapshot"}
(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + [bbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccc, dddddddddddddddd, eee]
)  # comment
```

Inside `not (...)` or a list, we already have delimiters that allow a break before `+`.

```py
not (aaaaaaaaaaaaaa + {a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb})
[a + [bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] in c ]


# leading comment
(
    # comment
    content + b
)
```

```py {data-mdtest="snapshot"}
not (
    aaaaaaaaaaaaaa
    + {a for x in bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb}
)
[
    a
    + [
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ]
    in c
]


# leading comment
(
    # comment
    content + b
)
```

Each comment introduces the next operand. Breaking before `+` leaves the operator on a line of
its own above that comment.

```py
if (
    aaaaaaaaaaaaaaaaaa +
    # has the child process finished?
    bbbbbbbbbbbbbbb +
    # the child process has finished, but the
    # transport hasn't been notified yet?
    ccccccccccc
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    aaaaaaaaaaaaaaaaaa
    +
    # has the child process finished?
    bbbbbbbbbbbbbbb
    +
    # the child process has finished, but the
    # transport hasn't been notified yet?
    ccccccccccc
):
    pass
```

## Operands that have their own parentheses

The list on the left already has brackets where we can break. We keep `&` and the right operand
beside the closing bracket.

```py
if [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
] & aaaaaaaaaaaaaaaaaaaaaaaaaa:
    pass
```

Here the name on the right is too long to follow `] &`. We wrap the condition so we can break
before `&`.

```py
if [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
] & aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    pass
```

```py {data-mdtest="snapshot"}
if (
    [
        aaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbb,
        cccccccccccccccccccc,
        dddddddddddddddddddd,
        eeeeeeeeee,
    ]
    & aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
):
    pass
```

When only the right operand is a list, its opening bracket can share the first line with `&`.

```py
if aaaaaaaaaaaaaaaaaaaaaaaaaa & [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
]:
    pass
```

A longer name on the left leaves no room for `& [` on the first line. We need parentheses around
the condition again.

```py
if aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa & [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
]:
    pass
```

```py {data-mdtest="snapshot"}
if (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    & [
        aaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbb,
        cccccccccccccccccccc,
        dddddddddddddddddddd,
        eeeeeeeeee,
    ]
):
    pass
```

With a list on each side we can expand just the longer one. Here the short list fits before
`& [`.

```py
if [2222, 333] & [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
]:
    pass
```

With the operands reversed, the short list fits after `] &` on the last line.

```py
if [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
] & [2222, 333]:
    pass
```

If both lists need to expand, we can still keep `] & [` on one line.

```py
if [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
] & [fffffffffffffffff, gggggggggggggggggggg, hhhhhhhhhhhhhhhhhhhhh, iiiiiiiiiiiiiiii, jjjjjjjjjjjjj]:
    pass
```

```py {data-mdtest="snapshot"}
if [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
] & [
    fffffffffffffffff,
    gggggggggggggggggggg,
    hhhhhhhhhhhhhhhhhhhhh,
    iiiiiiiiiiiiiiii,
    jjjjjjjjjjjjj,
]:
    pass
```

The comment belongs inside the parentheses around the first list. Those parentheses stay even
though the list has brackets of its own.

```py
if (
    # comment
    [
        aaaaaaaaaaaaa,
        bbbbbbbbbbbbbbbbbbbb,
        cccccccccccccccccccc,
        dddddddddddddddddddd,
        eeeeeeeeee,
    ]
) & [
    fffffffffffffffff,
    gggggggggggggggggggg,
    hhhhhhhhhhhhhhhhhhhhh,
    iiiiiiiiiiiiiiii,
    jjjjjjjjjjjjj,
]:
    pass

    pass
```

The sum on the left keeps its parentheses even when the list on the right provides the line
breaks.

```py
if (aaaa + b) & [
    fffffffffffffffff,
    gggggggggggggggggggg,
    hhhhhhhhhhhhhhhhhhhhh,
    iiiiiiiiiiiiiiii,
    jjjjjjjjjjjjj,
]:
    pass
```

With the operands reversed, the parenthesized sum fits beside the closing bracket.

```py
if [
    fffffffffffffffff,
    gggggggggggggggggggg,
    hhhhhhhhhhhhhhhhhhhhh,
    iiiiiiiiiiiiiiii,
    jjjjjjjjjjjjj,
] & (a + b):
    pass
```

A leading comment forces a break after `] & (`. The sum itself fits on one line.

```py
if [
    fffffffffffffffff,
    gggggggggggggggggggg,
    hhhhhhhhhhhhhhhhhhhhh,
    iiiiiiiiiiiiiiii,
    jjjjjjjjjjjjj,
] & (
    # comment
    a
    + b
):
    pass
```

```py {data-mdtest="snapshot"}
if [
    fffffffffffffffff,
    gggggggggggggggggggg,
    hhhhhhhhhhhhhhhhhhhhh,
    iiiiiiiiiiiiiiii,
    jjjjjjjjjjjjj,
] & (
    # comment
    a + b
):
    pass
```

With the comment after `&` and no parentheses around `a + b`, we break inside the parentheses
around the entire condition.

```py
if (
    [
        fffffffffffffffff,
        gggggggggggggggggggg,
        hhhhhhhhhhhhhhhhhhhhh,
        iiiiiiiiiiiiiiii,
        jjjjjjjjjjjjj,
    ]
    &
    # comment
    a + b
):
    pass
```

The difference between a set and a set comprehension fits directly in the `for` header.
This [example from Synapse](https://github.com/realtyem/synapse-unraid/blob/unraid_develop/synapse/handlers/presence.py)
used to change on a second formatting pass.

```py
for user_id in set(target_user_ids) - {u.user_id for u in updates}:
    updates.append(UserPresenceState.default(user_id))
```

## Exponentiation

We [put spaces around `**`](https://github.com/astral-sh/ruff/issues/7318) when either
operand has parentheses. Without them `10**2` needs no spaces.

```py
10**(2)
10**2
```

```py {data-mdtest="snapshot"}
10 ** (2)
10**2
```

## Parentheses around operands

The parentheses keep the entire sum in the numerator. Dropping them would divide only the
second term by `self.sigmaT`.

```py
(
    log(self.price / self.strike)
    + (self.risk_free - self.div_cont + 0.5 * (self.sigma**2)) * self.exp_time
) / self.sigmaT
```

An empty tuple can contain a comment inside its parentheses. A comment after the closing
parenthesis, on the other hand, can stay at the end of the subtraction.

```py
x = () - (#
)
x = (
    ()
    - ()  #
)
x = (
    () - ()  #
)
```

```py {data-mdtest="snapshot"}
x = (
    ()
    - (  #
    )
)
x = (
    () - ()  #
)
x = (
    () - ()  #
)
```

## Multiline strings

The `%` and the opening parenthesis of the tuple fit beside the closing quotes. We can split
the tuple without wrapping the whole expression.

```py
expected_content = """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
""" % (
    self.base_url,
    date.today(),
)
```

A comment between the string and `%` forces a line break before the operator. We need
parentheses around the whole expression to allow that break.

```py
expected_content = (
    """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
"""
    # Needs parentheses
    % (
    self.base_url,
    date.today(),
    )
)
```

```py {data-mdtest="snapshot"}
expected_content = (
    """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
"""
    # Needs parentheses
    % (
        self.base_url,
        date.today(),
    )
)
```

Here the comment comes after `%` but before the opening parenthesis of the tuple. The outer
parentheses let us keep the operator on its own line.

```py
expected_content = (
    """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
"""
    %
    # Needs parentheses
    (
        self.base_url,
        date.today(),
    )
)
```

When the right operand is a call, we can break inside its argument list and leave `+` on the
line with the closing quotes.

```py
expected_content = """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
""" + a.call.expression(
    self.base_url,
    date.today(),
)
```

The multiplication on the right is too long and has no brackets to break inside. We wrap the
whole expression and break before both operators.

```py
expected_content = """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
""" + sssssssssssssssssssssssssssssssssssssssssooooo * looooooooooooooooooooooooooooooongggggggggggg
```

```py {data-mdtest="snapshot"}
expected_content = (
    """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
"""
    + sssssssssssssssssssssssssssssssssssssssssooooo
    * looooooooooooooooooooooooooooooongggggggggggg
)
```

A multiline string between other arguments forces the call to expand, even though the string
contains just one short word.

```py
call(arg1, arg2, """
short
""", arg3=True)
```

```py {data-mdtest="snapshot"}
call(
    arg1,
    arg2,
    """
short
""",
    arg3=True,
)
```

With no intervening comment, `% (self.base_url)` fits beside the closing quotes. We can drop the
parentheses around the entire expression.

```py
expected_content = (
    """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
"""
    %
    (
        self.base_url
    )
)
```

```py {data-mdtest="snapshot"}
expected_content = """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
""" % (self.base_url)
```

A comment inside the right operand keeps that operand expanded. We put `%` beside its opening
parenthesis and retain the outer pair.

```py
expected_content = (
    """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
"""
    %
    (
        # Needs parentheses
        self.base_url
    )
)
```

```py {data-mdtest="snapshot"}
expected_content = (
    """<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<sitemap><loc>%s/simple/sitemap-simple.xml</loc><lastmod>%s</lastmod>
</sitemap>
</sitemapindex>
"""
    % (
        # Needs parentheses
        self.base_url
    )
)
```

## Replacement fields

The parentheses in `json.dumps(options)` are inside the f-string, so they don't give us a
place to break the comparison. The call on the left starts with a name, so we keep the
parentheses around the comparison and break before `==`.

```py
assert (
    format.format_event(spec)
    == f'Event("_remove_cookie", {{key:`testkey`,options:{json.dumps(options)}}})'
)
```

With a tuple on the left, we can break between `spec` and `format` instead. The rest of the
comparison fits on the line with the tuple's closing parenthesis.

```py
assert (
    (spec, format)
    == f'Event("_remove_cookie", {{key:`testkey`,options:{json.dumps(options)}}})'
)
```

```py {data-mdtest="snapshot"}
assert (
    spec,
    format,
) == f'Event("_remove_cookie", {{key:`testkey`,options:{json.dumps(options)}}})'
```

## Comments between operands

Each comment describes the shift to its left. Moving `|` to the start of the next line leaves
the comment beside that shift.

```py
rowuses = [(1 << j) |                  # column ordinal
           (1 << (n + i-j + n-1)) |    # NW-SE ordinal
           (1 << (n + 2*n-1 + i+j))    # NE-SW ordinal
           for j in rangen]
```

```py {data-mdtest="snapshot"}
rowuses = [
    (1 << j)  # column ordinal
    | (1 << (n + i - j + n - 1))  # NW-SE ordinal
    | (1 << (n + 2 * n - 1 + i + j))  # NE-SW ordinal
    for j in rangen
]
```

The comprehension already allows line breaks. We can remove the extra parentheses around the
first two shifts and keep the comments with the values they describe.

```py
rowuses = [((1 << j) # column ordinal
         )|
           (
               # comment
               (1 << (n + i-j + n-1))) |    # NW-SE ordinal
           (1 << (n + 2*n-1 + i+j))    # NE-SW ordinal
           for j in rangen]
```

```py {data-mdtest="snapshot"}
rowuses = [
    (1 << j)  # column ordinal
    |
    # comment
    (1 << (n + i - j + n - 1))  # NW-SE ordinal
    | (1 << (n + 2 * n - 1 + i + j))  # NE-SW ordinal
    for j in rangen
]
```

The comments describe the contributions to `skip_bytes`. Each stays after its complete term,
including any multiplier, with the next `+` on a new line.

```py
skip_bytes = (
    header.timecnt * 5  # Transition times and types
    + header.typecnt * 6  # Local time type records
    + header.charcnt  # Time zone designations
    + header.leapcnt * 8  # Leap second records
    + header.isstdcnt  # Standard/wall indicators
    + header.isutcnt  # UT/local indicators
)
```

Comments on the sums stay before the next `or`.

```py
if (
    (1 + 2)  # test
    or (3 + 4)  # other
    or (4 + 5)  # more
):
    pass
```

Switching the operators puts a boolean expression inside each addition. We need the inner
parentheses to preserve that grouping.

```py
if (
    (1 and 2)  # test
    + (3 and 4)  # other
    + (4 and 5)  # more
):
    pass
```

In a chained comparison the comments stay with the sums on either side of the comparison
operators.

```py
if (
    (1 + 2)  # test
    < (3 + 4)  # other
    > (4 + 5)  # more
):
    pass
```

Removing one pair of parentheses brings the first two comments together. The innermost comment
stays with `x and y`.

```py
z = (
                 a
                 +
                 # a: extracts this comment
                 (
                     # b: and this comment
                     (
                         # c: formats it as part of the expression
                         x and y
                     )
             )
)
```

```py {data-mdtest="snapshot"}
# --- stable
z = (
    a
    +
    # a: extracts this comment
    # b: and this comment
    (
        # c: formats it as part of the expression
        x and y
    )
)

# --- preview
z = (
    a +
    # a: extracts this comment
    # b: and this comment
    (
        # c: formats it as part of the expression
        x and y
    )
)
```

When the comments occupy separate lines, `# b` and `# c` keep their order between the closing
parenthesis and `+ a`.

```py
z = (
    (

        (

            x and y
            # a: formats it as part of the expression

        )
        # b: extracts this comment

    )
    # c: and this comment
    + a
)
```

```py {data-mdtest="snapshot"}
z = (
    (
        x and y
        # a: formats it as part of the expression
    )
    # b: extracts this comment
    # c: and this comment
    + a
)
```

## Newlines inside strings

Even [four levels deep](https://github.com/astral-sh/ruff/issues/7431), we can keep
`msg += " " + _(` together. Breaking between the string literals inside the call gives each
part a line of its own.

```py
if True:
    if True:
        if True:
            if True:
                msg += " " + _(
                    "Since the role is not mentionable, it will be momentarily made mentionable "
                    "when announcing a streamalert. Please make sure I have the correct "
                    "permissions to manage this role, or else members of this role won't receive "
                    "a notification."
                )
```

The replacement field fits on one line. We can flatten the f-string while keeping the sum to its
right expanded.

```py
xxxxxxxxxxxxxxxx = f"aaaaaaaaaaaaaaaaaaaaa {
    expression } bbbbbbbbbbbbbbbbbbbbbbbb" + (
    yyyyyyyyyyyyyy + zzzzzzzzzzz
)
```

```py {data-mdtest="snapshot"}
xxxxxxxxxxxxxxxx = f"aaaaaaaaaaaaaaaaaaaaa {expression} bbbbbbbbbbbbbbbbbbbbbbbb" + (
    yyyyyyyyyyyyyy + zzzzzzzzzzz
)
```

The backslash continues the f-string across two source lines. We still need
parentheses around the addition to break before `+`, both on its own and in an assignment.

```py
f"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd" + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
aaaaaaaaaaa = f"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd" + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
```

```py {data-mdtest="snapshot"}
(
    f"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd"
    + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
)
aaaaaaaaaaa = (
    f"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd"
    + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
)
```

A line break inside a template interpolation can disappear too. The template and `+ (` then fit
on the assignment line, with the sum on the next line.

```py
xxxxxxxxxxxxxxxx = t"aaaaaaaaaaaaaaaaaaaaa {
    expression } bbbbbbbbbbbbbbbbbbbbbbbb" + (
    yyyyyyyyyyyyyy + zzzzzzzzzzz
)
```

```py {data-mdtest="snapshot"}
xxxxxxxxxxxxxxxx = t"aaaaaaaaaaaaaaaaaaaaa {expression} bbbbbbbbbbbbbbbbbbbbbbbb" + (
    yyyyyyyyyyyyyy + zzzzzzzzzzz
)
```

A backslash in a template string also continues the literal. We preserve the spaces before
`world` and break the addition outside the string.

```py
t"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd" + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
aaaaaaaaaaa = t"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd" + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
```

```py {data-mdtest="snapshot"}
(
    t"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd"
    + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
)
aaaaaaaaaaa = (
    t"hellooooooooooooooooooooooo \
        worlddddddddddddddddddddddddddddddddd"
    + (aaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbb)
)
```
