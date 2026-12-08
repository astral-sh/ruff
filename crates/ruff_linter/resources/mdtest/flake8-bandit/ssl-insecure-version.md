# `ssl-insecure-version` (`S502`)

```toml
target-version = "py315"
lint.select = ["S502"]
```

## Insecure SSL protocols

Deprecated SSL and TLS protocol constants are reported when passed to `wrap_socket`.

```py
import ssl
from ssl import wrap_socket
from OpenSSL import SSL
from OpenSSL.SSL import Context

# snapshot: ssl-insecure-version
wrap_socket(ssl_version=ssl.PROTOCOL_SSLv3)
# snapshot: ssl-insecure-version
ssl.wrap_socket(ssl_version=ssl.PROTOCOL_TLSv1)
# snapshot: ssl-insecure-version
ssl.wrap_socket(ssl_version=ssl.PROTOCOL_SSLv2)
```

```snapshot
error[S502]: Call made with insecure SSL protocol: `PROTOCOL_SSLv3`
 --> src/mdtest_snippet.py:7:13
  |
7 | wrap_socket(ssl_version=ssl.PROTOCOL_SSLv3)
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S502]: Call made with insecure SSL protocol: `PROTOCOL_TLSv1`
 --> src/mdtest_snippet.py:9:17
  |
9 | ssl.wrap_socket(ssl_version=ssl.PROTOCOL_TLSv1)
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S502]: Call made with insecure SSL protocol: `PROTOCOL_SSLv2`
  --> src/mdtest_snippet.py:11:17
   |
11 | ssl.wrap_socket(ssl_version=ssl.PROTOCOL_SSLv2)
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The corresponding OpenSSL context methods are reported too.

```py
# snapshot: ssl-insecure-version
SSL.Context(method=SSL.SSLv2_METHOD)
# snapshot: ssl-insecure-version
SSL.Context(method=SSL.SSLv23_METHOD)
# snapshot: ssl-insecure-version
Context(method=SSL.SSLv3_METHOD)
# snapshot: ssl-insecure-version
Context(method=SSL.TLSv1_METHOD)
```

```snapshot
error[S502]: Call made with insecure SSL protocol: `SSLv2_METHOD`
  --> src/mdtest_snippet.py:13:13
   |
13 | SSL.Context(method=SSL.SSLv2_METHOD)
   |             ^^^^^^^^^^^^^^^^^^^^^^^


error[S502]: Call made with insecure SSL protocol: `SSLv23_METHOD`
  --> src/mdtest_snippet.py:15:13
   |
15 | SSL.Context(method=SSL.SSLv23_METHOD)
   |             ^^^^^^^^^^^^^^^^^^^^^^^^


error[S502]: Call made with insecure SSL protocol: `SSLv3_METHOD`
  --> src/mdtest_snippet.py:17:9
   |
17 | Context(method=SSL.SSLv3_METHOD)
   |         ^^^^^^^^^^^^^^^^^^^^^^^


error[S502]: Call made with insecure SSL protocol: `TLSv1_METHOD`
  --> src/mdtest_snippet.py:19:9
   |
19 | Context(method=SSL.TLSv1_METHOD)
   |         ^^^^^^^^^^^^^^^^^^^^^^^
```

Client/server protocol constants and unrelated calls are accepted.

```py
wrap_socket(ssl_version=ssl.PROTOCOL_TLS_CLIENT)  # OK
SSL.Context(method=SSL.TLS_SERVER_METHOD)  # OK
func(ssl_version=ssl.PROTOCOL_TLSv1_2)  # OK
```
