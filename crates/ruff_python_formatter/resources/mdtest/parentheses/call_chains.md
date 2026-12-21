# Parentheses around call chains

A chain can break before a dot when it’s inside parentheses. In preview we can also break
before the first method call.

## Raising an exception from a call

We can leave the start of the cause beside `from` and break inside the first call. The second
call fits beside its closing parenthesis.

```py
raise OsError("") from a.aaaaa(
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
).a(aaaa)
```

The exception and its cause can both span several lines. The final `.a(aaaa)` still fits after
the closing parenthesis of the first call.

```py
raise OsError(
    "sökdjffffsldkfjlhsakfjhalsökafhsöfdahsödfjösaaksjdllllllllllllll"
) from a.aaaaa(
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
).a(
    aaaa
)
```

```py {data-mdtest="snapshot"}
raise OsError(
    "sökdjffffsldkfjlhsakfjhalsökafhsöfdahsödfjösaaksjdllllllllllllll"
) from a.aaaaa(
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
).a(aaaa)
```

Without surrounding parentheses, we can split the arguments of either `filter` call while
keeping each dot on the preceding line.

```py
a1 = Blog.objects.filter(entry__headline__contains="Lennon").filter(
    entry__pub_date__year=2008
)

a2 = Blog.objects.filter(
    entry__headline__contains="Lennon",
).filter(
    entry__pub_date__year=2008,
)
```

With parentheses around the cause, we can break before a dot. In preview this includes the first
`.filter` after `Blog.objects`.

```py
raise OsError("") from (
    Blog.objects.filter(
        entry__headline__contains="Lennon",
    )
    .filter(
        entry__pub_date__year=2008,
    )
    .filter(
        entry__pub_date__year=2008,
    )
)
```

```py {data-mdtest="snapshot"}
# --- preview
raise OsError("") from (
    Blog.objects
    .filter(
        entry__headline__contains="Lennon",
    )
    .filter(
        entry__pub_date__year=2008,
    )
    .filter(
        entry__pub_date__year=2008,
    )
)
```

The longer exception message leaves exactly enough room for `from (` on the first line. The
cause still breaks before the first `.filter` only in preview.

```py
raise OsError("sökdjffffsldkfjlhsakfjhalsökafhsöfdahsödfjösaaksjdllllllllllllll") from (
    Blog.objects.filter(
        entry__headline__contains="Lennon",
    )
    .filter(
        entry__pub_date__year=2008,
    )
    .filter(
        entry__pub_date__year=2008,
    )
)
```

```py {data-mdtest="snapshot"}
# --- preview
raise OsError("sökdjffffsldkfjlhsakfjhalsökafhsöfdahsödfjösaaksjdllllllllllllll") from (
    Blog.objects
    .filter(
        entry__headline__contains="Lennon",
    )
    .filter(
        entry__pub_date__year=2008,
    )
    .filter(
        entry__pub_date__year=2008,
    )
)
```

## Calls and subscripts

Stable keeps `session.query` together. Preview puts `.query` on its own line, aligned with
`.filter` and `.count`.

```py
b1 = (
    session.query(models.Customer.id)
    .filter(
        models.Customer.account_id == account_id, models.Customer.email == email_address
    )
    .count()
)
```

```py {data-mdtest="snapshot"}
# --- preview
b1 = (
    session
    .query(models.Customer.id)
    .filter(
        models.Customer.account_id == account_id, models.Customer.email == email_address
    )
    .count()
)
```

A subscript can also separate two calls. We keep `[:10]` next to `.limit_results` and put the
following `.filter` on a new line.

```py
b2 = (
    Blog.objects.filter(
        entry__headline__contains="Lennon",
    )
    .limit_results[:10]
    .filter(
        entry__pub_date__month=10,
    )
)
```

```py {data-mdtest="snapshot"}
# --- preview
b2 = (
    Blog.objects
    .filter(
        entry__headline__contains="Lennon",
    )
    .limit_results[:10]
    .filter(
        entry__pub_date__month=10,
    )
)
```

## Nested chains

Only the right side of `+` has two calls or subscripts followed by a dot. We split that chain
before `.limit_results` and the last `.filter`, and in preview before its first `.filter` too.

```py
c1 = (
    Blog.objects.filter(
        entry__headline__contains="Lennon",
    ).filter(
        entry__pub_date__year=2008,
    )
    + Blog.objects.filter(
        entry__headline__contains="McCartney",
    )
    .limit_results[:10]
    .filter(
        entry__pub_date__year=2010,
    )
).all()
```

