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

```py
# Leading
lambda x, y: x, y  # Trailing
# Trailing

# Leading
lambda x, /, y: x  # Trailing
# Trailing
```

```py
# Leading
lambda x: lambda y: lambda z: x  # Trailing
# Trailing

# Leading
lambda x: lambda y: lambda z: (x, y, z)  # Trailing
# Trailing
```

```py
# Leading
lambda x: lambda y: lambda z: (
    x,
    y,
z)  # Trailing
# Trailing
```

```snapshot
# Leading
lambda x: lambda y: lambda z: (x, y, z)  # Trailing
# Trailing
```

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

```snapshot
# Leading
lambda x: (
    lambda y: (
        lambda z: (x, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, y, z)
    )
)  # Trailing
# Trailing
```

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

```snapshot
a = lambda: (  # Dangling
    1
)

a = (
    lambda x,  # Dangling
    y: 1
)
```

```py
# Regression test: lambda empty arguments ranges were too long, leading to unstable
# formatting
(lambda:(#
),)

# lambda arguments don't have parentheses, so we never add a magic trailing comma ...
def f(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = lambda x: y,
):
    pass
```

```snapshot
# Regression test: lambda empty arguments ranges were too long, leading to unstable
# formatting
(
    lambda: (  #
    ),
)


# lambda arguments don't have parentheses, so we never add a magic trailing comma ...
def f(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = lambda x: (
        y
    ),
):
    pass
```

```py
# ...but we do preserve a trailing comma after the arguments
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

```py
lambda a, *args, b, **kwds,: 0
lambda a, *, b, **kwds,: 0
lambda a, /: a
lambda a, /, c: a
```

## Comments before the colon

```py
# Dangling comments without parameters.
(
    lambda
    : # 3
     None
)
```

```snapshot
# Dangling comments without parameters.
(
    lambda: (  # 3
        None
    )
)
```

```py
(
    lambda
    # 3
    : None
)
```

```snapshot
(
    lambda: (
        # 3
        None
    )
)
```

```py
(
    lambda  # 1
    # 2
    : # 3
    # 4
    None # 5
)
```

```snapshot
(
    lambda: (  # 1
        # 2
        # 3
        # 4
        None
    )  # 5
)
```

```py
(
    lambda
    # comment
    *x: x
)
```

```py
(
    lambda
    # comment
    *x,
    **y: x
)
```

```snapshot
(
    lambda
    # comment
    *x, **y: x
)
```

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
```

```snapshot
(
    lambda
    # comment 1
    # comment 2
    *x: (
        # comment 3
        x
    )
)
```

```py
(
    lambda # comment 1
    * # comment 2
    x: # comment 3
    x
)
```

```snapshot
(
    lambda  # comment 1
    # comment 2
    *x: (  # comment 3
        x
    )
)
```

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

```snapshot
lambda *x: x

(
    lambda
    # comment
    *x: x
)
```

```py
lambda: ( # comment
    x)

(
    lambda:  # comment
    x
)
```

```snapshot
lambda: (  # comment
    x
)

(
    lambda: (  # comment
        x
    )
)
```

```py
(
    lambda:
    # comment
    x
)
```

```snapshot
(
    lambda: (
        # comment
        x
    )
)
```

```py
(
    lambda  # comment
    :
    x
)
```

```snapshot
(
    lambda: (  # comment
        x
    )
)
```

```py
(
    lambda
    # comment
    :
    x
)
```

```snapshot
(
    lambda: (
        # comment
        x
    )
)
```

```py
(
    lambda:  # comment
    (  # comment
        x
    )
)
```

```snapshot
(
    lambda: (  # comment  # comment
        x
    )
)
```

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

```snapshot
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

```snapshot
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

```py
(
    lambda
    x,
    # comment
    y:
    z
)
```

```snapshot
(
    lambda x,
    # comment
    y: z
)
```

## Comments around the body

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

```snapshot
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

```snapshot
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

```py
lambda self, araa, kkkwargs=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs), e=1, f=2, g=2: d
```

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```py
# Additional ecosystem cases from https://github.com/astral-sh/ruff/pull/21385
class C:
    def foo():
        mock_service.return_value.bucket.side_effect = lambda name: (
            source_bucket
            if name == source_bucket_name
            else storage.Bucket(mock_service, destination_bucket_name)
        )
```

