# Lambda expressions

## Comments around a lambda

```py
# Leading
lambda x: x  # Trailing
# Trailing

# Leading
lambda x, y: x  # Trailing
# Trailing
```

In the first example the comma after the colon makes the lambda an element of a tuple. In the
second, the commas around `/` are part of the parameter list.

```py
# Leading
lambda x, y: x, y  # Trailing
# Trailing

# Leading
lambda x, /, y: x  # Trailing
# Trailing
```

With nested lambdas the innermost body can be a single name or a tuple. The surrounding comments
stay outside the entire expression.

```py
# Leading
lambda x: lambda y: lambda z: x  # Trailing
# Trailing

# Leading
lambda x: lambda y: lambda z: (x, y, z)  # Trailing
# Trailing
```

The tuple in the innermost body fits on one line. All three comments stay outside the lambda
body.

```py
# Leading
lambda x: lambda y: lambda z: (
    x,
    y,
z)  # Trailing
# Trailing
```

```py {data-mdtest="snapshot"}
# Leading
lambda x: lambda y: lambda z: (x, y, z)  # Trailing
# Trailing
```

With more elements the tuple still fits beside `lambda z`, but we need a separate line for each
enclosing lambda. The trailing comment follows the outermost closing parenthesis.

```py
# Leading
lambda x: lambda y: lambda z: (
    x,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
z)  # Trailing
# Trailing
```

```py {data-mdtest="snapshot"}
# Leading
lambda x: (
    lambda y: (
        lambda z: (x, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, z)
    )
)  # Trailing
# Trailing
```

With no parameters we move the comment after `lambda` to the opening parenthesis of the body.
Between parameters we move the comma up before the comment instead.

```py
a = (
    lambda  # Dangling
           : 1
)

a = (
    lambda x # Dangling
    , y: 1
)
```

```py {data-mdtest="snapshot"}
a = lambda: (  # Dangling
    1
)

a = (
    lambda x,  # Dangling
    y: 1
)
```

In the first example the comment belongs to the empty tuple in the body. In the second, the
comma after the body belongs to `f`'s parameter list. Neither belongs to the lambda's
parameters. We never insert a trailing comma before a lambda's colon.

```py
(lambda:(#
),)

def f(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = lambda x: y,
):
    pass
```

```py {data-mdtest="snapshot"}
(
    lambda: (  #
    ),
)


def f(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = lambda x: (
        y
    ),
):
    pass
```

A comma immediately before `:` belongs to the lambda's parameter list. We keep it even when the
last parameter is `*args` or `**kwds`.

```py
a = lambda b,: 0

lambda a,: 0
lambda *args,: 0
lambda **kwds,: 0
lambda a, *args,: 0
lambda a, **kwds,: 0
lambda *args, b,: 0
lambda *, b,: 0
lambda *args, **kwds,: 0
lambda a, *args, b,: 0
lambda a, *, b,: 0
lambda a, *args, **kwds,: 0
lambda *args, b, **kwds,: 0
lambda *, b, **kwds,: 0
```

A trailing comma after `**kwds` stays in place with either a named or a bare `*`. The
positional-only separator `/` can come last or be followed by another parameter.

```py
lambda a, *args, b, **kwds,: 0
lambda a, *, b, **kwds,: 0
lambda a, /: a
lambda a, /, c: a
```

## Comments before the colon

With no parameters, we can put the colon directly after `lambda`. To keep the comment after the
colon, we wrap the body and place the comment beside its opening parenthesis.

```py
(
    lambda
    : # 3
     None
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (  # 3
        None
    )
)
```

A comment on its own line before the colon moves inside the body, just above `None`.

```py
(
    lambda
    # 3
    : None
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (
        # 3
        None
    )
)
```

With comments on both sides of the colon, we keep all four in order before `None`. The final
comment follows the closing parenthesis of the body.

```py
(
    lambda  # 1
    # 2
    : # 3
    # 4
    None # 5
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (  # 1
        # 2
        # 3
        # 4
        None
    )  # 5
)
```

With a parameter, the comment can stay between `lambda` and `*x`.

```py
(
    lambda
    # comment
    *x: x
)
```

Both starred parameters fit on the same line below the comment.

```py
(
    lambda
    # comment
    *x,
    **y: x
)
```

```py {data-mdtest="snapshot"}
(
    lambda
    # comment
    *x, **y: x
)
```

We move a comment between `*` and `x` above `*x`, even when it starts on the same line as `*`.
The comment after the colon goes inside the parentheses around the body.

```py
(
    lambda
    # comment 1
    *
    # comment 2
    x:
    # comment 3
    x
)

(
    lambda # comment 1
    * # comment 2
    x: # comment 3
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda
    # comment 1
    # comment 2
    *x: (
        # comment 3
        x
    )
)

(
    lambda  # comment 1
    # comment 2
    *x: (  # comment 3
        x
    )
)
```

We can remove a backslash either before the colon or between `*` and the parameter name.

```py
lambda *x\
    :x

(
    lambda
    # comment
    *\
        x: x
)
```

```py {data-mdtest="snapshot"}
lambda *x: x

(
    lambda
    # comment
    *x: x
)
```

A comment after the colon ends up beside the opening parenthesis of the body, whether that
parenthesis was already there or we added it.

```py
lambda: ( # comment
    x)

(
    lambda:  # comment
    x
)
```

```py {data-mdtest="snapshot"}
lambda: (  # comment
    x
)

(
    lambda: (  # comment
        x
    )
)
```

