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

```snapshot
result = await self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
)

result = await self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
)
```

```py
result = await (1 + f(1, 2, 3,))

result = (await (1 + f(1, 2, 3,)))

# Optional parentheses.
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

```snapshot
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

# Optional parentheses.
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

```snapshot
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

```snapshot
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

```snapshot
--- preview
test_data = await (
    Stream
    .from_async(async_data)
    .flat_map_async()
    .map()
    .filter_async(is_valid_data)
    .to_list()
)
```
