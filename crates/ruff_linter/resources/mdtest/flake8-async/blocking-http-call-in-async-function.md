# `blocking-http-call-in-async-function` (`ASYNC210`)

```toml
lint.select = ["ASYNC210"]
```

## Generic request functions

The generic `requests.request` and `httpx.request` functions block just like the method-specific
helpers such as `get`. Imported aliases have the same behavior.

```py
import httpx
import requests
from httpx import request as httpx_request
from requests import request as requests_request


async def fetch(url):
    requests.get(url)  # error: [blocking-http-call-in-async-function]
    requests.request("GET", url)  # error: [blocking-http-call-in-async-function]
    requests_request("GET", url)  # error: [blocking-http-call-in-async-function]
    httpx.get(url)  # error: [blocking-http-call-in-async-function]
    httpx.request("GET", url)  # error: [blocking-http-call-in-async-function]
    httpx_request("GET", url)  # error: [blocking-http-call-in-async-function]
```

## Synchronous functions

The rule only checks calls in async contexts.

```py
import httpx
import requests


def fetch(url):
    requests.request("GET", url)
    httpx.request("GET", url)
```

## Shadowed module names

Parameters named `requests` and `httpx` do not refer to the imported libraries.

```py
import httpx
import requests


async def custom_client(requests, httpx, url):
    requests.request("GET", url)
    httpx.request("GET", url)
```

## Requests dispatched to a worker thread

Passing the request functions to `asyncio.to_thread` does not block the event loop.

```py
import asyncio
import httpx
import requests


async def fetch_in_thread(url):
    await asyncio.to_thread(requests.request, "GET", url)
    await asyncio.to_thread(httpx.request, "GET", url)
```

## Blocking HTTP calls

Ruff reports calls to blocking HTTP APIs from `urllib`, `requests`, `httpx`, and `urllib3` inside async functions.

```toml
target-version = "py315"
lint.select = ["ASYNC210"]
```

```py
import urllib
import requests
import httpx
import urllib3


async def foo():
    # snapshot: blocking-http-call-in-async-function
    urllib.request.urlopen("http://example.com/foo/bar").read()
```

```snapshot
error[ASYNC210]: Async functions should not call blocking HTTP methods
 --> src/mdtest_snippet.py:9:5
  |
9 |     urllib.request.urlopen("http://example.com/foo/bar").read()
  |     ^^^^^^^^^^^^^^^^^^^^^^
```

```py
async def foo():
    requests.get()  # snapshot: blocking-http-call-in-async-function
```

```snapshot
error[ASYNC210]: Async functions should not call blocking HTTP methods
  --> src/mdtest_snippet.py:11:5
   |
11 |     requests.get()  # snapshot: blocking-http-call-in-async-function
   |     ^^^^^^^^^^^^
```

```py
async def foo():
    httpx.get()  # snapshot: blocking-http-call-in-async-function
```

```snapshot
error[ASYNC210]: Async functions should not call blocking HTTP methods
  --> src/mdtest_snippet.py:13:5
   |
13 |     httpx.get()  # snapshot: blocking-http-call-in-async-function
   |     ^^^^^^^^^
```

```py
async def foo():
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.post()


async def foo():
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    httpx.post()
```

The check follows calls inside other expressions, including both levels of a nested request. Merely referencing a method or calling an unrelated method is accepted.

```py
async def foo():
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.get()
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.get(...)
    requests.get  # Ok
    # error: 11 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    print(requests.get())
    # snapshot: blocking-http-call-in-async-function
    # snapshot: blocking-http-call-in-async-function
    print(requests.get(requests.get()))  # ASYNC210
```

```snapshot
error[ASYNC210]: Async functions should not call blocking HTTP methods
  --> src/mdtest_snippet.py:32:11
   |
32 |     print(requests.get(requests.get()))  # ASYNC210
   |           ^^^^^^^^^^^^


error[ASYNC210]: Async functions should not call blocking HTTP methods
  --> src/mdtest_snippet.py:32:24
   |
32 |     print(requests.get(requests.get()))  # ASYNC210
   |                        ^^^^^^^^^^^^
```

```py
async def foo():

    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.options()
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.head()
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.post()
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.put()
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.patch()
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    requests.delete()
    requests.foo()

    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    httpx.options("")
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    httpx.head("")
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    httpx.post("")
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    httpx.put("")
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    httpx.patch("")
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    httpx.delete("")
    httpx.foo()  # Ok

    urllib3.request()  # snapshot: blocking-http-call-in-async-function
```

```snapshot
error[ASYNC210]: Async functions should not call blocking HTTP methods
  --> src/mdtest_snippet.py:63:5
   |
63 |     urllib3.request()  # snapshot: blocking-http-call-in-async-function
   |     ^^^^^^^^^^^^^^^
```

```py
async def foo():
    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    urllib3.request(...)

    # error: 5 [blocking-http-call-in-async-function] "Async functions should not call blocking HTTP methods"
    urllib.request.urlopen("")

    r = {}
    r.get("not a sync http client")  # Ok
```

Local functions with the same method names are unrelated to the HTTP APIs.

```py
async def bar():

    def request():
        pass

    request()  # Ok

    def urlopen():
        pass

    urlopen()  # Ok
```
