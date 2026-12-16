# `builtin-open` (`PTH123`)

## Path methods

```toml
preview = false
target-version = "py315"
lint.select = ["PTH100", "PTH101", "PTH102", "PTH103", "PTH104", "PTH105", "PTH106", "PTH107", "PTH108", "PTH109", "PTH110", "PTH111", "PTH112", "PTH113", "PTH114", "PTH115", "PTH116", "PTH117", "PTH118", "PTH119", "PTH120", "PTH121", "PTH122", "PTH123"]
```

Calling `Path.open` is accepted.

```py
from pathlib import Path

(Path("") / "").open()
```