When the comment starts on its own line below the colon, we keep it on its own line above `x`.

```py
(
    lambda:
    # comment
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (
        # comment
        x
    )
)
```

With no parameters, a comment before the colon moves into the body. A comment beside `lambda`
follows the opening parenthesis, while a comment on its own line stays above `x`.

```py
(
    lambda  # comment
    :
    x
)

(
    lambda
    # comment
    :
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (  # comment
        x
    )
)

(
    lambda: (
        # comment
        x
    )
)
```

When both the colon and the opening parenthesis have trailing comments, we put both comments
after the parenthesis in source order.

```py
(
    lambda:  # comment
    (  # comment
        x
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (  # comment  # comment
        x
    )
)
```

The first two comments introduce the parameter. We move the colon up beside `x` and keep the
next four comments inside the body’s parentheses.

```py
(
    lambda  # 1
    # 2
    x  # 3
    # 4
    :  # 5
    # 6
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda  # 1
    # 2
    x: (  # 3
        # 4
        # 5
        # 6
        x
    )
)
```

Adding a second parameter leaves `# 3` and `# 4` between the two parameters. Only `# 5` and
`# 6` introduce the body.

```py
(
    lambda  # 1
    # 2
    x,  # 3
    # 4
    y
    :  # 5
    # 6
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda  # 1
    # 2
    x,  # 3
    # 4
    y: (  # 5
        # 6
        x
    )
)
```

A comment between parameters keeps them on separate lines. We can still put `x` beside `lambda`
and the body beside `y`.

```py
(
    lambda
    x,
    # comment
    y:
    z
)
```

```py {data-mdtest="snapshot"}
(
    lambda x,
    # comment
    y: z
)
```

## Comments in assigned lambda bodies

```toml
line-width = 24
```

The comment moves to the opening parenthesis of the body. We break before `lambda` to
leave room for it.

```py
long_name = (
    lambda:  # note
        1
)
```

```py {data-mdtest="snapshot"}
long_name = (
    lambda: (  # note
        1
    )
)
```

We also leave room for a comment on the opening bracket of an empty list.

```py
long_name = (
    lambda: [  # note
    ]
)
```

When a comment separates the colon from the opening parenthesis, the line break after
the colon requires parentheses around the entire lambda.

```py
fn = (
    lambda:
    # before the body
    (  # body
        x  # the default value
    )
)
```

We move the parentheses from the body to the entire lambda. Without them, the next
pass would treat the comment after `f(x)` as a trailing comment on the assignment.

```py
fn = lambda: (
    f(x)  # return the default value
)
```

```py {data-mdtest="snapshot"}
fn = (
    lambda: f(
        x
    )  # return the default value
)
```

## Comments in lambdas inside larger expressions

```toml
line-width = 24
```

Moving the leading comment inside the body parentheses leaves the comment on the
list item in place. We keep the parentheses around the lambda on the next pass.

```py
assert (lambda:
    # before
    [x  # use the name
    ]
)
```

```py {data-mdtest="snapshot"}
assert (
    lambda: (
        # before
        [
            x  # use the name
        ]
    )
)
```

The comment after the call moves to the opening bracket of the subscript.

```py
key = key or (lambda x: f(x)  # use the name
    [0])
```

```py {data-mdtest="snapshot"}
key = (
    key
    or (
        lambda x: f(
            x
        )[  # use the name
            0
        ]
    )
)
```

Joining the strings changes where the subscript can break. The comment on the index
affects the indentation of the lambda even when it is nested in a list.

```py
assert a == [(lambda: "a" "b"[i  # offset
])]
```

```py {data-mdtest="snapshot"}
assert (
    a
    == [
        (
            lambda: (
                "ab"[
                    i  # offset
                ]
            )
        )
    ]
)
```

## Comments around the body

When we wrap the sum, the comment after `z` moves to the closing parenthesis of `lambda y`'s
body. The second comment stays one level further out.

```py
# Leading
lambda x: (
    lambda y: lambda z: x
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + y
                        + z  # Trailing
)  # Trailing
```

```py {data-mdtest="snapshot"}
# Leading
lambda x: (
    lambda y: (
        lambda z: (
            x
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + y
            + z
        )
    )  # Trailing
)  # Trailing
```

The list in the innermost lambda has its own brackets to break inside. We wrap each of the two
enclosing lambda bodies in parentheses.

```py
# Leading
lambda x: lambda y: lambda z: [
    x,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    y,
    z
] # Trailing
# Trailing
```

```py {data-mdtest="snapshot"}
# Leading
lambda x: (
    lambda y: (
        lambda z: [
            x,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            y,
            z,
        ]
    )
)  # Trailing
# Trailing
```

There's nowhere to add parentheses around the lambda parameters. We keep them on one line even
when the default value makes that line too long, and wrap just the body.

```py
lambda self, araa, kkkwargs=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs), e=1, f=2, g=2: d
```

```py {data-mdtest="snapshot"}
lambda self, araa, kkkwargs=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs), e=1, f=2, g=2: (
    d
)
```

