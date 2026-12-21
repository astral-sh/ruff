# Await expressions

We can drop the parentheses around the call in `await (foo())`. We need them in `await (foo or
bar)` because `await` binds more tightly than `or`.

Regression test for [#7420](https://github.com/astral-sh/ruff/issues/7420).

```py
result = await self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
)

result = await (self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
))
```

```py {data-mdtest="snapshot"}
result = await self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
)

result = await self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
)
```

A trailing comma forces the call to expand. We keep parentheses around the sum that `await`
applies to and remove the extra pair around the entire `await` expression.

```py
result = await (1 + f(1, 2, 3,))

result = (await (1 + f(1, 2, 3,)))
```

```py {data-mdtest="snapshot"}
result = await (
    1
    + f(
        1,
        2,
        3,
    )
)

result = await (
    1
    + f(
        1,
        2,
        3,
    )
)
```

Calls, attributes and subscripts bind more tightly than `await`. We can drop parentheses
around the call to `(foo + bar)()`, but we still need the ones around `foo + bar` to call
the result of the addition.

```py
await foo
await (foo)
await foo()
await (foo())
await []()
await ([]())
await (foo + bar)()
await ((foo + bar)())
await foo.bar
await (foo.bar)
await foo['bar']
```

```py {data-mdtest="snapshot"}
await foo
await foo
await foo()
await foo()
await []()
await []()
await (foo + bar)()
await (foo + bar)()
await foo.bar
await foo.bar
await foo["bar"]
```

A subscript or literal can follow `await` directly. For `await (foo * bar)`, removing the
parentheses would make `await` apply only to `foo`.

```py
await (foo['bar'])
await 1
await (1)
await ""
await ("")
await f""
await (f"")
await [foo]
await ([foo])
await {foo}
await ({foo})
await (lambda foo: foo)
await (foo or bar)
await (foo * bar)
await (yield foo)
await (not foo)
```

```py {data-mdtest="snapshot"}
await foo["bar"]
await 1
await 1
await ""
await ""
await f""
await f""
await [foo]
await [foo]
await {foo}
await {foo}
await (lambda foo: foo)
await (foo or bar)
await (foo * bar)
await (yield foo)
await (not foo)
```

In `await 1, 2, 3` only the first element is awaited. Parentheses make the tuple itself the
operand. Around a list, they give the leading comment a place to stay.

```py
await 1, 2, 3
await (1, 2, 3)
await ( # comment
    [foo]
)
await (
    # comment
    [foo]
)
```

```py {data-mdtest="snapshot"}
await 1, 2, 3
await (1, 2, 3)
await (  # comment
    [foo]
)
await (
    # comment
    [foo]
)
```

Regression test for [#8644](https://github.com/astral-sh/ruff/issues/8644).

```py
test_data = await (
    Stream.from_async(async_data)
    .flat_map_async()
    .map()
    .filter_async(is_valid_data)
    .to_list()
)
```

```py {data-mdtest="snapshot"}
# --- preview
test_data = await (
    Stream
    .from_async(async_data)
    .flat_map_async()
    .map()
    .filter_async(is_valid_data)
    .to_list()
)
```
