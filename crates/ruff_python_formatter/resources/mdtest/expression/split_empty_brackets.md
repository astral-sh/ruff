# Breaking between empty brackets

```py
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold()
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)
```

```py
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(1)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(0)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold(1)
)
```

```snapshot
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(1)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

ct_match = unicodedata.normalize("NFKC", s1).casefold(0) == unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold(1)
```

```py
ct_match = (
    unicodedata.normalize("NFKC", s1).casefold(1)
    == unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold(1)
)
```

```snapshot
ct_match = unicodedata.normalize("NFKC", s1).casefold(1) == unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold(1)
```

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

```snapshot
ct_match = [1].unicodedata.normalize("NFKC", s1).casefold() == [].unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold()

ct_match = [1].unicodedata.normalize("NFKC", s1).casefold() == [
    1
].unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
```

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

```snapshot
ct_match = {1}.unicodedata.normalize("NFKC", s1).casefold() == {}.unicodedata.normalize(
    "NFKCNFKCNFKCNFKCNFKC", s2
).casefold()

ct_match = {1}.unicodedata.normalize("NFKC", s1).casefold() == {
    1
}.unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
```

```py
ct_match = (
    ([]).unicodedata.normalize("NFKC", s1).casefold()
    == ([]).unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()
)

return await self.http_client.fetch(
    f"http://127.0.0.1:{self.port}{path}", method=method, **kwargs,
)
```

```snapshot
--- stable
ct_match = ([]).unicodedata.normalize("NFKC", s1).casefold() == (
    []
).unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()

return await self.http_client.fetch(
    f"http://127.0.0.1:{self.port}{path}",
    method=method,
    **kwargs,
)

--- preview
ct_match = ([]).unicodedata.normalize(
    "NFKC", s1
).casefold() == ([]).unicodedata.normalize("NFKCNFKCNFKCNFKCNFKC", s2).casefold()

return await self.http_client.fetch(
    f"http://127.0.0.1:{self.port}{path}",
    method=method,
    **kwargs,
)
```

```py
return await self.http_client().fetch(
    f"http://127.0.0.1:{self.port}{path}", method=method, **kwargs,
)

return await self().http_client().fetch(
    f"http://127.0.0.1:{self.port}{path}", method=method, **kwargs,
)
```

```snapshot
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

```py
response = await sync_to_async(
    lambda: self.django_handler.get_response(request), thread_sensitive=True
)()
```
