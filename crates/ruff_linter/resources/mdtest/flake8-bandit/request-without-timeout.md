# `request-without-timeout` (`S113`)

```toml
target-version = "py315"
lint.select = ["S113"]
```

## Requests and HTTPX timeouts

A finite timeout is accepted by Requests.

```py
import httpx
import requests

requests.get("https://gmail.com", timeout=5)
requests.post("https://gmail.com", timeout=5)
requests.put("https://gmail.com", timeout=5)
requests.delete("https://gmail.com", timeout=5)
requests.patch("https://gmail.com", timeout=5)
requests.options("https://gmail.com", timeout=5)
requests.head("https://gmail.com", timeout=5)
```

HTTPX request helpers and client constructors also accept an explicit timeout. A timeout can be set on a client used in a context manager.

```py
httpx.get("https://gmail.com", timeout=5)
httpx.post("https://gmail.com", timeout=5)
httpx.put("https://gmail.com", timeout=5)
httpx.delete("https://gmail.com", timeout=5)
httpx.patch("https://gmail.com", timeout=5)
httpx.options("https://gmail.com", timeout=5)
httpx.head("https://gmail.com", timeout=5)
httpx.Client(timeout=5)
httpx.AsyncClient(timeout=5)
with httpx.Client(timeout=5) as client:
    client.get("https://gmail.com")


async def foo():
    async with httpx.AsyncClient(timeout=5) as client:
        await client.get("https://gmail.com")
```

Omitting the timeout is accepted for HTTPX because the library's default timeout applies.

```py
httpx.get("https://gmail.com")
httpx.post("https://gmail.com")
httpx.put("https://gmail.com")
httpx.delete("https://gmail.com")
httpx.patch("https://gmail.com")
httpx.options("https://gmail.com")
httpx.head("https://gmail.com")
httpx.Client()
httpx.AsyncClient()


async def bar():
    async with httpx.AsyncClient() as client:
        await client.get("https://gmail.com")


with httpx.Client() as client:
    client.get("https://gmail.com")
```

Requests calls need an explicit timeout, and Ruff reports `timeout=None` for either library. The diagnostic highlights either the callable without a timeout or the explicit keyword argument.

```py
requests.get("https://gmail.com")  # snapshot: request-without-timeout
```

```snapshot
error[S113]: Probable use of `requests` call without timeout
  --> src/mdtest_snippet.py:45:1
   |
45 | requests.get("https://gmail.com")  # snapshot: request-without-timeout
   | ^^^^^^^^^^^^
```

```py
requests.get("https://gmail.com", timeout=None)  # snapshot: request-without-timeout
```

```snapshot
error[S113]: Probable use of `requests` call with timeout set to `None`
  --> src/mdtest_snippet.py:46:35
   |
46 | requests.get("https://gmail.com", timeout=None)  # snapshot: request-without-timeout
   |                                   ^^^^^^^^^^^^
```

```py
# error: 1 [request-without-timeout] "Probable use of `requests` call without timeout"
requests.post("https://gmail.com")
# error: 36 [request-without-timeout] "Probable use of `requests` call with timeout set to `None`"
requests.post("https://gmail.com", timeout=None)
# error: 1 [request-without-timeout] "Probable use of `requests` call without timeout"
requests.put("https://gmail.com")
# error: 35 [request-without-timeout] "Probable use of `requests` call with timeout set to `None`"
requests.put("https://gmail.com", timeout=None)
# error: 1 [request-without-timeout] "Probable use of `requests` call without timeout"
requests.delete("https://gmail.com")
# error: 38 [request-without-timeout] "Probable use of `requests` call with timeout set to `None`"
requests.delete("https://gmail.com", timeout=None)
# error: 1 [request-without-timeout] "Probable use of `requests` call without timeout"
requests.patch("https://gmail.com")
# error: 37 [request-without-timeout] "Probable use of `requests` call with timeout set to `None`"
requests.patch("https://gmail.com", timeout=None)
# error: 1 [request-without-timeout] "Probable use of `requests` call without timeout"
requests.options("https://gmail.com")
# error: 39 [request-without-timeout] "Probable use of `requests` call with timeout set to `None`"
requests.options("https://gmail.com", timeout=None)
# error: 1 [request-without-timeout] "Probable use of `requests` call without timeout"
requests.head("https://gmail.com")
# error: 36 [request-without-timeout] "Probable use of `requests` call with timeout set to `None`"
requests.head("https://gmail.com", timeout=None)
```

HTTPX methods and client constructors are checked when their timeout is explicitly disabled.

```py
httpx.get("https://gmail.com", timeout=None)  # snapshot: request-without-timeout
```

```snapshot
error[S113]: Probable use of `httpx` call with timeout set to `None`
  --> src/mdtest_snippet.py:71:32
   |
71 | httpx.get("https://gmail.com", timeout=None)  # snapshot: request-without-timeout
   |                                ^^^^^^^^^^^^
```

```py
# error: 33 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
httpx.post("https://gmail.com", timeout=None)
# error: 32 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
httpx.put("https://gmail.com", timeout=None)
# error: 35 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
httpx.delete("https://gmail.com", timeout=None)
# error: 34 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
httpx.patch("https://gmail.com", timeout=None)
# error: 36 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
httpx.options("https://gmail.com", timeout=None)
# error: 33 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
httpx.head("https://gmail.com", timeout=None)
httpx.Client(timeout=None)  # snapshot: request-without-timeout
```

```snapshot
error[S113]: Probable use of `httpx` call with timeout set to `None`
  --> src/mdtest_snippet.py:84:14
   |
84 | httpx.Client(timeout=None)  # snapshot: request-without-timeout
   |              ^^^^^^^^^^^^
```

```py
# error: 19 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
httpx.AsyncClient(timeout=None)

# error: 19 [request-without-timeout] "Probable use of `httpx` call with timeout set to `None`"
with httpx.Client(timeout=None) as client:
    client.get("https://gmail.com")
```
