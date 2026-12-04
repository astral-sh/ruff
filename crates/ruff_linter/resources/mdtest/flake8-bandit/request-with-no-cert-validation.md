# `request-with-no-cert-validation` (`S501`)

```toml
target-version = "py315"
lint.select = ["S501"]
```

## Certificate verification

Passing `verify=False` disables TLS certificate checks and is reported. Calls that keep certificate verification enabled are accepted.

```py
import httpx
import requests

requests.get("https://gmail.com", timeout=30, verify=True)
# snapshot: request-with-no-cert-validation
requests.get("https://gmail.com", timeout=30, verify=False)
```

```snapshot
error[S501]: Probable use of `requests` call with `verify=False` disabling SSL certificate checks
 --> src/mdtest_snippet.py:6:47
  |
6 | requests.get("https://gmail.com", timeout=30, verify=False)
  |                                               ^^^^^^^^^^^^
```

```py
requests.post("https://gmail.com", timeout=30, verify=True)
# error: 48 [request-with-no-cert-validation] "Probable use of `requests` call with `verify=False` disabling SSL certificate checks"
requests.post("https://gmail.com", timeout=30, verify=False)
requests.put("https://gmail.com", timeout=30, verify=True)
# error: 47 [request-with-no-cert-validation] "Probable use of `requests` call with `verify=False` disabling SSL certificate checks"
requests.put("https://gmail.com", timeout=30, verify=False)
requests.delete("https://gmail.com", timeout=30, verify=True)
# error: 50 [request-with-no-cert-validation] "Probable use of `requests` call with `verify=False` disabling SSL certificate checks"
requests.delete("https://gmail.com", timeout=30, verify=False)
requests.patch("https://gmail.com", timeout=30, verify=True)
# error: 49 [request-with-no-cert-validation] "Probable use of `requests` call with `verify=False` disabling SSL certificate checks"
requests.patch("https://gmail.com", timeout=30, verify=False)
requests.options("https://gmail.com", timeout=30, verify=True)
# error: 51 [request-with-no-cert-validation] "Probable use of `requests` call with `verify=False` disabling SSL certificate checks"
requests.options("https://gmail.com", timeout=30, verify=False)
requests.head("https://gmail.com", timeout=30, verify=True)
# error: 48 [request-with-no-cert-validation] "Probable use of `requests` call with `verify=False` disabling SSL certificate checks"
requests.head("https://gmail.com", timeout=30, verify=False)
requests.request("GET", "https://gmail.com", timeout=30, verify=True)
# error: 58 [request-with-no-cert-validation] "Probable use of `requests` call with `verify=False` disabling SSL certificate checks"
requests.request("GET", "https://gmail.com", timeout=30, verify=False)
```

HTTPX exposes the same option on request methods, streaming calls, and client constructors.

```py
httpx.request("GET", "https://gmail.com", verify=True)
# snapshot: request-with-no-cert-validation
httpx.request("GET", "https://gmail.com", verify=False)
```

```snapshot
error[S501]: Probable use of `httpx` call with `verify=False` disabling SSL certificate checks
  --> src/mdtest_snippet.py:30:43
   |
30 | httpx.request("GET", "https://gmail.com", verify=False)
   |                                           ^^^^^^^^^^^^
```

```py
httpx.get("https://gmail.com", verify=True)
# error: 32 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.get("https://gmail.com", verify=False)
httpx.options("https://gmail.com", verify=True)
# error: 36 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.options("https://gmail.com", verify=False)
httpx.head("https://gmail.com", verify=True)
# error: 33 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.head("https://gmail.com", verify=False)
httpx.post("https://gmail.com", verify=True)
# error: 33 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.post("https://gmail.com", verify=False)
httpx.put("https://gmail.com", verify=True)
# error: 32 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.put("https://gmail.com", verify=False)
httpx.patch("https://gmail.com", verify=True)
# error: 34 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.patch("https://gmail.com", verify=False)
httpx.delete("https://gmail.com", verify=True)
# error: 35 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.delete("https://gmail.com", verify=False)
httpx.stream("https://gmail.com", verify=True)
# error: 35 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.stream("https://gmail.com", verify=False)
httpx.Client()
httpx.Client(verify=False)  # snapshot: request-with-no-cert-validation
```

```snapshot
error[S501]: Probable use of `httpx` call with `verify=False` disabling SSL certificate checks
  --> src/mdtest_snippet.py:56:14
   |
56 | httpx.Client(verify=False)  # snapshot: request-with-no-cert-validation
   |              ^^^^^^^^^^^^
```

```py
httpx.AsyncClient()
# error: 19 [request-with-no-cert-validation] "Probable use of `httpx` call with `verify=False` disabling SSL certificate checks"
httpx.AsyncClient(verify=False)
```
