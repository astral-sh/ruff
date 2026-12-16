# `ssl-with-bad-defaults` (`S503`)

```toml
target-version = "py315"
lint.select = ["S503"]
```

## Insecure protocol defaults

An insecure SSL protocol used as a function default is reported.

```py
import ssl
from OpenSSL import SSL
from ssl import PROTOCOL_TLSv1


# snapshot: ssl-with-bad-defaults
def func(version=ssl.PROTOCOL_SSLv2):
    pass
```

```snapshot
error[S503]: Argument default set to insecure SSL protocol: `PROTOCOL_SSLv2`
 --> src/mdtest_snippet.py:7:18
  |
7 | def func(version=ssl.PROTOCOL_SSLv2):
  |                  ^^^^^^^^^^^^^^^^^^
```

OpenSSL method defaults are checked too.

```py
# snapshot: ssl-with-bad-defaults
def func(protocol=SSL.SSLv2_METHOD):
    pass


# snapshot: ssl-with-bad-defaults
def func(version=SSL.SSLv23_METHOD):
    pass
```

```snapshot
error[S503]: Argument default set to insecure SSL protocol: `SSLv2_METHOD`
  --> src/mdtest_snippet.py:10:19
   |
10 | def func(protocol=SSL.SSLv2_METHOD):
   |                   ^^^^^^^^^^^^^^^^


error[S503]: Argument default set to insecure SSL protocol: `SSLv23_METHOD`
  --> src/mdtest_snippet.py:15:18
   |
15 | def func(version=SSL.SSLv23_METHOD):
   |                  ^^^^^^^^^^^^^^^^^
```

A directly imported protocol constant is recognized.

```py
# snapshot: ssl-with-bad-defaults
def func(protocol=PROTOCOL_TLSv1):
    pass
```

```snapshot
error[S503]: Argument default set to insecure SSL protocol: `PROTOCOL_TLSv1`
  --> src/mdtest_snippet.py:18:19
   |
18 | def func(protocol=PROTOCOL_TLSv1):
   |                   ^^^^^^^^^^^^^^
```

A newer TLS method default is accepted.

```py
def func(version=SSL.TLSv1_2_METHOD):  # OK
    pass
```
