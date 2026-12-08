# `pandas-use-of-dot-values` (`PD011`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## DataFrame values

Use `.to_numpy()` or `.array` instead of the `.values` attribute. Other calls, including `.to_array()` and `.values()`, and assignments to `.values` are accepted.

```py
import pandas as pd

x = pd.DataFrame()
result = x.to_array()
result = x.array
```

```py
# snapshot: pandas-use-of-dot-values
result = x.values
```

```snapshot
error[PD011]: Use `.to_numpy()` or `.array` instead of `.values`
 --> src/mdtest_snippet.py:7:10
  |
7 | result = x.values
  |          ^^^^^^^^
```

```py
result = x.values()
x.values = 1
```

## Other attributes and names

The check ignores dictionary attributes, attributes on the Pandas module, unknown receivers, and a bare name.

```py
import pandas as pd

result = {}.values
result = pd.values
result = x.values
result = values
```

## Instance attributes

```py
class Class:
    def __init__(self, values: str) -> None:
        self.values = values
        print(self.values)
```