```py
class C:
	function_dict: Dict[Text, Callable[[CRFToken], Any]] = {
        CRFEntityExtractorOptions.POS2: lambda crf_token: crf_token.pos_tag[:2]
        if crf_token.pos_tag is not None
        else None,
	}
```

```snapshot
class C:
    function_dict: Dict[Text, Callable[[CRFToken], Any]] = {
        CRFEntityExtractorOptions.POS2: lambda crf_token: (
            crf_token.pos_tag[:2] if crf_token.pos_tag is not None else None
        ),
    }
```

```py
name = re.sub(r"[^\x21\x23-\x5b\x5d-\x7e]...............", lambda m: f"\\{m.group(0)}", p["name"])

def foo():
    if True:
        if True:
            return (
                lambda x: np.exp(cs(np.log(x.to(u.MeV).value))) * u.MeV * u.cm**2 / u.g
            )
```

```snapshot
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

```py
class C:
    _is_recognized_dtype: Callable[[DtypeObj], bool] = lambda x: lib.is_np_dtype(
        x, "M"
    ) or isinstance(x, DatetimeTZDtype)
```

```snapshot
class C:
    _is_recognized_dtype: Callable[[DtypeObj], bool] = lambda x: (
        lib.is_np_dtype(x, "M") or isinstance(x, DatetimeTZDtype)
    )
```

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

```snapshot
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

```snapshot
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

```py
long_assignment_target.with_attribute.and_a_slice[with_an_index] = ( # 1
    # 2
    lambda x, y, z: # 3
    # 4
    x + y + z # 5
    # 6
)
```

```snapshot
long_assignment_target.with_attribute.and_a_slice[with_an_index] = (  # 1
    # 2
    lambda x, y, z: (  # 3
        # 4
        x + y + z
    )  # 5
    # 6
)
```

```py
long_assignment_target.with_attribute.and_a_slice[with_an_index] = (
    lambda x, y, z: x + y + z
)

long_assignment_target.with_attribute.and_a_slice[with_an_index] = lambda x, y, z: x + y + z
```

```snapshot
long_assignment_target.with_attribute.and_a_slice[with_an_index] = lambda x, y, z: (
    x + y + z
)

long_assignment_target.with_attribute.and_a_slice[with_an_index] = lambda x, y, z: (
    x + y + z
)
```

```py
very_long_variable_name_x, very_long_variable_name_y = lambda a: a + some_very_long_expression, lambda b: b * another_very_long_expression_here

very_long_variable_name_for_result += lambda x: very_long_function_call_that_should_definitely_be_parenthesized_now(x, more_args, additional_parameters)
```

```snapshot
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

```snapshot
--- stable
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

--- preview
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

```py
# reuses the list parentheses
lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: [xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz]

# adds parentheses around the body
lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: xxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyy + zzzzzzzzzzzzzzzzzzzz
```

```snapshot
# reuses the list parentheses
lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: [
    xxxxxxxxxxxxxxxxxxxx,
    yyyyyyyyyyyyyyyyyyyy,
    zzzzzzzzzzzzzzzzzzzz,
]

# adds parentheses around the body
lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz: (
    xxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyy + zzzzzzzzzzzzzzzzzzzz
)
```

```py
# removes parentheses around the body
lambda xxxxxxxxxxxxxxxxxxxx: (xxxxxxxxxxxxxxxxxxxx + 1)

mapper = lambda x: dict_with_default[np.nan if isinstance(x, float) and np.isnan(x) else x]

lambda x, y, z: (
    x + y + z
)
```

```snapshot
# removes parentheses around the body
lambda xxxxxxxxxxxxxxxxxxxx: xxxxxxxxxxxxxxxxxxxx + 1

mapper = lambda x: dict_with_default[
    np.nan if isinstance(x, float) and np.isnan(x) else x
]

lambda x, y, z: x + y + z
```

```py
lambda x, y, z: (
    x + y + z
    # trailing body
)

