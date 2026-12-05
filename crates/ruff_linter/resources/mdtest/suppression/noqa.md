# `noqa` comments

## File-level Flake8 directive

A file-level `flake8: noqa` suppresses both an unused import and an unused local variable.

```toml
target-version = "py315"
lint.select = ["F401", "F841"]
```

```py
# flake8: noqa

import os


def f():
    x = 1
```

## File-level Ruff directive

The corresponding `ruff: noqa` directive suppresses every selected rule in the file.

```toml
target-version = "py315"
lint.select = ["F401", "F841"]
```

```py
# ruff: noqa

import os


def f():
    x = 1
```
