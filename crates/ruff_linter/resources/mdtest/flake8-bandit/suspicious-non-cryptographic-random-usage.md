# `suspicious-non-cryptographic-random-usage` (`S311`)

```toml
target-version = "py315"
lint.select = ["S311"]
```

## Generators

`SystemRandom` is accepted, while the ordinary pseudo-random generators are reported.

```py
import os
import random

import a_lib

random.SystemRandom()

# snapshot: suspicious-non-cryptographic-random-usage
random.Random()
```

```snapshot
error[S311]: Standard pseudo-random generators are not suitable for cryptographic purposes
 --> src/mdtest_snippet.py:9:1
  |
9 | random.Random()
  | ^^^^^^^^^^^^^^^
```

Other pseudo-random generator methods are reported; unrelated random functions are accepted.

```py
# error: 1 [suspicious-non-cryptographic-random-usage]
random.random()
# error: 1 [suspicious-non-cryptographic-random-usage]
random.randrange()
# error: 1 [suspicious-non-cryptographic-random-usage]
random.randint()
# error: 1 [suspicious-non-cryptographic-random-usage]
random.choice()
# error: 1 [suspicious-non-cryptographic-random-usage]
random.choices()
# error: 1 [suspicious-non-cryptographic-random-usage]
random.uniform()
# error: 1 [suspicious-non-cryptographic-random-usage]
random.triangular()
# error: 1 [suspicious-non-cryptographic-random-usage]
random.randbytes()

os.urandom()
a_lib.random()
```

## Callback references

Stable accepts a reference to a pseudo-random generator passed as a callback; preview reports it.

```py
import random

# https://github.com/astral-sh/ruff/issues/15522
# snapshot(preview): suspicious-non-cryptographic-random-usage
map(random.randrange, [])
```

```snapshot
error[S311]: Standard pseudo-random generators are not suitable for cryptographic purposes
 --> src/mdtest_snippet.py:5:5
  |
5 | map(random.randrange, [])
  |     ^^^^^^^^^^^^^^^^
```

## References in preview

```toml
target-version = "py315"
lint.select = ["S311"]
lint.preview = true
```

Preview also reports references to insecure generators.

```py
import random

# error: 7 [suspicious-non-cryptographic-random-usage]
foo = random.randrange
```
