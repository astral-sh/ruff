# Legacy namespace packages

## `__import__("pkg_resources").declare_namespace`

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
__import__("pkg_resources").declare_namespace(__name__)
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
__import__("pkg_resources").declare_namespace(__name__)
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
__import__("pkg_resources").declare_namespace(__name__)
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow import __version__ as airflow_version
from airflow.providers.amazon import __version__ as amazon_provider_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
reveal_type(amazon_provider_version)  # revealed: Literal["9.15.0"]
```

## `__import__("pkgutil").extend_path`

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
__path__ = __import__("pkgutil").extend_path(__path__, __name__)
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
__path__ = __import__("pkgutil").extend_path(__path__, __name__)
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
__path__ = __import__("pkgutil").extend_path(__path__, __name__)
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow import __version__ as airflow_version
from airflow.providers.amazon import __version__ as amazon_provider_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
reveal_type(amazon_provider_version)  # revealed: Literal["9.15.0"]
```

## `pkgutil.extend_path`

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
import pkgutil

__path__ = pkgutil.extend_path(__path__, __name__)
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
import pkgutil

__path__ = pkgutil.extend_path(__path__, __name__)
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
import pkgutil

__path__ = pkgutil.extend_path(__path__, __name__)
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow import __version__ as airflow_version
from airflow.providers.amazon import __version__ as amazon_provider_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
reveal_type(amazon_provider_version)  # revealed: Literal["9.15.0"]
```

## A plugin directory before the package initializer

The plugin provides `pkg/extension.py` without a `pkg/__init__.py`. Python runs the host's
`__init__.py`, and `pkgutil.extend_path` appends the plugin directory to `pkg.__path__`. When both
directories provide `pkg.shared`, the host's copy wins.

```toml
[environment]
extra-paths = ["/plugin", "/host"]
```

`/plugin/pkg/extension.py`:

```py
source = "plugin"
```

`/plugin/pkg/shared.py`:

```py
source = "plugin"
```

`/host/pkg/__init__.py`:

```py
import pkgutil

__path__ = pkgutil.extend_path(__path__, __name__)
__version__ = "1.0"
```

`/host/pkg/shared.py`:

```py
source = "host"
```

`test.py`:

```py
import pkg
from pkg import extension, shared

reveal_type(pkg.__version__)  # revealed: Literal["1.0"]
reveal_type(extension.source)  # revealed: Literal["plugin"]
reveal_type(shared.source)  # revealed: Literal["host"]
```

## `from pkgutil import extend_path` with and without an alias

```toml
[environment]
extra-paths = ["/first", "/second"]
```

`/first/namespace/__init__.py`:

```py
from pkgutil import extend_path

__path__ = extend_path(__path__, __name__)
```

`/first/namespace/left.py`:

```py
value = 1
```

`/second/namespace/__init__.py`:

```py
from pkgutil import extend_path as _extend_path

__version__ = "1.0"
__path__ = _extend_path(__path__, __name__)
```

`/second/namespace/right.py`:

```py
value = 2
```

`test.py`:

```py
from namespace.left import value as left
from namespace.right import value as right

reveal_type(left)  # revealed: Literal[1]
reveal_type(right)  # revealed: Literal[2]
```

## Falling back to `pkgutil` when `pkg_resources` is unavailable

`namespace.left` lives under `/first` and `namespace.right` under `/second`. To resolve both
imports, ty needs to recognize a namespace declaration in each `__init__.py`.

```toml
[environment]
extra-paths = ["/first", "/second"]
```

`/first/namespace/__init__.py`:

```py
try:
    __import__("pkg_resources").declare_namespace(__name__)
except ImportError:
    import pkgutil

    __path__ = pkgutil.extend_path(__path__, __name__)
```

`/first/namespace/left.py`:

```py
value = 1
```

ty recognizes the `__import__` form of `declare_namespace` in the first `try` block. In the second
`__init__.py`, the only declaration ty recognizes is the `extend_path` call in the `except` block.

`/second/namespace/__init__.py`:

```py
try:
    import pkg_resources

    pkg_resources.declare_namespace(__name__)
