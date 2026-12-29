# `pandas-use-of-dot-stack` (`PD013`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## Reshaping a DataFrame

Use `melt` instead of `stack` on a DataFrame.

```py
import pandas as pd

x = pd.DataFrame()
y = x.melt(
    id_vars="airline", value_vars=["ATL", "DEN", "DFW"], value_name="airline delay"
)
```

```py
# snapshot: pandas-use-of-dot-stack
y = x.stack(level=-1, dropna=True)
```

```snapshot
error[PD013]: `.melt` is preferred to `.stack`; provides same functionality
 --> src/mdtest_snippet.py:8:5
  |
8 | y = x.stack(level=-1, dropna=True)
  |     ^^^^^^^
```

## Other calls

NumPy calls and calls on an unbound receiver are accepted.

```py
import numpy as np

arrays = [np.random.randn(3, 4) for _ in range(10)]
np.stack(arrays, axis=0).shape
```

## An unbound receiver

```py
import pandas as pd

y = x.stack(level=-1, dropna=True)
```
