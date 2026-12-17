# Unresolved import diagnostics

## Using `from` with an unresolvable module

This example demonstrates the diagnostic when a `from` style import is used with a module that could
not be found:

```py
from does_not_exist import add  # snapshot: import-not-found

stat = add(10, 15)
```

```snapshot
error[import-not-found]: Cannot resolve imported module `does_not_exist`
 --> src/mdtest_snippet.py:1:6
  |
1 | from does_not_exist import add  # snapshot: import-not-found
  |      ^^^^^^^^^^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```

## Using `from` with too many leading dots

This example demonstrates the diagnostic when a `from` style import is used with a presumptively
valid path, but where there are too many leading dots.

`package/__init__.py`:

```py
```

`package/foo.py`:

```py
def add(x, y):
    return x + y
```

`package/subpackage/subsubpackage/__init__.py`:

```py
from ....foo import add  # snapshot: import-not-found

stat = add(10, 15)
```

```snapshot
error[import-not-found]: Cannot resolve imported module `....foo`
 --> src/package/subpackage/subsubpackage/__init__.py:1:10
  |
1 | from ....foo import add  # snapshot: import-not-found
  |          ^^^
help: The module can be resolved if the number of leading dots is reduced
help: Did you mean `...foo`?
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```

## Using `from` with an unknown current module

This is another case handled separately in ty, where a `.` provokes relative module name resolution,
but where the module name is not resolvable.

```py
from .does_not_exist import add  # snapshot: import-not-found

stat = add(10, 15)
```

```snapshot
error[import-not-found]: Cannot resolve imported module `.does_not_exist`
 --> src/mdtest_snippet.py:1:7
  |
1 | from .does_not_exist import add  # snapshot: import-not-found
  |       ^^^^^^^^^^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```

## Using `from` with an unknown nested module

Like the previous test, but with sub-modules to ensure the span is correct.

```py
from .does_not_exist.foo.bar import add  # snapshot: import-not-found

stat = add(10, 15)
```

```snapshot
error[import-not-found]: Cannot resolve imported module `.does_not_exist.foo.bar`
 --> src/mdtest_snippet.py:1:7
  |
1 | from .does_not_exist.foo.bar import add  # snapshot: import-not-found
  |       ^^^^^^^^^^^^^^^^^^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```

## Using `from` with a resolvable module but unresolvable item

This ensures that diagnostics for an unresolvable item inside a resolvable import highlight the item
and not the entire `from ... import ...` statement.

`a.py`:

```py
does_exist1 = 1
does_exist2 = 2
```

```py
from a import does_exist1, does_not_exist, does_exist2  # snapshot: missing-module-member
```

```snapshot
error[missing-module-member]: Module `a` has no member `does_not_exist`
 --> src/mdtest_snippet.py:1:28
  |
1 | from a import does_exist1, does_not_exist, does_exist2  # snapshot: missing-module-member
  |                            ^^^^^^^^^^^^^^
```

## An unresolvable import that does not use `from`

This ensures that an unresolvable `import ...` statement highlights just the module name and not the
entire statement.

```py
import does_not_exist  # snapshot: import-not-found

x = does_not_exist.foo
```

```snapshot
error[import-not-found]: Cannot resolve imported module `does_not_exist`
 --> src/mdtest_snippet.py:1:8
  |
1 | import does_not_exist  # snapshot: import-not-found
  |        ^^^^^^^^^^^^^^
info: Searched in the following paths during module resolution:
info:   1. /src (first-party code)
info:   2. vendored://stdlib (stdlib typeshed stubs vendored by ty)
info: make sure your Python environment is properly configured: https://docs.astral.sh/ty/modules/#python-environment
```
