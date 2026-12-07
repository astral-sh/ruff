# Docstring quote conversion with a byte order mark (`D300`)

```toml
target-version = "py315"
lint.select = ["D300"]
lint.preview = false
```

## Module docstring after a byte order mark

Converting a module docstring to triple double quotes keeps the UTF-8 byte order mark at the start of the file.

<!-- fmt:off -->

```py
﻿''' SAM macro definitions '''  # snapshot: unconventional-docstring-quotes

```

```snapshot
error[D300]: Use triple double quotes `"""`
 --> src/mdtest_snippet.py:1:1
  |
1 | ''' SAM macro definitions '''  # snapshot: unconventional-docstring-quotes
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to triple double quotes
  |
  - �''' SAM macro definitions '''  # snapshot: unconventional-docstring-quotes
1 + �""" SAM macro definitions """  # snapshot: unconventional-docstring-quotes
  |
```

<!-- fmt:on -->
