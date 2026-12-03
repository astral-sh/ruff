# `debugger` (`T100`)

```toml
target-version = "py315"
lint.select = ["T100"]
```

## Debugger calls and imports

A bare call to `breakpoint()` is reported before any import binds that name.

```py
breakpoint()  # snapshot: debugger
```

```snapshot
error[T100]: Trace found: `breakpoint` used
 --> src/mdtest_snippet.py:1:1
  |
1 | breakpoint()  # snapshot: debugger
  | ^^^^^^^^^^^^
```

Imports of debugger modules and members are reported. The general-purpose `builtins`
module can be imported without a diagnostic.

```py
import pdb  # snapshot: debugger
import builtins  # ok
from builtins import breakpoint  # snapshot: debugger
```

```snapshot
error[T100]: Import for `pdb` found
 --> src/mdtest_snippet.py:2:1
  |
2 | import pdb  # snapshot: debugger
  | ^^^^^^^^^^


error[T100]: Import for `builtins.breakpoint` found
 --> src/mdtest_snippet.py:4:1
  |
4 | from builtins import breakpoint  # snapshot: debugger
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Aliasing a debugger member does not hide its qualified name. Importing `rdb` through
`celery.contrib`, rather than importing `celery.contrib.rdb` directly, is allowed.

```py
from pdb import set_trace as st  # snapshot: debugger
from celery.contrib.rdb import set_trace  # snapshot: debugger
from celery.contrib import rdb  # ok
import celery.contrib.rdb  # snapshot: debugger
```

```snapshot
error[T100]: Import for `pdb.set_trace` found
 --> src/mdtest_snippet.py:5:1
  |
5 | from pdb import set_trace as st  # snapshot: debugger
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[T100]: Import for `celery.contrib.rdb.set_trace` found
 --> src/mdtest_snippet.py:6:1
  |
6 | from celery.contrib.rdb import set_trace  # snapshot: debugger
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[T100]: Import for `celery.contrib.rdb` found
 --> src/mdtest_snippet.py:8:1
  |
8 | import celery.contrib.rdb  # snapshot: debugger
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
```

Other debugger packages are recognized too, but `ptvsd.enable_attach` is allowed.

```py
from debugpy import wait_for_client  # error: [debugger] "Import for `debugpy.wait_for_client` found"
import debugpy  # error: [debugger] "Import for `debugpy` found"
from ptvsd import break_into_debugger  # error: [debugger] "Import for `ptvsd.break_into_debugger` found"
from ptvsd import enable_attach  # ok
from ptvsd import wait_for_attach  # error: [debugger] "Import for `ptvsd.wait_for_attach` found"
import ptvsd  # error: [debugger] "Import for `ptvsd` found"
```

The later `breakpoint()` call resolves to its imported binding. Aliases retain their
original qualified names, and calls through a module are reported as well.

```py
breakpoint()  # error: [debugger] "Trace found: `builtins.breakpoint` used"
st()  # error: [debugger] "Trace found: `pdb.set_trace` used"
set_trace()  # error: [debugger] "Trace found: `celery.contrib.rdb.set_trace` used"
debugpy.breakpoint()  # snapshot: debugger
```

```snapshot
error[T100]: Trace found: `debugpy.breakpoint` used
  --> src/mdtest_snippet.py:18:1
   |
18 | debugpy.breakpoint()  # snapshot: debugger
   | ^^^^^^^^^^^^^^^^^^^^
```

The highlighted range includes any call arguments.

```py
wait_for_client()  # error: [debugger] "Trace found: `debugpy.wait_for_client` used"
debugpy.listen(1234)  # snapshot: debugger
```

```snapshot
error[T100]: Trace found: `debugpy.listen` used
  --> src/mdtest_snippet.py:20:1
   |
20 | debugpy.listen(1234)  # snapshot: debugger
   | ^^^^^^^^^^^^^^^^^^^^
```

```py
enable_attach()  # ok
break_into_debugger()  # error: [debugger] "Trace found: `ptvsd.break_into_debugger` used"
wait_for_attach()  # error: [debugger] "Trace found: `ptvsd.wait_for_attach` used"
```

## System breakpoint hooks

The general-purpose `sys` module can be imported, but its breakpoint hooks are reported
both in local scopes and through the module.

```py
import sys  # ok

def scope():
    from sys import breakpointhook  # snapshot: debugger

    breakpointhook()  # snapshot: debugger
```

```snapshot
error[T100]: Import for `sys.breakpointhook` found
 --> src/mdtest_snippet.py:4:5
  |
4 |     from sys import breakpointhook  # snapshot: debugger
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[T100]: Trace found: `sys.breakpointhook` used
 --> src/mdtest_snippet.py:6:5
  |
6 |     breakpointhook()  # snapshot: debugger
  |     ^^^^^^^^^^^^^^^^
```

The same behavior applies to `__breakpointhook__`.

```py
def scope():
    from sys import __breakpointhook__  # error: [debugger] "Import for `sys.__breakpointhook__` found"

    __breakpointhook__()  # error: [debugger] "Trace found: `sys.__breakpointhook__` used"

sys.breakpointhook()  # snapshot: debugger
sys.__breakpointhook__()  # error: [debugger] "Trace found: `sys.__breakpointhook__` used"
```

```snapshot
error[T100]: Trace found: `sys.breakpointhook` used
  --> src/mdtest_snippet.py:12:1
   |
12 | sys.breakpointhook()  # snapshot: debugger
   | ^^^^^^^^^^^^^^^^^^^^
```
