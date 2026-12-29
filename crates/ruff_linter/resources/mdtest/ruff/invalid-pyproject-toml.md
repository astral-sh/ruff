# `invalid-pyproject-toml` (`RUF200`)

```toml
[lint]
select = ["RUF200"]
```

## Reports an invalid `pyproject.toml`

`pyproject.toml`:

```toml
[project]
name = 1 # snapshot: invalid-pyproject-toml
```

```snapshot
error[RUF200]: Failed to parse pyproject.toml: invalid type: integer `1`, expected a string
 --> src/pyproject.toml:2:8
  |
2 | name = 1 # snapshot: invalid-pyproject-toml
  |        ^
```

## Respects per-file ignores

```toml
[lint]
select = ["RUF200"]
per-file-ignores = { "pyproject.toml" = ["RUF200"] }
```

`pyproject.toml`:

```toml
[project]
name = 1
```

## Invalid dependency specifier

```toml
target-version = "py315"
lint.select = ["RUF200"]
```

A dependency whose version constraints omit the comma between `>=1.1.0` and `<1.2` is reported.

`pyproject.toml`:

```toml
[project]
name = "hello-world"
version = "0.1.0"
# snapshot: invalid-pyproject-toml
dependencies = [
  "tinycss2>=1.1.0<1.2",
]

```

```snapshot
error[RUF200]: Failed to parse pyproject.toml: after parsing `1.1.0`, found `<1.2`, which is not part of a valid version
tinycss2>=1.1.0<1.2
        ^^^^^^^^^^^
 --> src/pyproject.toml:5:16
  |
5 |   dependencies = [
  |  ________________^
6 | |   "tinycss2>=1.1.0<1.2",
7 | | ]
  | |_^
```

## Invalid author metadata

```toml
target-version = "py315"
lint.select = ["RUF200"]
```

An author email must be a string. The diagnostic retains the full array range when the author name
contains combining Unicode characters.

`pyproject.toml`:

```toml
[project]
name = "hello-world"
version = "0.1.0"
# snapshot: invalid-pyproject-toml
authors = [
    { name = "Z͑ͫ̓ͪ̂ͫ̽͏̴̙̤̞͉͚̯̞̠͍A̴̵̜̰͔ͫ͗͢L̠ͨͧͩ͘G̴̻͈͍͔̹̑͗̎̅͛́Ǫ̵̹̻̝̳͂̌̌͘", email = 1 }
]

```

```snapshot
error[RUF200]: Failed to parse pyproject.toml: a table with 'name' and/or 'email' keys
 --> src/pyproject.toml:5:11
  |
5 |   authors = [
  |  ___________^
6 | |     { name = "Z͑ͫ̓ͪ̂ͫ̽͏̴̙̤̞͉͚̯̞̠͍A̴̵̜̰͔ͫ͗͢L̠ͨͧͩ͘G̴̻͈͍͔̹̑͗̎̅͛́Ǫ̵̹̻̝̳͂̌̌͘", email = 1 }
7 | | ]
  | |_^
```

## First invalid dependency in project metadata

```toml
target-version = "py315"
lint.select = ["RUF200"]
```

When project metadata contains several invalid values, Ruff reports the first parse failure: a URL
requirement without a package name in `dependencies`.

`pyproject.toml`:

```toml
[build-system]
requires = [ "maturin>=0.14", "numpy", "wheel", "patchelf",]
build-backend = "maturin"

[project]
name = "..."
license-files = [ "license.txt",]
requires-python = ">=3.8"
requires-dist = [ "maturin>=0.14", "...",]
# snapshot: invalid-pyproject-toml
dependencies = [ "packaging", "...",]
zip-safe = false
version = "..."
readme = "..."
description = "..."
classifiers = [ "...",]
[[project.authors]]
name = "..."
email = "..."

[project.urls]
homepage = "..."
documentation = "..."
repository = "..."

[project.optional-dependencies]
test = [ "coverage", "...",]
docs = [ "sphinx", "sphinx-rtd-theme",]
devel = []

[tool.maturin]
include = [ "...",]
bindings = "pyo3"
compatibility = "manylinux2014"

[tool.pytest.ini_options]
testpaths = [ "...",]
addopts = "--color=yes --tb=native --cov-report term --cov-report html:docs/dist_coverage --cov=aisdb --doctest-modules --envfile .env"

```

```snapshot
error[RUF200]: Failed to parse pyproject.toml: URL requirement must be preceded by a package name. Add the name of the package before the URL (e.g., `package_name @ /path/to/file`).
...
^^^
  --> src/pyproject.toml:11:16
   |
11 | dependencies = [ "packaging", "...",]
   |                ^^^^^^^^^^^^^^^^^^^^^^
```

## Valid build metadata

```toml
target-version = "py315"
lint.select = ["RUF200"]
```

A complete project can combine build requirements, environment markers, dynamic project fields,
optional dependencies, URLs, and unrelated tool configuration.

`pyproject.toml`:

```toml
# This is a valid pyproject.toml
# https://github.com/PyO3/maturin/blob/87ac3d9f74dd79ef2df9a20880b9f1fa23f9a437/pyproject.toml
[build-system]
requires = ["setuptools", "wheel>=0.36.2", "tomli>=1.1.0 ; python_version<'3.11'", "setuptools-rust>=1.4.0"]
build-backend = "setuptools.build_meta"

[project]
name = "maturin"
requires-python = ">=3.7"
classifiers = [
    "Topic :: Software Development :: Build Tools",
    "Programming Language :: Rust",
    "Programming Language :: Python :: Implementation :: CPython",
    "Programming Language :: Python :: Implementation :: PyPy",
]
dependencies = ["tomli>=1.1.0 ; python_version<'3.11'"]
dynamic = [
    "authors",
    "description",
    "license",
    "readme",
    "version"
]

[project.optional-dependencies]
zig = [
    "ziglang~=0.10.0",
]
patchelf = [
    "patchelf",
]

[project.urls]
"Source Code" = "https://github.com/PyO3/maturin"
Issues = "https://github.com/PyO3/maturin/issues"
Documentation = "https://maturin.rs"
Changelog = "https://maturin.rs/changelog.html"

[tool.maturin]
bindings = "bin"

[tool.black]
target_version = ['py37']
extend-exclude = '''
# Ignore cargo-generate templates
^/src/templates
'''

[tool.ruff]
line-length = 120
target-version = "py37"

[tool.mypy]
disallow_untyped_defs = true
disallow_incomplete_defs = true
warn_no_return = true
ignore_missing_imports = true

```

## PEP 639 license metadata

```toml
target-version = "py315"
lint.select = ["RUF200"]
```

A license expression and license-file patterns are accepted.

`pyproject.toml`:

```toml
[project]
name = "hello-world"
version = "0.1.0"
# PEP 639 - passing
license = "MIT OR GPL-2.0-or-later OR (FSFUL AND BSD-2-Clause)"
license-files = ["LICEN[CS]E*", "AUTHORS*", "licenses/LICENSE.MIT"]

```
