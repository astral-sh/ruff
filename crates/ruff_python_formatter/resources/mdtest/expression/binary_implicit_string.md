# Binary expressions with adjacent strings

A series of implicitly concatenated literals forms a single operand. Comments can prevent us
from joining the literals.

```py
raise ImproperlyConfigured(
    "The app module %r has multiple filesystem locations (%r); "
    "you must configure this app with an AppConfig subclass "
    "with a 'path' class attr                               ibute." % (module, paths)
)
```

The comment separates `%` from the tuple. We can still put `%` on the same line as the last
string.

```py
raise ImproperlyConfigured(
    "The app module %r has multiple filesystem locations (%r); "
    "you must configure this app with an AppConfig subclass "
    "with a 'path' class attr                               ibute."
    %
    # comment
    (module, paths)
)
```

```py {data-mdtest="snapshot"}
raise ImproperlyConfigured(
    "The app module %r has multiple filesystem locations (%r); "
    "you must configure this app with an AppConfig subclass "
    "with a 'path' class attr                               ibute." %
    # comment
    (module, paths)
)
```

The parentheses after `%` enclose only its arguments. They let us split the tuple, but provide
nowhere to break between the literals on the left.

```py
"The app module %r has multiple filesystem locations (%r); " "you must configure this app with an AppConfig subclass " "with a 'path' class attribute." % (
    module,
    paths,
)
```

Inside parentheses we can split the adjacent strings and put `%` on the next line. If its
operand is a tuple, we can split that too.

```py
("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" "cccccccccccccccccccccccccccccccccccccccccccc" % (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, b, c, d))
("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" "cccccccccccccccccccccccccccccccccccccccccccc" % aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)
```

```py {data-mdtest="snapshot"}
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccccccccccccccccccccc"
    % (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        b,
        c,
        d,
    )
)
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccccccccccccccccccccc"
    % aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
)
```

The parentheses enclose just the format string. We keep `% {` beside the closing parenthesis and
break between entries in the dictionary.

```py
def test():
    return (
        "\n%(modified_count)s %(identifier)s %(action)s"
        "%(destination)s%(unmodified)s%(post_processed)s."
    ) % {
        "modified_count": modified_count,
        "identifier": "static file" + ("" if modified_count == 1 else "s"),
        "action": "symlinked" if self.symlink else "copied",
        "destination": (" to '%s'" % destination_path if destination_path else ""),
        "unmodified": (
            ", %s unmodified" % unmodified_count if collected["unmodified"] else ""
        ),
        "post_processed": (
            collected["post_processed"]
            and ", %s post-processed" % post_processed_count
            or ""
        ),
    }
```

The comment explaining the version check stays between the last string and `%`.

```py
self._assert_skipping(
    SkipTestCase("test_foo").test_foo,
    ValueError,
    "skipUnlessDBFeature cannot be used on test_foo (test_utils.tests."
    "SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase%s) "
    "as SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase "
    "doesn't allow queries against the 'default' database."
    # Python 3.11 uses fully qualified test name in the output.
    % (".test_foo" if PY311 else ""),
    )
```

```py {data-mdtest="snapshot"}
self._assert_skipping(
    SkipTestCase("test_foo").test_foo,
    ValueError,
    "skipUnlessDBFeature cannot be used on test_foo (test_utils.tests."
    "SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase%s) "
    "as SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase "
    "doesn't allow queries against the 'default' database."
    # Python 3.11 uses fully qualified test name in the output.
    % (".test_foo" if PY311 else ""),
)
```

An end-of-line comment on `%` keeps the operator off the last string’s line. We put two spaces
before the comment and leave the conditional expression below it.

```py
self._assert_skipping(
    SkipTestCase("test_foo").test_foo,
    ValueError,
    "skipUnlessDBFeature cannot be used on test_foo (test_utils.tests."
    "SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase%s) "
    "as SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase "
    "doesn't allow queries against the 'default' database."
    % # Python 3.11 uses fully qualified test name in the output.
    (".test_foo" if PY311 else ""),
    )
```

```py {data-mdtest="snapshot"}
self._assert_skipping(
    SkipTestCase("test_foo").test_foo,
    ValueError,
    "skipUnlessDBFeature cannot be used on test_foo (test_utils.tests."
    "SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase%s) "
    "as SkippingTestCase.test_skip_unless_db_feature.<locals>.SkipTestCase "
    "doesn't allow queries against the 'default' database."
    %  # Python 3.11 uses fully qualified test name in the output.
    (".test_foo" if PY311 else ""),
)
```

