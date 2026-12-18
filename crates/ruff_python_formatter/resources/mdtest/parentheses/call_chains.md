# Parentheses around call chains

A chain can break before a dot when it’s inside parentheses. In preview we can also break
before the first method call.

## Raising an exception from a call

```py
raise OsError("") from a.aaaaa(
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
).a(aaaa)
```

```py
raise OsError(
    "sökdjffffsldkfjlhsakfjhalsökafhsöfdahsödfjösaaksjdllllllllllllll"
) from a.aaaaa(
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
).a(
    aaaa
)
```

```snapshot
raise OsError(
    "sökdjffffsldkfjlhsakfjhalsökafhsöfdahsödfjösaaksjdllllllllllllll"
) from a.aaaaa(
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
).a(aaaa)
```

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

```snapshot
--- preview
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

```snapshot
--- preview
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

```py
b1 = (
    session.query(models.Customer.id)
    .filter(
        models.Customer.account_id == account_id, models.Customer.email == email_address
    )
    .count()
)
```

```snapshot
--- preview
b1 = (
    session
    .query(models.Customer.id)
    .filter(
        models.Customer.account_id == account_id, models.Customer.email == email_address
    )
    .count()
)
```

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

```snapshot
--- preview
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

```snapshot
--- preview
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

```snapshot
--- stable
d11 = x.e().e().e()  #
d12 = x.e().e().e()  #
d13 = (
    x.e()  #
    .e()
    .e()
)

--- preview
d11 = x.e().e().e()  #
d12 = x.e().e().e()  #
d13 = (
    x
    .e()  #
    .e()
    .e()
)
```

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

```snapshot
--- preview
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

```snapshot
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

```py
g1 = (
    queryset.distinct().order_by(field.name).values_list(field_name_flat_long_long=True)
)
```

## Chains inside larger expressions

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

```py
if True:
    (alias).filter(content_typeold_content_type).update(
        content_typenew_contesadfasfdant_type
    )
```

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

```py
max_message_id = (
    Message.objects.filter(recipient=recipient).order_by("id").reverse()[0].id
)

max_message_id = (
    Message.objects.filter(recipient=recipient).order_by("id").reverse()[0].id()
)
```

## Parenthesized calls

```py
(
    (
        df1_aaaaaaaaaaaa.merge()
    )
    .groupby(1,)
    .sum()
)
```

```snapshot
(
    (df1_aaaaaaaaaaaa.merge())
    .groupby(
        1,
    )
    .sum()
)
```

```py
(
    ( # foo
        df1_aaaaaaaaaaaa.merge()
    )
    .groupby(1,)
    .sum()
)
```

```snapshot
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

```py
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(1,)
    )
    .sum()
)
```

```snapshot
(
    (
        df1_aaaaaaaaaaaa.merge().groupby(
            1,
        )
    ).sum()
)
```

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

```snapshot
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

```snapshot
--- stable
(
    (
        df1_aaaaaaaaaaaa.merge()
        .groupby(
            1,
        )
        .bar()
    ).sum()
)

--- preview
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

```snapshot
--- stable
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

--- preview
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

The name `pl` could refer to a module or an object. In preview, the chain can break before the
first method call in either case.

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

```snapshot
--- preview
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

```snapshot
--- stable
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

--- preview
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

```snapshot
--- stable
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

--- preview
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

```py
x = (aaaaaaaaaaaaaaaaaaaaaa).bbbbbbbbbbbbbbbbbbb.cccccccccccccccccccccccc().dddddddddddddddddddddddd().eeeeeeeeeeee
```

```snapshot
x = (
    (aaaaaaaaaaaaaaaaaaaaaa)
    .bbbbbbbbbbbbbbbbbbb.cccccccccccccccccccccccc()
    .dddddddddddddddddddddddd()
    .eeeeeeeeeeee
)
```