```py {data-mdtest="snapshot"}
# --- preview
c1 = (
    Blog.objects.filter(
        entry__headline__contains="Lennon",
    ).filter(
        entry__pub_date__year=2008,
    )
    + Blog.objects
    .filter(
        entry__headline__contains="McCartney",
    )
    .limit_results[:10]
    .filter(
        entry__pub_date__year=2010,
    )
).all()
```

## End-of-line comments

A comment after the last call leaves a short chain on one line, whereas a comment between
calls forces a break.

```py
d11 = x.e().e().e() #
d12 = (x.e().e().e()) #
d13 = (
    x.e() #
    .e()
    .e()
)
```

```py {data-mdtest="snapshot"}
# --- stable
d11 = x.e().e().e()  #
d12 = x.e().e().e()  #
d13 = (
    x.e()  #
    .e()
    .e()
)

# --- preview
d11 = x.e().e().e()  #
d12 = x.e().e().e()  #
d13 = (
    x
    .e()  #
    .e()
    .e()
)
```

In `d2` only the first call is followed by a dot. We keep both calls on one line inside the
parentheses, even though the line still takes 93 columns. In `d3` two calls are followed by
dots, so we can break the chain after each of them.

```py
d2 = (
    x.e().esadjkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkfsdddd()  #
)

d3 = (
    x.e()  #
    .esadjkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk()
    .esadjkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk()
)
```

```py {data-mdtest="snapshot"}
# --- preview
d2 = (
    x.e().esadjkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkfsdddd()  #
)

d3 = (
    x
    .e()  #
    .esadjkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk()
    .esadjkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk()
)
```

## Parentheses around part of a chain

The parentheses around `b().c()` in `f1` let us treat it as one unit. In `f2` each call followed
by a dot gives us a place to break when the trailing comma expands `.d`.

```py
e1 = (1 + 2).w().t()
e2 = (1 + 2)().w().t()
e3 = (1 + 2)[1].w().t()

f1 = (b().c()).d(1,)
f2 = b().c().d(1,)
f3 = (b).c().d(1,)
f4 = (a)(b).c(1,)
f5 = (a.b()).c(1,)
```

```py {data-mdtest="snapshot"}
e1 = (1 + 2).w().t()
e2 = (1 + 2)().w().t()
e3 = (1 + 2)[1].w().t()

f1 = (b().c()).d(
    1,
)
f2 = (
    b()
    .c()
    .d(
        1,
    )
)
f3 = (
    (b)
    .c()
    .d(
        1,
    )
)
f4 = (a)(b).c(
    1,
)
f5 = (a.b()).c(
    1,
)
```

Moving the whole chain onto an indented line can be enough to make it fit. In that case we don’t
need to break at any of the dots.

```py
g1 = (
    queryset.distinct().order_by(field.name).values_list(field_name_flat_long_long=True)
)
```

## Chains inside larger expressions

Parentheses around the condition or the sum already allow breaks before the dots. Neither chain
needs an extra pair of its own.

```py
if (
    not a()
    .b()
    .cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc()
):
    pass
h2 = (
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    + ccccccccccccccccccccccccc()
    .dddddddddddddddddddddd()
    .eeeeeeeeee()
    .ffffffffffffffffffffff()
)
```

## Statements that can’t be parenthesized

The call stands on its own as a statement. We break inside `update` and leave the method names
on the same line as `(alias)`.

```py
if True:
    (alias).filter(content_typeold_content_type).update(
        content_typenew_contesadfasfdant_type
    )
```

Here each trailing comma forces a break inside its call. The next method stays on the line with
the closing parenthesis.

```py
zero(
    one,
).two(
    three,
).four(
    five,
)
```

## Parenthesized assignments

Once we move the chain below the assignment target, it fits on one line whether it ends with the
attribute `.id` or the call `.id()`.

```py
max_message_id = (
    Message.objects.filter(recipient=recipient).order_by("id").reverse()[0].id
)

max_message_id = (
    Message.objects.filter(recipient=recipient).order_by("id").reverse()[0].id()
)
```

## Parenthesized calls

The parenthesized call to `merge` fits on one line. The trailing comma still expands `groupby`,
keeping `.sum()` on the next line.

```py
(
    (
        df1_aaaaaaaaaaaa.merge()
    )
    .groupby(1,)
    .sum()
)
```

```py {data-mdtest="snapshot"}
(
    (df1_aaaaaaaaaaaa.merge())
    .groupby(
        1,
    )
    .sum()
)
```

A comment after the inner opening parenthesis keeps `merge` on the next line. The trailing comma
expands `groupby` outside those parentheses.