Since [#7145](https://github.com/astral-sh/ruff/pull/7145), we split between the literals
first. Joining them would take 90 columns on an indented line, but both `%` and `+ x` fit
beside the last literal.

```py
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc"
    % aaaaaaaaaaaa
    + x
)
```

```py {data-mdtest="snapshot"}
(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc" % aaaaaaaaaaaa + x
)
```

With addition on both sides, we keep `b + c + d +` with the first literal and `+ x` with the
last.

```py
(
    b + c + d +
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc"
    % aaaaaaaaaaaa
    + x
)
```

```py {data-mdtest="snapshot"}
(
    b + c + d + "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc" % aaaaaaaaaaaa + x
)
```

An f-string in the middle is still part of the same operand. The surrounding operators stay on
the first and last lines.

```py
(
    b + c + d +
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    f"bbbbbb{z}bbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc"
    % aaaaaaaaaaaa
    + x
)
```

```py {data-mdtest="snapshot"}
(
    b + c + d + "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    f"bbbbbb{z}bbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc" % aaaaaaaaaaaa + x
)
```

In a chained comparison, `<` and `>` surround the entire formatted string. We can break between
literals without putting the comparison operators on separate lines.

```py
(
    b < c > d <
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc"
    % aaaaaaaaaaaa
    > x
)
```

```py {data-mdtest="snapshot"}
(
    b < c > d < "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc" % aaaaaaaaaaaa > x
)
```

We align the second literal with `msg_prefix`, even though the first literal starts further to
the right. The tuple after `%` supplies both status codes.

```py
self.assertEqual(
    response.status_code,
    status_code,
    msg_prefix + "Couldn't retrieve content: Response code was %d"
                 " (expected %d)" % (response.status_code, status_code),
)
```

```py {data-mdtest="snapshot"}
self.assertEqual(
    response.status_code,
    status_code,
    msg_prefix + "Couldn't retrieve content: Response code was %d"
    " (expected %d)" % (response.status_code, status_code),
)
```

The parentheses enclose the SQL string. The dictionary after `%` and the second return value
both fit on the line with the closing parenthesis.

```py
def test():
    return (
       "((TIME_TO_SEC(%(lhs)s) * 1000000 + MICROSECOND(%(lhs)s)) -"
       " (TIME_TO_SEC(%(rhs)s) * 1000000 + MICROSECOND(%(rhs)s)))"
   ) % {"lhs": lhs_sql, "rhs": rhs_sql}, tuple(lhs_params) * 2 + tuple(rhs_params) * 2
```

```py {data-mdtest="snapshot"}
def test():
    return (
        "((TIME_TO_SEC(%(lhs)s) * 1000000 + MICROSECOND(%(lhs)s)) -"
        " (TIME_TO_SEC(%(rhs)s) * 1000000 + MICROSECOND(%(rhs)s)))"
    ) % {"lhs": lhs_sql, "rhs": rhs_sql}, tuple(lhs_params) * 2 + tuple(rhs_params) * 2
```

Here the parentheses enclose the arguments to `%`. The trailing comma keeps those arguments on
separate lines, and `tuple(params)` stays outside the parentheses.

```py
def test2():
    return "RETURNING %s INTO %s" % (
        ", ".join(field_names),
        ", ".join(["%s"] * len(params)),
    ), tuple(params)
```

Here the parentheses enclose only the format string. The comma after the arguments separates the
two return values.

```py
def test3():
    return (
               "(CASE WHEN JSON_TYPE(%s, %%s) IN (%s) "
               "THEN JSON_TYPE(%s, %%s) ELSE JSON_EXTRACT(%s, %%s) END)"
           ) % (lhs, datatype_values, lhs, lhs), (tuple(params) + (json_path,)) * 3
```

```py {data-mdtest="snapshot"}
def test3():
    return (
        "(CASE WHEN JSON_TYPE(%s, %%s) IN (%s) "
        "THEN JSON_TYPE(%s, %%s) ELSE JSON_EXTRACT(%s, %%s) END)"
    ) % (lhs, datatype_values, lhs, lhs), (tuple(params) + (json_path,)) * 3
```

The comment on its own line separates the first operator from the adjacent strings. Whether that
operator is `+` or `*`, we leave it next to `a`.

```py
c = (a +
    # test leading binary comment
    "a" "b" * b
)

c = (a *
     # test leading comment
     "a" "b" + b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a +
    # test leading binary comment
    "a"
    "b" * b
)

c = (
    a *
    # test leading comment
    "a"
    "b" + b
)
```

A comment after `+` keeps the first literal off the operator’s line. A comment after the last
literal instead pushes `* b` onto the next line.

```py
c = (a
     + # test trailing comment
     "a" "b" * b
     )

c = (a
     +
     "a" "b" # test trailing comment
     * b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a
    +  # test trailing comment
    "a"
    "b" * b
)

c = (
    a + "a"
    "b"  # test trailing comment
     * b
)
```

Here the multiplication comes first. The comment after the second literal forces a break before
`+ b`.

```py
c = (a
     *
     "a" "b" # test trailing binary comment
     + b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a * "a"
    "b"  # test trailing binary comment
     + b
)
```

When the comment follows `+` on the same line, we put the operator and its comment together on a
line between the two operands.

```py
c = (a
     *
     "a" "b"
     + # test trailing operator comment
     b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a * "a"
    "b"
    +  # test trailing operator comment
    b
)
```

With the comment on its own line, `+` can move up next to the second literal.

```py
c = (a
     *
     "a" "b"
     +
     # test trailing operator comment
     b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a * "a"
    "b" +
    # test trailing operator comment
    b
)
```

Both operands are implicitly concatenated strings. We keep `+` at the end of the first pair and
the comment before the second pair.

```py
c = ("a" "b" +
     # test leading binary comment
     "a" "b"
 )
```

```py {data-mdtest="snapshot"}
c = (
    "a"
    "b" +
    # test leading binary comment
    "a"
    "b"
)
```

With two pairs of literals, the last part of the first pair and the first part of the second
pair share a line on either side of `+`.

```py
(
    b + c + d +
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" +
    "cccccccccccccccccccccccccc"
    "dddddddddddddddddddddddddd"
    % aaaaaaaaaaaa
    + x
)
```

```py {data-mdtest="snapshot"}
(
    b + c + d + "aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb" + "cccccccccccccccccccccccccc"
    "dddddddddddddddddddddddddd" % aaaaaaaaaaaa + x
)
```

When the expression fits, we join the literals on each side of `+` separately. The explicit
additions remain in place.

```py
"a" "b" "c" + "d" "e" + "f" "g" + "h" "i" "j"
class EC2REPATH:
    f.write ("Pathway name" + "\t" "Database Identifier" + "\t" "Source database" + "\n")

```

```py {data-mdtest="snapshot"}
"abc" + "de" + "fg" + "hij"


class EC2REPATH:
    f.write("Pathway name" + "\tDatabase Identifier" + "\tSource database" + "\n")
```
