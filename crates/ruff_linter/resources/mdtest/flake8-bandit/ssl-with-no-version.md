# `ssl-with-no-version` (`S504`)

```toml
target-version = "py315"
lint.select = ["S504"]
```

## Socket wrapping

A call to `ssl.wrap_socket` without `ssl_version` is reported, including a direct import. An
explicit protocol is accepted.

```py
import ssl
from ssl import wrap_socket

# snapshot: ssl-with-no-version
ssl.wrap_socket()
# snapshot: ssl-with-no-version
wrap_socket()
ssl.wrap_socket(ssl_version=ssl.PROTOCOL_TLSv1_2)  # OK
```

```snapshot
error[S504]: `ssl.wrap_socket` called without an `ssl_version``
 --> src/mdtest_snippet.py:5:1
  |
5 | ssl.wrap_socket()
  | ^^^^^^^^^^^^^^^^^


error[S504]: `ssl.wrap_socket` called without an `ssl_version``
 --> src/mdtest_snippet.py:7:1
  |
7 | wrap_socket()
  | ^^^^^^^^^^^^^
```

A method on an unrelated object is accepted.

```py
class Class:
    def wrap_socket(self):
        pass


obj = Class()
obj.wrap_socket()  # OK
```