```py
(
    ( # foo
        df1_aaaaaaaaaaaa.merge()
    )
    .groupby(1,)
    .sum()
)
```

```py {data-mdtest="snapshot"}
(
    (  # foo
        df1_aaaaaaaaaaaa.merge()
    )
    .groupby(
        1,
    )
    .sum()
)
```

Moving `groupby` inside the parentheses leaves only `.sum()` outside. We can put it directly
after the closing parenthesis.

```py
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(1,)
    )
    .sum()
)
```

```py {data-mdtest="snapshot"}
(
    (
        df1_aaaaaaaaaaaa.merge().groupby(
            1,
        )
    ).sum()
)
```

With two calls outside the parentheses we use fluent style for the outer chain. Both `.sum()`
and `.bar()` start on their own lines.

```py
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(1,)
    )
    .sum()
    .bar()
)
```

```py {data-mdtest="snapshot"}
(
    (
        df1_aaaaaaaaaaaa.merge().groupby(
            1,
        )
    )
    .sum()
    .bar()
)
```

Moving `.bar()` inside gives the inner chain enough calls for fluent style. In preview we also
break before `.merge()`. The lone `.sum()` stays beside the closing parenthesis.

```py
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(1,)
        .bar()
    )
    .sum()
)
```

```py {data-mdtest="snapshot"}
# --- stable
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(
            1,
        )
        .bar()
    ).sum()
)

# --- preview
(
    (
        df1_aaaaaaaaaaaa
        .merge()
        .groupby(
            1,
        )
        .bar()
    ).sum()
)
```

Here both chains use fluent style. The inner calls line up with one another, one level deeper
than `.sum()` and `.baz()`.

```py
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(1,)
        .bar()
    )
    .sum()
    .baz()
)
```

```py {data-mdtest="snapshot"}
# --- stable
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(
            1,
        )
        .bar()
    )
    .sum()
    .baz()
)

# --- preview
(
    (
        df1_aaaaaaaaaaaa
        .merge()
        .groupby(
            1,
        )
        .bar()
    )
    .sum()
    .baz()
)
```

## Short names

We can't tell from the syntax whether `pl` refers to a module or an object. In preview we break
before `.scan_parquet` even for a short name like `pl`. The same can happen with common library
aliases like `np` and `pd`.

We currently line up the methods with the start of the expression. If we ever indent them, we
could follow Prettier and keep the first method beside a name shorter than one indentation
level.

```py
expr = (
    pl.scan_parquet("/data/pypi-parquet/*.parquet")
    .filter(
        [
            pl.col("path").str.contains(
                r"\.(asm|c|cc|cpp|cxx|h|hpp|rs|[Ff][0-9]{0,2}(?:or)?|go)$"
            ),
            ~pl.col("path").str.contains(r"(^|/)test(|s|ing)"),
            ~pl.col("path").str.contains("/site-packages/", literal=True),
        ]
    )
    .with_columns(
        month=pl.col("uploaded_on").dt.truncate("1mo"),
        ext=pl.col("path")
        .str.extract(pattern=r"\.([a-z0-9]+)$", group_index=1)
        .str.replace_all(pattern=r"cxx|cpp|cc|c|hpp|h", value="C/C++")
        .str.replace_all(pattern="^f.*$", value="Fortran")
        .str.replace("rs", "Rust", literal=True)
        .str.replace("go", "Go", literal=True)
        .str.replace("asm", "Assembly", literal=True)
        .replace({"": None}),
    )
    .group_by(["month", "ext"])
    .agg(project_count=pl.col("project_name").n_unique())
    .drop_nulls(["ext"])
    .sort(["month", "project_count"], descending=True)
)
```

```py {data-mdtest="snapshot"}
# --- preview
expr = (
    pl
    .scan_parquet("/data/pypi-parquet/*.parquet")
    .filter([
        pl.col("path").str.contains(
            r"\.(asm|c|cc|cpp|cxx|h|hpp|rs|[Ff][0-9]{0,2}(?:or)?|go)$"
        ),
        ~pl.col("path").str.contains(r"(^|/)test(|s|ing)"),
        ~pl.col("path").str.contains("/site-packages/", literal=True),
    ])
    .with_columns(
        month=pl.col("uploaded_on").dt.truncate("1mo"),
        ext=pl
        .col("path")
        .str.extract(pattern=r"\.([a-z0-9]+)$", group_index=1)
        .str.replace_all(pattern=r"cxx|cpp|cc|c|hpp|h", value="C/C++")
        .str.replace_all(pattern="^f.*$", value="Fortran")
        .str.replace("rs", "Rust", literal=True)
        .str.replace("go", "Go", literal=True)
        .str.replace("asm", "Assembly", literal=True)
        .replace({"": None}),
    )
    .group_by(["month", "ext"])
    .agg(project_count=pl.col("project_name").n_unique())
    .drop_nulls(["ext"])
    .sort(["month", "project_count"], descending=True)
)
```

