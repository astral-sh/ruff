# `banned-import-alias` (`ICN002`)

```toml
target-version = "py315"
lint.select = ["ICN002"]

[lint.flake8-import-conventions.banned-aliases]
typing = ["t", "ty"]
numpy = ["nmp", "npy"]
"tensorflow.keras.backend" = ["K"]
"torch.nn.functional" = ["F"]
```

## Banned aliases

Configured aliases are rejected for both direct imports and aliased `from` imports.

```py
import typing as t  # snapshot: banned-import-alias
import typing as ty  # error: [banned-import-alias] "`typing` should not be imported as `ty`"

```

```snapshot
error[ICN002]: `typing` should not be imported as `t`
 --> src/mdtest_snippet.py:1:1
  |
1 | import typing as t  # snapshot: banned-import-alias
  | ^^^^^^^^^^^^^^^^^^
```

```py
import numpy as nmp  # error: [banned-import-alias] "`numpy` should not be imported as `nmp`"
import numpy as npy  # error: [banned-import-alias] "`numpy` should not be imported as `npy`"

```

```py
import tensorflow.keras.backend as K  # snapshot: banned-import-alias
import torch.nn.functional as F  # error: [banned-import-alias] "`torch.nn.functional` should not be imported as `F`"

```

```snapshot
error[ICN002]: `tensorflow.keras.backend` should not be imported as `K`
 --> src/mdtest_snippet.py:7:1
  |
7 | import tensorflow.keras.backend as K  # snapshot: banned-import-alias
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
from tensorflow.keras import backend as K  # snapshot: banned-import-alias
# error: [banned-import-alias] "`torch.nn.functional` should not be imported as `F`"
from torch.nn import functional as F

```

```snapshot
error[ICN002]: `tensorflow.keras.backend` should not be imported as `K`
  --> src/mdtest_snippet.py:10:1
   |
10 | from tensorflow.keras import backend as K  # snapshot: banned-import-alias
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Imports using other aliases, importing other modules, or omitting an alias are accepted.

```py
from typing import Any  # ok

import numpy as np  # ok
import tensorflow as tf  # ok
import torch.nn as nn  # ok
from tensorflow.keras import backend  # ok

```

## Stable and preview banned aliases

```toml
target-version = "py315"
lint.select = ["ICN002"]
```

Stable accepts `gpd` for GeoPandas; preview bans that alias.

```py
# error(preview): [banned-import-alias] "`geopandas` should not be imported as `gpd`"
import geopandas as gpd
```

## Additional banned aliases in preview

```toml
target-version = "py315"
lint.select = ["ICN001", "ICN002"]
lint.preview = true
```

Preview bans `gpd` as an alias for GeoPandas.

```py
# ICN002: geopandas should not be imported as gpd
# snapshot: banned-import-alias
import geopandas as gpd  # banned
import geopandas  # ok
import geopandas as gdf  # ok
```

```snapshot
error[ICN002]: `geopandas` should not be imported as `gpd`
 --> src/mdtest_snippet.py:3:1
  |
3 | import geopandas as gpd  # banned
  | ^^^^^^^^^^^^^^^^^^^^^^^
```