lambda x, y, z: (
    x + y + z  # trailing eol body
)
```

```py
lambda x, y, z: (
    x + y + z
) # trailing lambda

lambda x, y, z: (
    # leading body
    x + y + z
)
```

```snapshot
lambda x, y, z: x + y + z  # trailing lambda

lambda x, y, z: (
    # leading body
    x + y + z
)
```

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

```snapshot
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

```py
(
    lambda name:
    # dangling header comment
    source_bucket
    if name == source_bucket_name
    else storage.Bucket(mock_service, destination_bucket_name)
)
```

```snapshot
(
    lambda name: (
        # dangling header comment
        source_bucket
        if name == source_bucket_name
        else storage.Bucket(mock_service, destination_bucket_name)
    )
)
```

```py
x = (
    lambda name:
    # dangling header comment
    source_bucket
    if name == source_bucket_name
    else storage.Bucket(mock_service, destination_bucket_name)
)
```

```snapshot
x = lambda name: (
    # dangling header comment
    source_bucket
    if name == source_bucket_name
    else storage.Bucket(mock_service, destination_bucket_name)
)
```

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

```snapshot
(
    lambda name: (  # dangling header comment
        source_bucket
        if name == source_bucket_name
        else storage.Bucket(mock_service, destination_bucket_name)
    )
)
```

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

```snapshot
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

```snapshot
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

```py
(
    lambda left, right:
    # comment
    ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
)
```

```snapshot
(
    lambda left, right: (
        # comment
        ibis.timestamp("2017-04-01").cast(dt.date).between(left, right)
    )
)
```

```py
(
    lambda left, right:
    ibis.timestamp("2017-04-01")  # comment
    .cast(dt.date)
    .between(left, right)
)
```

```snapshot
--- stable
(
    lambda left, right: (
        ibis.timestamp("2017-04-01")  # comment
        .cast(dt.date)
        .between(left, right)
    )
)

--- preview
(
    lambda left, right: (
        ibis
        .timestamp("2017-04-01")  # comment
        .cast(dt.date)
        .between(left, right)
    )
)
```

```py
(
    lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy:
    # comment
    [xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz]
)
```

```snapshot
(
    lambda xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy: (
        # comment
        [xxxxxxxxxxxxxxxxxxxx, yyyyyyyyyyyyyyyyyyyy, zzzzzzzzzzzzzzzzzzzz]
    )
)
```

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

