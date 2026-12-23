# Assignment targets

In the long chain we wrap just the third target and continue the assignment after `)`. We can
drop the parentheses around `b2` because `a2 = b2 = 2` fits on one line.

```py
# break left hand side
a1akjdshflkjahdslkfjlasfdahjlfds = bakjdshflkjahdslkfjlasfdahjlfds = cakjdshflkjahdslkfjlasfdahjlfds = kjaödkjaföjfahlfdalfhaöfaöfhaöfha = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = 3

# join left hand side
a2 = (
    b2
) = 2
```

```py {data-mdtest="snapshot"}
# break left hand side
a1akjdshflkjahdslkfjlasfdahjlfds = bakjdshflkjahdslkfjlasfdahjlfds = (
    cakjdshflkjahdslkfjlasfdahjlfds
) = kjaödkjaföjfahlfdalfhaöfaöfhaöfha = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = 3

# join left hand side
a2 = b2 = 2
```

The last target can take a line of its own. In the second chain we collapse the list target and
break around the long name farther to the right.

```py
# Break the last element
a = asdf = fjhalsdljfalflaflapamsakjsdhflakjdslfjhalsdljfalflaflapamsakjsdhflakjdslfjhalsdljfal = 1

aa = [
    bakjdshflkjahdslkfjlasfdahjlfds
] = dddd = ddd = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = [3]
```

```py {data-mdtest="snapshot"}
# Break the last element
a = asdf = (
    fjhalsdljfalflaflapamsakjsdhflakjdslfjhalsdljfalflaflapamsakjsdhflakjdslfjhalsdljfal
) = 1

aa = [bakjdshflkjahdslkfjlasfdahjlfds] = dddd = ddd = (
    fkjaödkjaföjfahlfdalfhaöfaöfhaöfha
) = g = [3]
```

An empty list lets the whole assignment fit. A comment between the brackets keeps the list
expanded, but all the remaining targets fit beside `]`.

```py
aa = [

] = dddd = ddd = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = [3]

aa = [
    # foo
] = dddd = ddd = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = [3]
```

```py {data-mdtest="snapshot"}
aa = [] = dddd = ddd = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = [3]

aa = [
    # foo
] = dddd = ddd = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = [3]
```

We drop the extra parentheses around the empty list. The comments before `bbbbb` keep the
parentheses around that target.

```py
aa = ([
]) = dddd = ddd = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = [3]

aaaa = ( # trailing
    # comment
    bbbbb) = cccccccccccccccc = 3
```

```py {data-mdtest="snapshot"}
aa = [] = dddd = ddd = fkjaödkjaföjfahlfdalfhaöfaöfhaöfha = g = [3]

aaaa = (  # trailing
    # comment
    bbbbb
) = cccccccccccccccc = 3
```

Here both the opening parenthesis and the opening bracket have a comment. We need both pairs of
delimiters to keep the comments separate.

```py
x = (  # comment
    [  # comment
        a,
        b,
        c,
    ]
) = 1
```

A comment between the opening parenthesis and the list is enough to keep the parentheses around
the target.

```py
x = (
    # comment
    [
        a,
        b,
        c,
    ]
) = 1
```

If the only comment is inside the list, we can drop the outer parentheses.

```py
x = (
    [  # comment
        a,
        b,
        c,
    ]
) = 1
```

```py {data-mdtest="snapshot"}
x = [  # comment
    a,
    b,
    c,
] = 1
```

The first subscript starts too far to the right to fit its opening bracket beside the target, so
we wrap the whole value. In the second assignment the index `[0]` stays outside the parentheses
around the call.

```py
def main() -> None:
    if True:
        some_very_long_variable_name_abcdefghijk = some_very_long_variable_name_abcdefghijk[
            some_very_long_variable_name_abcdefghijk.some_very_long_attribute_name
            == "This is a very long string abcdefghijk"
        ]

        organization_application = (
            organization_service.get_organization_applications_by_name(
                db_request.POST["name"]
            )
        )[0]
```

```py {data-mdtest="snapshot"}
def main() -> None:
    if True:
        some_very_long_variable_name_abcdefghijk = (
            some_very_long_variable_name_abcdefghijk[
                some_very_long_variable_name_abcdefghijk.some_very_long_attribute_name
                == "This is a very long string abcdefghijk"
            ]
        )

        organization_application = (
            organization_service.get_organization_applications_by_name(
                db_request.POST["name"]
            )
        )[0]
```

We can collapse the subscript to one line, but the comment below it keeps the parentheses around
the last target.

```py
c = b[dddddd, aaaaaa] =  (
    a[
        aaaaaaa,
        bbbbbbbbbbbbbbbbbbb
    ]
    # comment
) = xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

```py {data-mdtest="snapshot"}
c = b[dddddd, aaaaaa] = (
    a[aaaaaaa, bbbbbbbbbbbbbbbbbbb]
    # comment
) = xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```