## Indentation in preview

In the generator expression the first break moves from inside the subscript to just after
`self`. The dots line up with the `for` that starts the clause.

```py
def indentation_matching_for_loop_in_preview():
    if make_this:
        if more_nested_because_line_length:
            identical_hidden_layer_sizes = all(
            current_hidden_layer_sizes == first_hidden_layer_sizes
            for current_hidden_layer_sizes in self.component_config[
                HIDDEN_LAYERS_SIZES
            ].values().attr
           )
```

```py {data-mdtest="snapshot"}
# --- stable
def indentation_matching_for_loop_in_preview():
    if make_this:
        if more_nested_because_line_length:
            identical_hidden_layer_sizes = all(
                current_hidden_layer_sizes == first_hidden_layer_sizes
                for current_hidden_layer_sizes in self.component_config[
                    HIDDEN_LAYERS_SIZES
                ]
                .values()
                .attr
            )

# --- preview
def indentation_matching_for_loop_in_preview():
    if make_this:
        if more_nested_because_line_length:
            identical_hidden_layer_sizes = all(
                current_hidden_layer_sizes == first_hidden_layer_sizes
                for current_hidden_layer_sizes in self
                .component_config[HIDDEN_LAYERS_SIZES]
                .values()
                .attr
            )
```

An assignment expression can introduce a chain in the middle of a line, too. In preview we break
after `cursor` and align `.execute` with the start of `names :=`.

```py
def indentation_matching_walrus_in_preview():
    if make_this:
        if more_nested_because_line_length:
            with self.read_ctx(book_type) as cursor:
                if (entry_count := len(names := cursor.execute(
                    'SELECT name FROM address_book WHERE address=?',
                    (address,),
                ).fetchall().some_attr)) == 0 or len(set(names)) > 1:
                    return
```

```py {data-mdtest="snapshot"}
# --- stable
def indentation_matching_walrus_in_preview():
    if make_this:
        if more_nested_because_line_length:
            with self.read_ctx(book_type) as cursor:
                if (
                    entry_count := len(
                        names := cursor.execute(
                            "SELECT name FROM address_book WHERE address=?",
                            (address,),
                        )
                        .fetchall()
                        .some_attr
                    )
                ) == 0 or len(set(names)) > 1:
                    return

# --- preview
def indentation_matching_walrus_in_preview():
    if make_this:
        if more_nested_because_line_length:
            with self.read_ctx(book_type) as cursor:
                if (
                    entry_count := len(
                        names := cursor
                        .execute(
                            "SELECT name FROM address_book WHERE address=?",
                            (address,),
                        )
                        .fetchall()
                        .some_attr
                    )
                ) == 0 or len(set(names)) > 1:
                    return
```

## Parenthesized roots

The parentheses around the first name tell us where to make the first break. We wrap the whole
chain so we can split it before the dots.

```py
x = (aaaaaaaaaaaaaaaaaaaaaa).bbbbbbbbbbbbbbbbbbb.cccccccccccccccccccccccc().dddddddddddddddddddddddd().eeeeeeeeeeee
```

```py {data-mdtest="snapshot"}
x = (
    (aaaaaaaaaaaaaaaaaaaaaa)
    .bbbbbbbbbbbbbbbbbbb.cccccccccccccccccccccccc()
    .dddddddddddddddddddddddd()
    .eeeeeeeeeeee
)
```

## Calling or indexing the parenthesized expression

```toml
line-width = 20
```

When the dot immediately follows `(obj)`, we break there and keep `.data.filter()` together.
With a call or subscript after `(obj)`, preview also breaks before `.filter()`.

```py
x = (obj).data.filter().agg()
x = (obj)().data.filter().agg()
x = (obj)[0].data.filter().agg()
```

```py {data-mdtest="snapshot"}
# --- stable
x = (
    (obj)
    .data.filter()
    .agg()
)
x = (
    (obj)()
    .data.filter()
    .agg()
)
x = (
    (obj)[0]
    .data.filter()
    .agg()
)

# --- preview
x = (
    (obj)
    .data.filter()
    .agg()
)
x = (
    (obj)()
    .data
    .filter()
    .agg()
)
x = (
    (obj)[0]
    .data
    .filter()
    .agg()
)
```
