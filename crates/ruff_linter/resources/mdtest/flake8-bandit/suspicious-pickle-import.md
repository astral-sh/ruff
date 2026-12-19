# `suspicious-pickle-import` (`S403`)

```toml
preview = true
target-version = "py315"
lint.select = ["S403"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-pickle-import
import dill
```

```snapshot
error[S403]: `pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure
 --> src/mdtest_snippet.py:2:8
  |
2 | import dill
  |        ^^^^
```

```py
# snapshot: suspicious-pickle-import
from dill import objects
```

```snapshot
error[S403]: `pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure
 --> src/mdtest_snippet.py:4:6
  |
4 | from dill import objects
  |      ^^^^
```

```py
# error: 8 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
import shelve

# error: 6 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
from shelve import open

# error: 8 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
import cPickle

# error: 6 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
from cPickle import load

# error: 8 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
import pickle

# error: 6 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
from pickle import load
```

## Type-checking imports

Imports in a type-checking block are not executed at runtime, including in an
`elif TYPE_CHECKING:` clause. The surrounding branches are still checked.

```py
from typing import TYPE_CHECKING

if False:
    # error: 12 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
    import pickle
elif TYPE_CHECKING:
    import pickle  # ok
else:
    # error: 12 [suspicious-pickle-import] "`pickle`, `cPickle`, `dill`, and `shelve` modules are possibly insecure"
    import pickle
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import dill
from dill import objects
import shelve
from shelve import open
import cPickle
from cPickle import load
import pickle
from pickle import load
```