```snapshot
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

```snapshot
(
    lambda x, y: (
        # comment
        (x, y, z)
    )
)
```

```py
(
    lambda x:
    # comment
    dict_with_default[np.nan if isinstance(x, float) and np.isnan(x) else x]
)
```

```snapshot
(
    lambda x: (
        # comment
        dict_with_default[np.nan if isinstance(x, float) and np.isnan(x) else x]
    )
)
```

```py
(
    lambda from_ts, to_ts, _chain_id=chain_id:
    db_evmtx.count_transactions_in_range[
        # comment
        _chain_id, from_ts, to_ts
    ]
)
```

```snapshot
(
    lambda from_ts, to_ts, _chain_id=chain_id: db_evmtx.count_transactions_in_range[
        # comment
        _chain_id, from_ts, to_ts
    ]
)
```

```py
(
    lambda
    # comment
    *args, **kwargs:
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)
```

```snapshot
(
    lambda
    # comment
    *args, **kwargs: (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)
```

```py
(
    lambda  # comment
    *args, **kwargs:
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)
```

```snapshot
(
    lambda  # comment
    *args, **kwargs: (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)
```

```py
(
    lambda  # comment 1
    # comment 2
    *args, **kwargs: # comment 3
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)
```

```snapshot
(
    lambda  # comment 1
    # comment 2
    *args, **kwargs: (  # comment 3
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)
```

```py
(
    lambda  # comment 1
    *args, **kwargs: # comment 3
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
)
```

```snapshot
(
    lambda  # comment 1
    *args, **kwargs: (  # comment 3
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(*args, **kwargs) + 1
    )
)
```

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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```py
transform = lambda left, right: ibis.timestamp("2017-04-01").cast(dt.date).between(left, right).between(left, right)  # trailing comment

(
    lambda:  # comment
    1
)
```

```snapshot
transform = lambda left, right: (
    ibis.timestamp("2017-04-01").cast(dt.date).between(left, right).between(left, right)
)  # trailing comment

(
    lambda: (  # comment
        1
    )
)
```

```py
(
    lambda  # comment
    :
    1
)
```

```snapshot
(
    lambda: (  # comment
        1
    )
)
```

```py
(
    lambda:
    # comment
    1
)
```

```snapshot
(
    lambda: (
        # comment
        1
    )
)
```

```py
(
    lambda:  # comment 1
    # comment 2
    1
)
```

```snapshot
(
    lambda: (  # comment 1
        # comment 2
        1
    )
)
```

```py
(
    lambda  # comment 1
    # comment 2
    :  # comment 3
    # comment 4
    1
)
```

```snapshot
(
    lambda: (  # comment 1
        # comment 2
        # comment 3
        # comment 4
        1
    )
)
```

```py
(
    lambda
    * # comment 2
    x:
    x
)
```

```snapshot
(
    lambda
    # comment 2
    *x: x
)
```

```py
(
    lambda # comment 1
    * # comment 2
    x:
    x
)
```

```snapshot
(
    lambda  # comment 1
    # comment 2
    *x: x
)
```

```py
(
    lambda # comment 1
    y,
    * # comment 2
    x:
    x
)
```

```snapshot
(
    lambda  # comment 1
    y,
    # comment 2
    *x: x
)
```

```py
(
    lambda
    * # comment 2
    x,
    **y:
    x
)
```

```snapshot
(
    lambda
    # comment 2
    *x, **y: x
)
```

```py
(
    lambda
    ** # comment 1
    x:
    x
)
```

```snapshot
(
    lambda
    # comment 1
    **x: x
)
```

```py
(
    lambda: # dangling-end-of-line
    # dangling-own-line
    (  # leading-body-end-of-line
        x
    )
)
```

```snapshot
(
    lambda:  # dangling-end-of-line
    # dangling-own-line
    (  # leading-body-end-of-line
        x
    )
)
```

```py
(
    lambda: # dangling-end-of-line
    (  # leading-body-end-of-line
        x
    )
)
```

```snapshot
(
    lambda: (  # dangling-end-of-line  # leading-body-end-of-line
        x
    )
)
```

```py
lambda x: (
    x := 1
)

(
    lambda  # dangling header comment
    : (x := 1)
)
```

```snapshot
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

```snapshot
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

```py
foo = lambda x: ('hello this is a really long string that then get concatenated ' and 'with another string that prints {x!r}').foo()

foo = lambda: (result := some_really_long_callable_expression)(extra_argument_one, extra_argument_two)

foo = lambda: (result := some_really_long_subscriptable_expression)[extra_long_index_expression]
```

```snapshot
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

```py
foo = lambda: (await some_coroutine)(extra_argument_one, extra_argument_two, extra_argument_three)

foo = lambda: call()(extra_argument_one, extra_argument_two, extra_argument_threeeeeeeee)

foo = lambda: call()(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)
```

```snapshot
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

```py
foo = lambda: call(argument_one,)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)

foo = lambda: call(argument_one, argument_two, argument_threeeeeeeeeeeeeeeeeeeeeeeeeeee)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)

foo = lambda: callllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllll(argument_one, argument_two, argument_threeeeeeeeeeeeeeeeeeeeeeeeeeee)(extra_argument_one, extra_argument_twooooooooooooooooooo, extra_argument_threeeeeeeee)
```

```snapshot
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

```snapshot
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

```py
value = f"prefix {
    ' '.join(map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove))
} suffix"

# This can also be triggered in nested, interned elements within `BestFitting` elements
def foo():
    subprocess.check_call(f"rm -rf {' '.join(map(lambda object_name: max(candidate_paths, key=lambda candidate: os.path.join(dest_path, object_name, candidate)), objects_to_remove))}", shell=True)
```

```snapshot
value = f"prefix {
    ' '.join(
        map(lambda object_name: os.path.join(dest_path, object_name), objects_to_remove)
    )
} suffix"


# This can also be triggered in nested, interned elements within `BestFitting` elements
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
