# `blocking-http-call-httpx-in-async-function` (`ASYNC212`)

```toml
target-version = "py315"
lint.select = ["ASYNC212"]
```

## Synchronous and asynchronous clients

A synchronous `httpx.Client` is fine in synchronous code. Its blocking methods are rejected in async functions.

```py
from typing import Optional

import httpx


def foo():
    client = httpx.Client()
    client.close()  # Ok
    client.delete()  # Ok
    client.get()  # Ok
    client.head()  # Ok
    client.options()  # Ok
    client.patch()  # Ok
    client.post()  # Ok
    client.put()  # Ok
    client.request()  # Ok
    client.send()  # Ok
    client.stream()  # Ok

    client.anything()  # Ok
    client.build_request()  # Ok
    client.is_closed  # Ok


async def foo():
    client = httpx.Client()
    client.close()  # snapshot: blocking-http-call-httpx-in-async-function
```

```snapshot
error[ASYNC212]: Blocking httpx method client.close() in async context, use httpx.AsyncClient
  --> src/mdtest_snippet.py:27:5
   |
27 |     client.close()  # snapshot: blocking-http-call-httpx-in-async-function
   |     ^^^^^^^^^^^^
```

```py
async def foo():
    client = httpx.Client()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.delete() in async context, use httpx.AsyncClient"
    client.delete()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.get() in async context, use httpx.AsyncClient"
    client.get()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.head() in async context, use httpx.AsyncClient"
    client.head()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.options() in async context, use httpx.AsyncClient"
    client.options()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.patch() in async context, use httpx.AsyncClient"
    client.patch()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.post() in async context, use httpx.AsyncClient"
    client.post()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.put() in async context, use httpx.AsyncClient"
    client.put()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.request() in async context, use httpx.AsyncClient"
    client.request()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.send() in async context, use httpx.AsyncClient"
    client.send()
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.stream() in async context, use httpx.AsyncClient"
    client.stream()

    client.anything()  # Ok
    client.build_request()  # Ok
    client.is_closed  # Ok
```

The client can be identified from a parameter annotation, an optional or union annotation, a local annotation, or a global binding.

```py
async def foo(client: httpx.Client):
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.request() in async context, use httpx.AsyncClient"
    client.request()
    client.anything()  # Ok


async def foo(client: httpx.Client | None):
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.request() in async context, use httpx.AsyncClient"
    client.request()
    client.anything()  # Ok


async def foo(client: Optional[httpx.Client]):
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.request() in async context, use httpx.AsyncClient"
    client.request()
    client.anything()  # Ok


async def foo():
    client: httpx.Client = ...
    # error: 5 [blocking-http-call-httpx-in-async-function] "Blocking httpx method client.request() in async context, use httpx.AsyncClient"
    client.request()
    client.anything()  # Ok


global_client = httpx.Client()


async def foo():
    global_client.request()  # snapshot: blocking-http-call-httpx-in-async-function
```

```snapshot
error[ASYNC212]: Blocking httpx method global_client.request() in async context, use httpx.AsyncClient
  --> src/mdtest_snippet.py:83:5
   |
83 |     global_client.request()  # snapshot: blocking-http-call-httpx-in-async-function
   |     ^^^^^^^^^^^^^^^^^^^^^
```

```py
async def foo():
    global_client.anything()  # Ok
```

An `httpx.AsyncClient` is accepted in an async context.

```py
async def foo():
    async with httpx.AsyncClient() as client:
        await client.get()  # Ok
```