Regression test for [#8179](https://github.com/astral-sh/ruff/issues/8179).

```py
def a():
    return b(
        c,
        d,
        e,
        f=lambda self, *args, **kwargs: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(
            *args, **kwargs
        ),
    )
```

```py {data-mdtest="snapshot"}
def a():
    return b(
        c,
        d,
        e,
        f=lambda self, *args, **kwargs: (
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs)
        ),
    )
```

A surrounding call would allow breaks between the parameters. Without intervening comments we
still keep them together, even on an overlong line. The call's next keyword argument, `g`,
starts on its own line.

```py
def a():
    return b(
        c,
        d,
        e,
        f=lambda self, araa, kkkwargs,aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
                 args,kwargs,
                 e=1, f=2, g=2: d,
        g = 10
    )
```

```py {data-mdtest="snapshot"}
def a():
    return b(
        c,
        d,
        e,
        f=lambda self, araa, kkkwargs, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, args, kwargs, e=1, f=2, g=2: (
            d
        ),
        g=10,
    )
```

Adding `+ 1` makes the body a sum. The entire sum fits on an indented line once we wrap it in
parentheses.

```py
def a():
    return b(
        c,
        d,
        e,
        f=lambda self, *args, **kwargs: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(
            *args, **kwargs
        ) + 1,
    )
```

```py {data-mdtest="snapshot"}
def a():
    return b(
        c,
        d,
        e,
        f=lambda self, *args, **kwargs: (
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
        ),
    )
```

## Long lambda expressions

In this [example from the ecosystem](https://github.com/astral-sh/ruff/pull/21385), the
assignment and the lambda's parameter list fit together. Only the conditional expression in
the body needs parentheses to break before `if` and `else`.

```py
class C:
    def foo():
        mock_service.return_value.bucket.side_effect = lambda name: (
            source_bucket
            if name == source_bucket_name
            else storage.Bucket(mock_service, destination_bucket_name)
        )
```

A long dictionary key leaves little room for the lambda. We wrap its conditional body so that it
fits on the next line.

```py
class C:
	function_dict: Dict[Text, Callable[[CRFToken], Any]] = {
        CRFEntityExtractorOptions.POS2: lambda crf_token: crf_token.pos_tag[:2]
        if crf_token.pos_tag is not None
        else None,
	}
```

```py {data-mdtest="snapshot"}
class C:
    function_dict: Dict[Text, Callable[[CRFToken], Any]] = {
        CRFEntityExtractorOptions.POS2: lambda crf_token: (
            crf_token.pos_tag[:2] if crf_token.pos_tag is not None else None
        ),
    }
```

The lambda in `re.sub` fits on one line with both other arguments. In the indented `return` we
move the parentheses from the whole lambda to its body.

```py
name = re.sub(r"[^\x21\x23-\x5b\x5d-\x7e]...............", lambda m: f"\\{m.group(0)}", p["name"])

def foo():
    if True:
        if True:
            return (
                lambda x: np.exp(cs(np.log(x.to(u.MeV).value))) * u.MeV * u.cm**2 / u.g
            )
```

```py {data-mdtest="snapshot"}
name = re.sub(
    r"[^\x21\x23-\x5b\x5d-\x7e]...............", lambda m: f"\\{m.group(0)}", p["name"]
)


def foo():
    if True:
        if True:
            return lambda x: (
                np.exp(cs(np.log(x.to(u.MeV).value))) * u.MeV * u.cm**2 / u.g
            )
```

The annotation leaves little room after the colon of the lambda. Moving the body to its own line
lets us keep both sides of `or` together.

```py
class C:
    _is_recognized_dtype: Callable[[DtypeObj], bool] = lambda x: lib.is_np_dtype(
        x, "M"
    ) or isinstance(x, DatetimeTZDtype)
```

```py {data-mdtest="snapshot"}
class C:
    _is_recognized_dtype: Callable[[DtypeObj], bool] = lambda x: (
        lib.is_np_dtype(x, "M") or isinstance(x, DatetimeTZDtype)
    )
```

At this indentation even the name before the opening bracket or parenthesis is too long to
follow the lambda parameters. The subscript fits on the next line, but the call still expands.

```py
class C:
    def foo():
        if True:
            transaction_count = self._query_txs_for_range(
                get_count_fn=lambda from_ts, to_ts, _chain_id=chain_id: db_evmtx.count_transactions_in_range(
                    chain_id=_chain_id,
                    from_ts=from_ts,
                    to_ts=to_ts,
                ),
            )

            transaction_count = self._query_txs_for_range(
                get_count_fn=lambda from_ts, to_ts, _chain_id=chain_id: db_evmtx.count_transactions_in_range[_chain_id, from_ts, to_ts],
            )
```

```py {data-mdtest="snapshot"}
class C:
    def foo():
        if True:
            transaction_count = self._query_txs_for_range(
                get_count_fn=lambda from_ts, to_ts, _chain_id=chain_id: (
                    db_evmtx.count_transactions_in_range(
                        chain_id=_chain_id,
                        from_ts=from_ts,
                        to_ts=to_ts,
                    )
                ),
            )

            transaction_count = self._query_txs_for_range(
                get_count_fn=lambda from_ts, to_ts, _chain_id=chain_id: (
                    db_evmtx.count_transactions_in_range[_chain_id, from_ts, to_ts]
                ),
            )
```

We move the parentheses from the lambda to the multiline f-string without changing the
indentation of the SQL inside it.

```py
def ddb():
    sql = (
        lambda var, table, n=N: f"""
        CREATE TABLE {table} AS
        SELECT ROW_NUMBER() OVER () AS id, {var}
        FROM (
            SELECT {var}
            FROM RANGE({n}) _ ({var})
            ORDER BY RANDOM()
        )
        """
    )
```

```py {data-mdtest="snapshot"}
def ddb():
    sql = lambda var, table, n=N: (
        f"""
        CREATE TABLE {table} AS
        SELECT ROW_NUMBER() OVER () AS id, {var}
        FROM (
            SELECT {var}
            FROM RANGE({n}) _ ({var})
            ORDER BY RANDOM()
        )
        """
    )
```

The first two comments keep the parentheses around the whole lambda. We add a second pair for
the comments introducing the sum.

```py
long_assignment_target.with_attribute.and_a_slice[with_an_index] = ( # 1
    # 2
    lambda x, y, z: # 3
    # 4
    x + y + z # 5
    # 6
)
```

```py {data-mdtest="snapshot"}
long_assignment_target.with_attribute.and_a_slice[with_an_index] = (  # 1
    # 2
    lambda x, y, z: (  # 3
        # 4
        x + y + z
    )  # 5
    # 6
)
```

Without those comments, both inputs give the same layout. Only the sum needs parentheses.

```py
long_assignment_target.with_attribute.and_a_slice[with_an_index] = (
    lambda x, y, z: x + y + z
)

long_assignment_target.with_attribute.and_a_slice[with_an_index] = lambda x, y, z: x + y + z
```

```py {data-mdtest="snapshot"}
long_assignment_target.with_attribute.and_a_slice[with_an_index] = lambda x, y, z: (
    x + y + z
)

long_assignment_target.with_attribute.and_a_slice[with_an_index] = lambda x, y, z: (
    x + y + z
)
```

When unpacking two lambdas, we wrap the tuple and give each lambda a line. In the augmented
assignment we wrap just the body and break inside the call.

```py
very_long_variable_name_x, very_long_variable_name_y = lambda a: a + some_very_long_expression, lambda b: b * another_very_long_expression_here

very_long_variable_name_for_result += lambda x: very_long_function_call_that_should_definitely_be_parenthesized_now(x, more_args, additional_parameters)
```

```py {data-mdtest="snapshot"}
very_long_variable_name_x, very_long_variable_name_y = (
    lambda a: a + some_very_long_expression,
    lambda b: b * another_very_long_expression_here,
)

very_long_variable_name_for_result += lambda x: (
    very_long_function_call_that_should_definitely_be_parenthesized_now(
        x, more_args, additional_parameters
    )
)
```

Even at this indentation the opening parenthesis of the call fits after the lambda parameters.
We can put the keyword arguments on separate lines without wrapping the body.

```py
if 1:
    if 2:
        if 3:
            if self.location in EVM_EVMLIKE_LOCATIONS and database is not None:
                exported_dict["notes"] = EVM_ADDRESS_REGEX.sub(
                    repl=lambda matched_address: self._maybe_add_label_with_address(
                        database=database,
                        matched_address=matched_address,
                    ),
                    string=exported_dict["notes"],
                )
```

The lambda is the first argument to `filter`. We can break inside the call in its body and keep
the second argument to `filter` separate.

```py
class C:
    def f():
        return dict(
            filter(
                lambda intent_response: self.is_retrieval_intent_response(
                    intent_response
                ),
                self.responses.items(),
            )
        )
```

The chain ending in `.cast(dt.date)` fits after the colon. With one call to `.between(...)` we
wrap the lambda body in parentheses. With two we also split the chain. In preview the first
break comes before `.timestamp`.

```py
@pytest.mark.parametrize(
    "op",
    [
        # Not fluent
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01")
            ),
        ),
        # These four are fluent and fit on one line inside the parenthesized
        # lambda body
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01").cast(dt.date)
            ),
        ),
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
            ),
        ),
        param(lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date)),
        param(lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)),
        # This is too long on one line in the lambda body and gets wrapped
        # inside the body.
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01").cast(dt.date).between(left, right).between(left, right)
            ),
        ),
    ],
)
def test_string_temporal_compare_between(con, op, left, right): ...
```

```py {data-mdtest="snapshot"}
# --- stable
@pytest.mark.parametrize(
    "op",
    [
        # Not fluent
        param(
            lambda left, right: ibis.timestamp("2017-04-01"),
        ),
        # These four are fluent and fit on one line inside the parenthesized
        # lambda body
        param(
            lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date),
        ),
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
            ),
        ),
        param(lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date)),
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
            )
        ),
        # This is too long on one line in the lambda body and gets wrapped
        # inside the body.
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01")
                .cast(dt.date)
                .between(left, right)
                .between(left, right)
            ),
        ),
    ],
)
def test_string_temporal_compare_between(con, op, left, right): ...

# --- preview
@pytest.mark.parametrize(
    "op",
    [
        # Not fluent
        param(
            lambda left, right: ibis.timestamp("2017-04-01"),
        ),
        # These four are fluent and fit on one line inside the parenthesized
        # lambda body
        param(
            lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date),
        ),
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
            ),
        ),
        param(lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date)),
        param(
            lambda left, right: (
                ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
            )
        ),
        # This is too long on one line in the lambda body and gets wrapped
        # inside the body.
        param(
            lambda left, right: (
                ibis
                .timestamp("2017-04-01")
                .cast(dt.date)
                .between(left, right)
                .between(left, right)
            ),
        ),
    ],
)
def test_string_temporal_compare_between(con, op, left, right): ...
```

The parentheses here enclose the lambda as a list element. We can break inside
`MetricValue(...)` without adding a second pair around the body.

```py
[
    (
        lambda eval_df, _: MetricValue(
            scores=eval_df["prediction"].tolist(),
            aggregate_results={"prediction_sum": sum(eval_df["prediction"])},
        )
    ),
]
```

## Parentheses around the body

We can break inside the brackets of the list. The sum has no delimiters of its own, so we
add parentheses around the body to move it below the parameter list.

```py
lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: [xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz]

lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: xxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyy + zzzzzzzzzzzzzzzzzzzz
```

```py {data-mdtest="snapshot"}
lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: [
    xxxxxxxxxxxxxxxxxxxx,
    yyyyyyyyyyyyyyyyyyyy,
    zzzzzzzzzzzzzzzzzzzz,
]

lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: (
    xxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyy + zzzzzzzzzzzzzzzzzzzz
)
```

We drop the parentheses around the two short sums. In `mapper` we can break inside the subscript
and keep the conditional expression on one line.

```py
lambda xxxxxxxxxxxxxxxxxxxx: (xxxxxxxxxxxxxxxxxxxx + 1)

mapper = lambda x: dict_with_default[np.nan if isinstance(x, float) and np.isnan(x) else x]

lambda x, y, z: (
    x + y + z
)
```

```py {data-mdtest="snapshot"}
lambda xxxxxxxxxxxxxxxxxxxx: xxxxxxxxxxxxxxxxxxxx + 1

mapper = lambda x: dict_with_default[
    np.nan if isinstance(x, float) and np.isnan(x) else x
]

lambda x, y, z: x + y + z
```

A comment between the sum and the closing parenthesis keeps the body parenthesized, whether the
comment follows the sum on the same line or starts a new one.

```py
lambda x, y, z: (
    x + y + z
    # trailing body
)

lambda x, y, z: (
    x + y + z  # trailing eol body
)
```

A comment after the closing parenthesis belongs to the lambda, so we can remove the parentheses.
A leading comment inside the body keeps them in place.

```py
lambda x, y, z: (
    x + y + z
) # trailing lambda

lambda x, y, z: (
    # leading body
    x + y + z
)
```

```py {data-mdtest="snapshot"}
lambda x, y, z: x + y + z  # trailing lambda

lambda x, y, z: (
    # leading body
    x + y + z
)
```

A comment on the opening parenthesis also keeps it in place. In the conditional expression, the
comment after `source_bucket` forces a break before `if`.

```py
lambda x, y, z: (  # leading eol body
    x + y + z
)

(
    lambda name:
    source_bucket  # trailing eol comment
    if name == source_bucket_name
    else storage.Bucket(mock_service, destination_bucket_name)
)
```

```py {data-mdtest="snapshot"}
lambda x, y, z: (  # leading eol body
    x + y + z
)

(
    lambda name: (
        source_bucket  # trailing eol comment
        if name == source_bucket_name
        else storage.Bucket(mock_service, destination_bucket_name)
    )
)
```

A comment above `source_bucket` introduces the whole conditional. We put it inside the new
parentheses around the body.

```py
(
    lambda name:
    # dangling header comment
    source_bucket
    if name == source_bucket_name
    else storage.Bucket(mock_service, destination_bucket_name)
)
```

```py {data-mdtest="snapshot"}
(
    lambda name: (
        # dangling header comment
        source_bucket
        if name == source_bucket_name
        else storage.Bucket(mock_service, destination_bucket_name)
    )
)
```

Assigning the same lambda to `x` lets us drop the outer parentheses. We still need the inner
pair for the comment.

```py
x = (
    lambda name:
    # dangling header comment
    source_bucket
    if name == source_bucket_name
    else storage.Bucket(mock_service, destination_bucket_name)
)
```

```py {data-mdtest="snapshot"}
x = lambda name: (
    # dangling header comment
    source_bucket
    if name == source_bucket_name
    else storage.Bucket(mock_service, destination_bucket_name)
)
```

Here the body already has parentheses. We move the opening parenthesis up between the colon and
the comment.

```py
(
    lambda name: # dangling header comment
    (
        source_bucket
        if name == source_bucket_name
        else storage.Bucket(mock_service, destination_bucket_name)
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda name: (  # dangling header comment
        source_bucket
        if name == source_bucket_name
        else storage.Bucket(mock_service, destination_bucket_name)
    )
)
```

The call has its own parentheses, but they start after the function name. We add a pair around
the whole call to keep the comment beside the colon.

```py
(
    lambda from_ts, to_ts, _chain_id=chain_id:  # dangling eol header comment
    db_evmtx.count_transactions_in_range(
        chain_id=_chain_id,
        from_ts=from_ts,
        to_ts=to_ts,
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda from_ts, to_ts, _chain_id=chain_id: (  # dangling eol header comment
        db_evmtx.count_transactions_in_range(
            chain_id=_chain_id,
            from_ts=from_ts,
            to_ts=to_ts,
        )
    )
)
```

If the comment starts on its own line, we indent it with the call inside the new parentheses.

```py
(
    lambda from_ts, to_ts, _chain_id=chain_id:
    # dangling header comment before call
    db_evmtx.count_transactions_in_range(
        chain_id=_chain_id,
        from_ts=from_ts,
        to_ts=to_ts,
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda from_ts, to_ts, _chain_id=chain_id: (
        # dangling header comment before call
        db_evmtx.count_transactions_in_range(
            chain_id=_chain_id,
            from_ts=from_ts,
            to_ts=to_ts,
        )
    )
)
```

The comment introduces the entire chain. Once we put the body on its own line, all three calls
fit together.

```py
(
    lambda left, right:
    # comment
    ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
)
```

```py {data-mdtest="snapshot"}
(
    lambda left, right: (
        # comment
        ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
    )
)
```

Moving the comment after `.timestamp(...)` forces a break before `.cast`. In preview we also
break before `.timestamp`.

```py
(
    lambda left, right:
    ibis.timestamp("2017-04-01")  # comment
    .cast(dt.date)
    .between(left, right)
)
```

```py {data-mdtest="snapshot"}
# --- stable
(
    lambda left, right: (
        ibis.timestamp("2017-04-01")  # comment
        .cast(dt.date)
        .between(left, right)
    )
)

# --- preview
(
    lambda left, right: (
        ibis
        .timestamp("2017-04-01")  # comment
        .cast(dt.date)
        .between(left, right)
    )
)
```

We need parentheses outside the list because the comment comes before the opening bracket. All
three elements still fit on one line.

```py
(
    lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy:
    # comment
    [xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz]
)
```

```py {data-mdtest="snapshot"}
(
    lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy: (
        # comment
        [xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz]
    )
)
```

A dictionary with a trailing comma stays expanded inside the parentheses we add for the comment.

```py
(
    lambda x, y:
    # comment
    {
        "key": x,
        "another": y,
    }
)
```

```py {data-mdtest="snapshot"}
(
    lambda x, y: (
        # comment
        {
            "key": x,
            "another": y,
        }
    )
)
```

We keep the comment outside the tuple’s own parentheses. The tuple itself fits on one line.

```py
(
    lambda x, y:
    # comment
    (
        x,
        y,
        z
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda x, y: (
        # comment
        (x, y, z)
    )
)
```

With the comment above the subscript, we wrap the whole body. The conditional expression then
fits between the brackets on the same line.

```py
(
    lambda x:
    # comment
    dict_with_default[np.nan if isinstance(x, float) and np.isnan(x) else x]
)
```

```py {data-mdtest="snapshot"}
(
    lambda x: (
        # comment
        dict_with_default[np.nan if isinstance(x, float) and np.isnan(x) else x]
    )
)
```

A comment inside the brackets lets us break there instead. We can keep the opening bracket on
the line with the lambda parameters.

```py
(
    lambda from_ts, to_ts, _chain_id=chain_id:
    db_evmtx.count_transactions_in_range[
        # comment
        _chain_id, from_ts, to_ts
    ]
)
```

```py {data-mdtest="snapshot"}
(
    lambda from_ts, to_ts, _chain_id=chain_id: db_evmtx.count_transactions_in_range[
        # comment
        _chain_id, from_ts, to_ts
    ]
)
```

A comment after `lambda` can share its line or sit just above `*args`. Both parameters still fit
together, with the sum on the next line.

```py
(
    lambda
    # comment
    *args, **kwargs:
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)

(
    lambda  # comment
    *args, **kwargs:
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)
```

```py {data-mdtest="snapshot"}
(
    lambda
    # comment
    *args, **kwargs: (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)

(
    lambda  # comment
    *args, **kwargs: (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)
```

Comments before the parameters stay above them. The comment after the colon moves inside the
opening parenthesis of the body, even when it's the only other comment.

```py
(
    lambda  # comment 1
    # comment 2
    *args, **kwargs: # comment 3
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)

(
    lambda  # comment 1
    *args, **kwargs: # comment 3
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)
```

```py {data-mdtest="snapshot"}
(
    lambda  # comment 1
    # comment 2
    *args, **kwargs: (  # comment 3
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)

(
    lambda  # comment 1
    *args, **kwargs: (  # comment 3
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)
```

The body already has comments on both sides of its opening parenthesis. We leave `# comment 1`
outside and break before `+ 1` inside.

```py
(
    lambda *args, **kwargs:
    # comment 1
    ( # comment 2
        # comment 3
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1 # comment 4
        # comment 5
    ) # comment 6
)
```

```py {data-mdtest="snapshot"}
(
    lambda *args, **kwargs:
    # comment 1
    (  # comment 2
        # comment 3
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs)
        + 1  # comment 4
        # comment 5
    )  # comment 6
)
```

Here the opening parenthesis belongs to the call. We add a pair around the sum, enclosing the
first comment but leaving the last two outside.

```py
(
    lambda *brgs, **kwargs:
    # comment 1
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa( # comment 2
        # comment 3
        *brgs, **kwargs) + 1 # comment 4
    # comment 5
)
```

```py {data-mdtest="snapshot"}
(
    lambda *brgs, **kwargs: (
        # comment 1
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(  # comment 2
            # comment 3
            *brgs,
            **kwargs,
        )
        + 1
    )  # comment 4
    # comment 5
)
```

The comment after the colon follows the opening parenthesis of the body, whether we add that
parenthesis or reuse an existing one.

```py
(
    lambda *crgs, **kwargs: # comment 1
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*crgs, **kwargs) + 1
)

(
    lambda *drgs, **kwargs: # comment 1
    (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*drgs, **kwargs) + 1
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda *crgs, **kwargs: (  # comment 1
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*crgs, **kwargs) + 1
    )
)

(
    lambda *drgs, **kwargs: (  # comment 1
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*drgs, **kwargs) + 1
    )
)
```

We move the comments after `*` and `**` above their respective parameters. The comments on
either side of the colon end up together after the opening parenthesis.

```py
(
    lambda * # comment 1
    ergs, **
    # comment 2
    kwargs # comment 3
    : # comment 4
    (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*ergs, **kwargs) + 1
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda
    # comment 1
    *ergs,
    # comment 2
    **kwargs: (  # comment 3  # comment 4
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*ergs, **kwargs) + 1
    )
)
```

The comments between `left` and `right` force separate lines for the parameters. The last two
comments introduce the body, where the entire chain fits on one line.

```py
(
    lambda  # 1
    # 2
    left,  # 3
    # 4
    right:  # 5
    # 6
    ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
)
```

```py {data-mdtest="snapshot"}
(
    lambda  # 1
    # 2
    left,  # 3
    # 4
    right: (  # 5
        # 6
        ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
    )
)
```

Each nested lambda has its own comments. We keep each comment inside the parentheses of the body
it introduces.

```py
(
    lambda x:  # outer comment 1
    (
        lambda y:  # inner comment 1
        # inner comment 2
        lambda z: (
            # innermost comment
            x + y + z
        )
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda x: (  # outer comment 1
        lambda y: (  # inner comment 1
            # inner comment 2
            lambda z: (
                # innermost comment
                x + y + z
            )
        )
    )
)
```

The comment after `from_ts` puts each parameter on a separate line. The call can still start
beside the last parameter.

```py
foo(
    lambda from_ts,  # comment prevents collapsing the parameters to one line
    to_ts, _chain_id=chain_id: db_evmtx.count_transactions_in_range(
        chain_id=_chain_id,
        from_ts=from_ts,
        to_ts=to_ts,
    )
)
```

```py {data-mdtest="snapshot"}
foo(
    lambda from_ts,  # comment prevents collapsing the parameters to one line
    to_ts,
    _chain_id=chain_id: db_evmtx.count_transactions_in_range(
        chain_id=_chain_id,
        from_ts=from_ts,
        to_ts=to_ts,
    )
)
```

With a longer function name we need parentheses around the call even after splitting the
parameters.

```py
foo(
    lambda from_ts,  # but still wrap the body if it gets too long
    to_ts,
    _chain_id=chain_id: db_evmtx.count_transactions_in_rangeeeeeeeeeeeeeeeeeeeeeeeeeeeee(
        chain_id=_chain_id,
        from_ts=from_ts,
        to_ts=to_ts,
    )
)
```

```py {data-mdtest="snapshot"}
foo(
    lambda from_ts,  # but still wrap the body if it gets too long
    to_ts,
    _chain_id=chain_id: (
        db_evmtx.count_transactions_in_rangeeeeeeeeeeeeeeeeeeeeeeeeeeeee(
            chain_id=_chain_id,
            from_ts=from_ts,
            to_ts=to_ts,
        )
    )
)
```

The chain takes exactly 88 columns on an indented line. Its trailing comment follows the closing
parenthesis. A comment after the colon of a lambda goes beside the opening parenthesis instead.

```py
transform = lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date).between(left, right).between(left, right)  # trailing comment

(
    lambda:  # comment
    1
)
```

```py {data-mdtest="snapshot"}
transform = lambda left, right: (
    ibis.timestamp("2017-04-01").cast(dt.date).between(left, right).between(left, right)
)  # trailing comment

(
    lambda: (  # comment
        1
    )
)
```

A comment before the colon gets the same treatment. In both cases we keep `lambda` and the colon
together and put the comment after the opening parenthesis.

```py
(
    lambda  # comment
    :
    1
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (  # comment
        1
    )
)
```

A comment on its own line stays directly above `1`. If there's also a comment after the colon,
only that comment shares the line with `lambda`.

```py
(
    lambda:
    # comment
    1
)

(
    lambda:  # comment 1
    # comment 2
    1
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (
        # comment
        1
    )
)

(
    lambda: (  # comment 1
        # comment 2
        1
    )
)
```

Moving the colon next to `lambda` brings the comments on both sides of the colon together. We
keep all four in order.

```py
(
    lambda  # comment 1
    # comment 2
    :  # comment 3
    # comment 4
    1
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (  # comment 1
        # comment 2
        # comment 3
        # comment 4
        1
    )
)
```

We put the comment after `*` on a line of its own above `*x`. Attaching it to `lambda` instead
would change its spacing on a second pass. A comment already beside `lambda` stays there.

```py
(
    lambda
    * # comment 2
    x:
    x
)

(
    lambda # comment 1
    * # comment 2
    x:
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda
    # comment 2
    *x: x
)

(
    lambda  # comment 1
    # comment 2
    *x: x
)
```

With an ordinary parameter first, the comment introducing `*x` goes below `y,`.

```py
(
    lambda # comment 1
    y,
    * # comment 2
    x:
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda  # comment 1
    y,
    # comment 2
    *x: x
)
```

The comment introduces `*x` without separating it from the following `**y`.

```py
(
    lambda
    * # comment 2
    x,
    **y:
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda
    # comment 2
    *x, **y: x
)
```

We also move a comment after a double star above the parameter so we can write `**x` together.

```py
(
    lambda
    ** # comment 1
    x:
    x
)
```

```py {data-mdtest="snapshot"}
(
    lambda
    # comment 1
    **x: x
)
```

The comment on its own line separates the colon from the opening parenthesis. Each keeps its own
trailing comment.

```py
(
    lambda: # dangling-end-of-line
    # dangling-own-line
    (  # leading-body-end-of-line
        x
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda:  # dangling-end-of-line
    # dangling-own-line
    (  # leading-body-end-of-line
        x
    )
)
```

Without the intervening line, we move the opening parenthesis up and put both trailing comments
after it.

```py
(
    lambda: # dangling-end-of-line
    (  # leading-body-end-of-line
        x
    )
)
```

```py {data-mdtest="snapshot"}
(
    lambda: (  # dangling-end-of-line  # leading-body-end-of-line
        x
    )
)
```

An assignment expression needs parentheses even when the lambda fits on one line. We reuse that
pair for the comment after `lambda`.

```py
lambda x: (
    x := 1
)

(
    lambda  # dangling header comment
    : (x := 1)
)
```

```py {data-mdtest="snapshot"}
lambda x: (x := 1)

(
    lambda: (  # dangling header comment
        x := 1
    )
)
```

## Nested calls

Regression test for [#23851](https://github.com/astral-sh/ruff/issues/23851).

```py
foo = lambda x: 'hello this is a really long string that then get concatenated ' 'with another string that prints {x!r}'

foo = lambda x: 'hello this is a really long string that then get concatenated ' 'with another string that prints {x!r}'.format(x=x)

foo = lambda x: 'hello this is a really long string that then get concatenated ' 'with another string that prints {x!r}'[x]
```

```py {data-mdtest="snapshot"}
foo = lambda x: (
    "hello this is a really long string that then get concatenated "
    "with another string that prints {x!r}"
)

foo = lambda x: (
    "hello this is a really long string that then get concatenated "
    "with another string that prints {x!r}".format(x=x)
)

foo = lambda x: (
    "hello this is a really long string that then get concatenated "
    "with another string that prints {x!r}"[x]
)
```

In the first lambda we break before `and` inside the receiver of `.foo()`. The other two need
parentheses around the assignment expression, but we can break inside the call or subscript that
follows.

```py
foo = lambda x: ('hello this is a really long string that then get concatenated ' and 'with another string that prints {x!r}').foo()

foo = lambda: (result := some_really_long_callable_expression)(extra_argument_one, extra_argument_two)

foo = lambda: (result := some_really_long_subscriptable_expression)[extra_long_index_expression]
```

```py {data-mdtest="snapshot"}
foo = lambda x: (
    "hello this is a really long string that then get concatenated "
    and "with another string that prints {x!r}"
).foo()

foo = lambda: (result := some_really_long_callable_expression)(
    extra_argument_one, extra_argument_two
)

foo = lambda: (result := some_really_long_subscriptable_expression)[
    extra_long_index_expression
]
```

We can break inside the final argument list whether we’re calling the result of `await` or
another call. Lengthening the second argument puts each argument on its own line.

```py
foo = lambda: (await some_coroutine)(extra_argument_one, extra_argument_two, extra_argument_three)

foo = lambda: call()(extra_argument_one, extra_argument_two, extra_argument_threeeeeeeee)

foo = lambda: call()(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)
```

```py {data-mdtest="snapshot"}
foo = lambda: (await some_coroutine)(
    extra_argument_one, extra_argument_two, extra_argument_three
)

foo = lambda: call()(
    extra_argument_one, extra_argument_two, extra_argument_threeeeeeeee
)

foo = lambda: call()(
    extra_argument_one,
    extra_argument_twooooooooooooooooooo,
    extra_argument_threeeeeeeee,
)
```

Breaking inside the first call leaves room for the second argument list beside its closing
parenthesis. With a longer function name we wrap the body and split both calls.

```py
foo = lambda: call(argument_one,)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)

foo = lambda: call(argument_one, argument_two, argument_threeeeeeeeeeeeeeeeeeeeeeeeeeee)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)

foo = lambda: callllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllll(argument_one, argument_two, argument_threeeeeeeeeeeeeeeeeeeeeeeeeeee)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)
```

```py {data-mdtest="snapshot"}
foo = lambda: call(
    argument_one,
)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)

foo = lambda: call(
    argument_one, argument_two, argument_threeeeeeeeeeeeeeeeeeeeeeeeeeee
)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)

foo = lambda: (
    callllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllll(
        argument_one, argument_two, argument_threeeeeeeeeeeeeeeeeeeeeeeeeeee
    )(
        extra_argument_one,
        extra_argument_twooooooooooooooooooo,
        extra_argument_threeeeeeeee,
    )
)
```

Regression test for [#24807](https://github.com/astral-sh/ruff/issues/24807).

```py
def foo():
    subprocess.check_call(f"rm -rf {' '.join(map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove))}", shell=True)

def bar():
    lambda x=" ".join(
        map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove)
    ): ...
```

```py {data-mdtest="snapshot"}
def foo():
    subprocess.check_call(
        f"rm -rf {' '.join(map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove))}",
        shell=True,
    )


def bar():
    lambda x=" ".join(map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove)): (
        ...
    )
```

The first replacement field already spans several lines, so we can break inside `.join(...)`.
The second field [stays on one line](https://github.com/astral-sh/ruff/pull/25144) even
with another lambda nested inside `max(...)`.

```py
value = f"prefix {
    ' '.join(map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove))
} suffix"

def foo():
    subprocess.check_call(f"rm -rf {' '.join(map(lambda object_name: max(candidate_paths, key=lambda candidate: os.path.join(dest_path, object_name, candidate)), objects_to_remove))}", shell=True)
```

```py {data-mdtest="snapshot"}
value = f"prefix {
    ' '.join(
        map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove)
    )
} suffix"


def foo():
    subprocess.check_call(
        f"rm -rf {' '.join(map(lambda object_name: max(candidate_paths, key=lambda candidate: os.path.join(dest_path, object_name, candidate)), objects_to_remove))}",
        shell=True,
    )
```

Regression test for [#25397](https://github.com/astral-sh/ruff/issues/25397).

```py
class CantFormat:
    args: list[int]

    def __str__(self) -> str:
        return (
            "first string"
            f"list of args long={list(map(lambda arg: str(arg), self.args))})"
        )
```
