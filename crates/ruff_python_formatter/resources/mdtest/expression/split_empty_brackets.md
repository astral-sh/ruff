# Breaking between empty brackets

Both sides of this comparison end in empty calls. We keep each `casefold()` together and break
before `==`.

```py
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold()
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)
```

Adding an argument to just the first `casefold` leaves the break before `==`. With arguments in
both calls we can break inside the second `normalize` instead.

```py
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(1)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(0)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold(1)
)

ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(1)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold(1)
)
```

```py {data-mdtest="snapshot"}
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(1)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = unicodedata.normalize("NFKC", s1).casefold(0) == unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold(1)

ct_match = unicodedata.normalize("NFKC", s1).casefold(1) == unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold(1)
```

A comment inside each empty `casefold` call forces both calls to expand. We keep the parentheses
around the comparison and break before `==`.

```py
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(
        # foo
    )
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold(
        # foo
    )
)
```

An empty list at the start of the left operand also leaves us with a break before `==`, even
when the list on the right has an element.

```py
ct_match = (
    [].unicodedata.normalize("NFKC", s1).casefold()
    == [].unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = (
    [].unicodedata.normalize("NFKC", s1).casefold()
    == [1].unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)
```

Now the list on the left has an element. We break inside `normalize` if the list on the right is
empty, or inside the list itself if it has an element.

```py
ct_match = (
    [1].unicodedata.normalize("NFKC", s1).casefold()
    == [].unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = (
    [1].unicodedata.normalize("NFKC", s1).casefold()
    == [1].unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)
```

```py {data-mdtest="snapshot"}
ct_match = [1].unicodedata.normalize("NFKC", s1).casefold() == [].unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold()

ct_match = [1].unicodedata.normalize("NFKC", s1).casefold() == [
    1
].unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
```

Like the empty list, an empty dictionary on the left keeps the break before `==` even when the
braces on the right contain an element.

```py
ct_match = (
    {}.unicodedata.normalize("NFKC", s1).casefold()
    == {}.unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = (
    {}.unicodedata.normalize("NFKC", s1).casefold()
    == {1}.unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)
```

Adding an element turns `{}` into a set display. As with the lists, we can break inside the
braces on the right only when they contain an element.

```py
ct_match = (
    {1}.unicodedata.normalize("NFKC", s1).casefold()
    == {}.unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = (
    {1}.unicodedata.normalize("NFKC", s1).casefold()
    == {1}.unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)
```

```py {data-mdtest="snapshot"}
ct_match = {1}.unicodedata.normalize("NFKC", s1).casefold() == {}.unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold()

ct_match = {1}.unicodedata.normalize("NFKC", s1).casefold() == {
    1
}.unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
```

Stable breaks inside the second `([])`. Preview keeps that pair together and breaks inside the
first `normalize`. In `fetch` the trailing comma forces one argument per line.

```py
ct_match = (
    ([]).unicodedata.normalize("NFKC", s1).casefold()
    == ([]).unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

return await self.http_client.fetch(
    f"http://127.0.0.1:{self.port}{path}", method=method, **kwargs,
)
```

```py {data-mdtest="snapshot"}
# --- stable
ct_match = ([]).unicodedata.normalize("NFKC", s1).casefold() == (
    []
).unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()

return await self.http_client.fetch(
    f"http://127.0.0.1:{self.port}{path}",
    method=method,
    **kwargs,
)

# --- preview
ct_match = ([]).unicodedata.normalize(
    "NFKC", s1
).casefold() == ([]).unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()

return await self.http_client.fetch(
    f"http://127.0.0.1:{self.port}{path}",
    method=method,
    **kwargs,
)
```

With one empty call before `fetch`, we break only inside `fetch`. Adding `()` after `self` makes
us wrap the `await` expression and break before each method name.

```py
return await self.http_client().fetch(
    f"http://127.0.0.1:{self.port}{path}", method=method, **kwargs,
)

return await self().http_client().fetch(
    f"http://127.0.0.1:{self.port}{path}", method=method, **kwargs,
)
```

```py {data-mdtest="snapshot"}
return await self.http_client().fetch(
    f"http://127.0.0.1:{self.port}{path}",
    method=method,
    **kwargs,
)

return (
    await self()
    .http_client()
    .fetch(
        f"http://127.0.0.1:{self.port}{path}",
        method=method,
        **kwargs,
    )
)
```

The empty call comes after `sync_to_async`. We break inside the first argument list and keep the
second pair of parentheses beside its closing parenthesis.

```py
response = await sync_to_async(
    lambda: self.django_handler.get_response(request), thread_sensitive=True
)()
```
