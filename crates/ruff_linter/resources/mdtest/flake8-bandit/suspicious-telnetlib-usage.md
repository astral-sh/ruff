# `suspicious-telnetlib-usage` (`S312`)

```toml
target-version = "py315"
lint.select = ["S312"]
```

## Construction and annotations

Constructing a Telnet client is reported.

```py
from telnetlib import Telnet

# snapshot: suspicious-telnetlib-usage
Telnet("localhost", 23)
```

```snapshot
error[S312]: Telnet is considered insecure. Use SSH or some other encrypted protocol.
 --> src/mdtest_snippet.py:4:1
  |
4 | Telnet("localhost", 23)
  | ^^^^^^^^^^^^^^^^^^^^^^^
```

A constructor call inside an annotation is reported, but a bare annotation is accepted.

```py
from typing import Annotated
import telnetlib

# snapshot: suspicious-telnetlib-usage
foo: Annotated[Telnet, telnetlib.Telnet()]


def _() -> Telnet: ...
```

```snapshot
error[S312]: Telnet is considered insecure. Use SSH or some other encrypted protocol.
 --> src/mdtest_snippet.py:9:24
  |
9 | foo: Annotated[Telnet, telnetlib.Telnet()]
  |                        ^^^^^^^^^^^^^^^^^^
```

## Callback references

Stable accepts a reference to the Telnet constructor passed as a callback; preview reports it.

```py
from telnetlib import Telnet

# https://github.com/astral-sh/ruff/issues/15522
# snapshot(preview): suspicious-telnetlib-usage
map(Telnet, [])
```

```snapshot
error[S312]: Telnet is considered insecure. Use SSH or some other encrypted protocol.
 --> src/mdtest_snippet.py:5:5
  |
5 | map(Telnet, [])
  |     ^^^^^^
```

## References in preview

```toml
target-version = "py315"
lint.select = ["S312"]
lint.preview = true
```

Preview also reports references to the constructor.

```py
from telnetlib import Telnet
import telnetlib

# error: 7 [suspicious-telnetlib-usage]
foo = Telnet
```

A qualified reference is reported only in preview.

```py
# snapshot: suspicious-telnetlib-usage
_ = telnetlib.Telnet
```

```snapshot
error[S312]: Telnet is considered insecure. Use SSH or some other encrypted protocol.
 --> src/mdtest_snippet.py:7:5
  |
7 | _ = telnetlib.Telnet
  |     ^^^^^^^^^^^^^^^^
```