except ImportError:
    from pkgutil import extend_path

    __path__ = extend_path(__path__, __name__)
```

`/second/namespace/right.py`:

```py
value = 2
```

`test.py`:

```py
from namespace.left import value as left
from namespace.right import value as right

reveal_type(left)  # revealed: Literal[1]
reveal_type(right)  # revealed: Literal[2]
```

## Normalized module identifiers

Python normalizes identifiers with NFKC, so a namespace declaration can refer to `pkgutil` without
its ASCII spelling appearing in the source. The namespace still includes modules from both search
paths.

```toml
[environment]
extra-paths = ["/first", "/second"]
```

`/first/namespace/__init__.py`:

```py
import ｐｋｇｕｔｉｌ

__path__ = ｐｋｇｕｔｉｌ.extend_path(__path__, __name__)
```

`/second/namespace/__init__.py`:

```py
import ｐｋｇｕｔｉｌ

__path__ = ｐｋｇｕｔｉｌ.extend_path(__path__, __name__)
```

`/second/namespace/child.py`:

```py
value = 1
```

`test.py`:

```py
from namespace.child import value

reveal_type(value)  # revealed: Literal[1]
```

## `extend_path` with keyword arguments

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
import pkgutil

__path__ = pkgutil.extend_path(name=__name__, path=__path__)
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
import pkgutil

__path__ = pkgutil.extend_path(name=__name__, path=__path__)
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
import pkgutil

__path__ = pkgutil.extend_path(name=__name__, path=__path__)
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow import __version__ as airflow_version
from airflow.providers.amazon import __version__ as amazon_provider_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
reveal_type(amazon_provider_version)  # revealed: Literal["9.15.0"]
```

## incorrect `__import__` arguments

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
__path__ = __import__("not_pkgutil").extend_path(__path__, __name__)
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
__path__ = __import__("not_pkgutil").extend_path(__path__, __name__)
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
__path__ = __import__("not_pkgutil").extend_path(__path__, __name__)
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow.providers.amazon import __version__ as amazon_provider_version  # error: [import-not-found]
from airflow import __version__ as airflow_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
```

## incorrect `extend_path` arguments

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
__path__ = __import__("pkgutil").extend_path(__path__, "other_module")
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
__path__ = __import__("pkgutil").extend_path(__path__, "other_module")
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
__path__ = __import__("pkgutil").extend_path(__path__, "other_module")
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow.providers.amazon import __version__ as amazon_provider_version  # error: [import-not-found]
from airflow import __version__ as airflow_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
```

## incorrect `__import__` arguments for `pkg_resources`

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
__import__("not_pkg_resources").declare_namespace(__name__)
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
__import__("not_pkg_resources").declare_namespace(__name__)
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
__import__("not_pkg_resources").declare_namespace(__name__)
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow.providers.amazon import __version__ as amazon_provider_version  # error: [import-not-found]
from airflow import __version__ as airflow_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
```

## incorrect `declare_namespace` arguments

```toml
[environment]
extra-paths = ["/airflow-core/src", "/providers/amazon/src/"]
```

`/airflow-core/src/airflow/__init__.py`:

```py
__import__("pkg_resources").declare_namespace("other_module")
__version__ = "3.2.0"
```

`/providers/amazon/src/airflow/__init__.py`:

```py
__import__("pkg_resources").declare_namespace("other_module")
```

`/providers/amazon/src/airflow/providers/__init__.py`:

```py
__import__("pkg_resources").declare_namespace("other_module")
```

`/providers/amazon/src/airflow/providers/amazon/__init__.py`:

```py
__version__ = "9.15.0"
```

`test.py`:

```py
from airflow.providers.amazon import __version__ as amazon_provider_version  # error: [import-not-found]
from airflow import __version__ as airflow_version

reveal_type(airflow_version)  # revealed: Literal["3.2.0"]
```
