# Preview rule selection

Ruff mdtests can select a preview rule by its exact code without enabling preview behavior.

## Selecting a preview rule

`FURB145` reports a full list slice and offers a safe replacement with `copy()` even when preview is disabled.

```toml
lint.preview = false
lint.select = ["FURB145"]
```

```py
items = [1, 2]
items[:]  # snapshot: slice-copy
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
 --> src/mdtest_snippet.py:2:1
  |
2 | items[:]  # snapshot: slice-copy
  | ^^^^^^^^
help: Replace with `copy()`
  |
1 | items = [1, 2]
  - items[:]  # snapshot: slice-copy
2 + items.copy()  # snapshot: slice-copy
  |
```

## Preview behavior remains disabled

Selecting `FURB145` does not enable the preview behavior of other rules. Without preview, `F401` accepts these imports because the last import binds the name used below.

```toml
lint.preview = false
lint.select = ["FURB145", "F401"]
```

```py
import a.b
import a

a.b.foo()
items = [1, 2]
items[:]  # error: [slice-copy]
```

## Enabling preview behavior

With preview explicitly enabled, `F401` reports the redundant second import.

```toml
preview = true
lint.select = ["FURB145", "F401"]
```

```py
import a.b
import a  # error: [unused-import]

a.b.foo()
items = [1, 2]
items[:]  # error: [slice-copy]
```

## Selecting a prefix

Without preview, a prefix does not select preview rules implicitly.

```toml
lint.preview = false
lint.select = ["FURB14"]
```

```py
items = [1, 2]
items[:]
```

## Ignoring a selected rule

An exact ignore takes precedence over an exact selection.

```toml
lint.preview = false
lint.select = ["FURB145"]
lint.ignore = ["FURB145"]
```

```py
items = [1, 2]
items[:]
```

## Per-file ignores

Per-file ignores also apply to explicitly selected preview rules.

```toml
lint.preview = false
lint.select = ["FURB145"]
lint.per-file-ignores = { "*.py" = ["FURB145"] }
```

```py
items = [1, 2]
items[:]
```

## Disabling fixes

An unfixable rule still reports its diagnostic but does not offer a fix.

```toml
lint.preview = false
lint.select = ["FURB118"]
lint.unfixable = ["FURB118"]
```

```py
op_add = lambda x, y: x + y  # snapshot: reimplemented-operator
```

```snapshot
error[FURB118]: Use `operator.add` instead of defining a lambda
 --> src/mdtest_snippet.py:1:10
  |
1 | op_add = lambda x, y: x + y  # snapshot: reimplemented-operator
  |          ^^^^^^^^^^^^^^^^^^
help: Replace with `operator.add`
```

## Overriding fix safety

A fix-safety override can match an explicitly selected preview rule through a linter prefix.

```toml
lint.preview = false
lint.select = ["FURB145"]
lint.extend-unsafe-fixes = ["FURB"]
```

```py
items = [1, 2]
items[:]  # snapshot: slice-copy
```

```snapshot
error[FURB145]: Prefer `copy` method over slicing
 --> src/mdtest_snippet.py:2:1
  |
2 | items[:]  # snapshot: slice-copy
  | ^^^^^^^^
help: Replace with `copy()`
  |
1 | items = [1, 2]
  - items[:]  # snapshot: slice-copy
2 + items.copy()  # snapshot: slice-copy
  |
note: This is an unsafe fix and may change runtime behavior
```
