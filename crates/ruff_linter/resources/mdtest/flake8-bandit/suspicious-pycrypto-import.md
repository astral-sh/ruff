# `suspicious-pycrypto-import` (`S413`)

```toml
preview = true
target-version = "py315"
lint.select = ["S413"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-pycrypto-import
import Crypto.Hash
```

```snapshot
error[S413]: `pycrypto` library is known to have publicly disclosed buffer overflow vulnerability
 --> src/mdtest_snippet.py:2:8
  |
2 | import Crypto.Hash
  |        ^^^^^^^^^^^
```

```py
# snapshot: suspicious-pycrypto-import
from Crypto.Hash import MD2
```

```snapshot
error[S413]: `pycrypto` library is known to have publicly disclosed buffer overflow vulnerability
 --> src/mdtest_snippet.py:4:6
  |
4 | from Crypto.Hash import MD2
  |      ^^^^^^^^^^^
```

```py
# error: 8 [suspicious-pycrypto-import] "`pycrypto` library is known to have publicly disclosed buffer overflow vulnerability"
import Crypto.PublicKey

# error: 6 [suspicious-pycrypto-import] "`pycrypto` library is known to have publicly disclosed buffer overflow vulnerability"
from Crypto.PublicKey import RSA
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import Crypto.Hash
from Crypto.Hash import MD2
import Crypto.PublicKey
from Crypto.PublicKey import RSA
```
