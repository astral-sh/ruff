# `airflow3-incompatible-function-signature` (`AIR303`)

```toml
target-version = "py315"
lint.select = ["AIR303"]
```

## Airflow 3 signatures

Airflow 3 makes `create_asset` arguments keyword-only. Positional calls through a stored collector
are reported, while keyword-only calls and a call without arguments are accepted.

```py
from __future__ import annotations

from airflow.lineage.hook import HookLineageCollector

hlc = HookLineageCollector()
# snapshot: airflow3-incompatible-function-signature
hlc.create_asset("there")
# error: 5 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
hlc.create_asset("should", "be", "no", "posarg")
hlc.create_asset(name="but", uri="kwargs are ok")
hlc.create_asset()
```

```snapshot
error[AIR303]: `create_asset` signature is changed in Airflow 3.0
 --> src/mdtest_snippet.py:7:5
  |
7 | hlc.create_asset("there")
  |     ^^^^^^^^^^^^
help: Pass positional arguments as keyword arguments (e.g., `create_asset(uri=...)`)
```

The same check recognizes a collector constructed inline.

```py
HookLineageCollector().create_asset(name="but", uri="kwargs are ok")
# snapshot: airflow3-incompatible-function-signature
HookLineageCollector().create_asset("there")
# error: 24 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
HookLineageCollector().create_asset("should", "be", "no", "posarg")
```

```snapshot
error[AIR303]: `create_asset` signature is changed in Airflow 3.0
  --> src/mdtest_snippet.py:14:24
   |
14 | HookLineageCollector().create_asset("there")
   |                        ^^^^^^^^^^^^
help: Pass positional arguments as keyword arguments (e.g., `create_asset(uri=...)`)
```

Starred positional arguments are reported, including literal unpacking and calls with additional
keywords.

```py
args = ["uri_value"]
# error: 5 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
hlc.create_asset(*args)
# error: 24 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
HookLineageCollector().create_asset(*args)

# error: 5 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
hlc.create_asset(*["literal_uri"])
# error: 24 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
HookLineageCollector().create_asset(*["literal_uri"])

# error: 5 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
hlc.create_asset(*args, extra="value")
# error: 24 [airflow3-incompatible-function-signature] "`create_asset` signature is changed in Airflow 3.0"
HookLineageCollector().create_asset(*args, extra="value")
```

Double-starred keyword arguments are accepted.

```py
kwargs = {"uri": "value", "name": "test"}
hlc.create_asset(**kwargs)
HookLineageCollector().create_asset(**kwargs)

```

For `Dataset`, passing a dictionary as the second positional argument is reported. This includes
dictionary literals, constructors, variables, and comprehensions.

```py
from airflow import Dataset

extra_params = {"extra": "metadata"}

# snapshot: airflow3-incompatible-function-signature
Dataset("ds1", {"extra": "metadata"})

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds1", {})

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds1", dict())

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds1", extra_params)

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds1", {k: v for k, v in zip(["extra"], ["metadata"])})
```

```snapshot
error[AIR303]: `Dataset` signature is changed in Airflow 3.0
  --> src/mdtest_snippet.py:41:1
   |
41 | Dataset("ds1", {"extra": "metadata"})
   | ^^^^^^^
help: Use keyword argument `extra` instead of passing a dict as the second positional argument (e.g., `Asset(name=..., uri=..., extra=...)`)
```

Omitting the argument or passing `extra` by keyword is accepted.

```py
Dataset("ds1")

Dataset("ds1", extra={"key": "value"})

Dataset(uri="ds1", extra={"key": "value"})
```

The same check applies to `Dataset` imported from `airflow.datasets`.

```py
from airflow.datasets import Dataset

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds2", {"extra": "metadata"})

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds2", {})

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds2", dict())

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds2", extra_params)

# error: 1 [airflow3-incompatible-function-signature] "`Dataset` signature is changed in Airflow 3.0"
Dataset("ds2", {k: v for k, v in zip(["extra"], ["metadata"])})

Dataset("ds2")

Dataset("ds2", extra={"key": "value"})

Dataset(uri="ds2", extra={"key": "value"})
```

The SDK’s `Asset` constructor follows the same argument rule.

```py
from airflow.sdk import Asset

# snapshot: airflow3-incompatible-function-signature
Asset("asset1", {"extra": "metadata"})

# error: 1 [airflow3-incompatible-function-signature] "`Asset` signature is changed in Airflow 3.0"
Asset("asset1", {})

# error: 1 [airflow3-incompatible-function-signature] "`Asset` signature is changed in Airflow 3.0"
Asset("asset1", dict())

# error: 1 [airflow3-incompatible-function-signature] "`Asset` signature is changed in Airflow 3.0"
Asset("asset1", extra_params)

# error: 1 [airflow3-incompatible-function-signature] "`Asset` signature is changed in Airflow 3.0"
Asset("asset1", {k: v for k, v in zip(["extra"], ["metadata"])})

Asset("asset1")

Asset("asset1", extra={"key": "value"})

Asset(uri="asset1", extra={"key": "value"})
```

```snapshot
error[AIR303]: `Asset` signature is changed in Airflow 3.0
  --> src/mdtest_snippet.py:84:1
   |
84 | Asset("asset1", {"extra": "metadata"})
   | ^^^^^
help: Use keyword argument `extra` instead of passing a dict as the second positional argument (e.g., `Asset(name=..., uri=..., extra=...)`)
```

An operator-link subclass using the old `get_link(self, operator, dttm)` signature is reported.

```py
from airflow.models.baseoperatorlink import BaseOperatorLink

class DeprecatedOperatorLink1(BaseOperatorLink):
    # snapshot: airflow3-incompatible-function-signature
    def get_link(self, operator, dttm):
        pass
```

```snapshot
error[AIR303]: `get_link` signature is changed in Airflow 3.0
   --> src/mdtest_snippet.py:107:9
    |
107 |     def get_link(self, operator, dttm):
    |         ^^^^^^^^
help: Use `def get_link(self, operator, *, ti_key)` or `def get_link(self, operator, ti_key)` as the method signature.
```

A `ti_key` parameter is accepted positionally or as a keyword-only argument, including signatures
with additional keyword parameters or variadic arguments.

```py
class ValidOperatorLink1(BaseOperatorLink):
    def get_link(self, operator, *, ti_key):
        pass

class ValidOperatorLink2(BaseOperatorLink):
    def get_link(self, operator, ti_key):
        pass

class ValidOperatorLink3(BaseOperatorLink):
    def get_link(self, operator, *, ti_key, extra=None):
        pass

class ValidOperatorLink4(BaseOperatorLink):
    def get_link(self, operator, *args, ti_key):
        pass

class ValidOperatorLink5(BaseOperatorLink):
    def get_link(self, operator, *, ti_key, **kwargs):
        pass
```

Missing `ti_key`, an extra positional parameter, or a different keyword-only parameter is reported.

```py
class InvalidOperatorLink1(BaseOperatorLink):
    # error: 9 [airflow3-incompatible-function-signature] "`get_link` signature is changed in Airflow 3.0"
    def get_link(self, operator):
        pass

class InvalidOperatorLink2(BaseOperatorLink):
    # error: 9 [airflow3-incompatible-function-signature] "`get_link` signature is changed in Airflow 3.0"
    def get_link(self, operator, ti_key, extra):
        pass

class InvalidOperatorLink3(BaseOperatorLink):
    # error: 9 [airflow3-incompatible-function-signature] "`get_link` signature is changed in Airflow 3.0"
    def get_link(self, operator, *, something):
        pass
```

An unrelated class method or a standalone function is outside the check.

```py
class NotOperatorLinkSubclass:
    def get_link(self, operator, dttm):
        pass

def get_link(operator, dttm):
    pass
```

The same signature check applies to a subclass of the SDK’s `BaseOperatorLink`.

```py
from airflow.sdk import BaseOperatorLink

class DeprecatedOperatorLink2(BaseOperatorLink):
    # error: 9 [airflow3-incompatible-function-signature] "`get_link` signature is changed in Airflow 3.0"
    def get_link(self, operator, dttm):
        pass
```

Its supported `ti_key` forms are accepted too.

```py
class ValidOperatorLink6(BaseOperatorLink):
    def get_link(self, operator, *, ti_key):
        pass

class ValidOperatorLink7(BaseOperatorLink):
    def get_link(self, operator, ti_key):
        pass

class ValidOperatorLink8(BaseOperatorLink):
    def get_link(self, operator, *, ti_key, extra=None):
        pass

class ValidOperatorLink9(BaseOperatorLink):
    def get_link(self, operator, *args, ti_key):
        pass

class ValidOperatorLink10(BaseOperatorLink):
    def get_link(self, operator, *, ti_key, **kwargs):
        pass
```

The invalid signatures are still reported for the SDK base class.

```py
class InvalidOperatorLink4(BaseOperatorLink):
    # error: 9 [airflow3-incompatible-function-signature] "`get_link` signature is changed in Airflow 3.0"
    def get_link(self, operator):
        pass

class InvalidOperatorLink5(BaseOperatorLink):
    # error: 9 [airflow3-incompatible-function-signature] "`get_link` signature is changed in Airflow 3.0"
    def get_link(self, operator, ti_key, extra):
        pass

class InvalidOperatorLink6(BaseOperatorLink):
    # error: 9 [airflow3-incompatible-function-signature] "`get_link` signature is changed in Airflow 3.0"
    def get_link(self, operator, *, something):
        pass
```

Unrelated classes and standalone functions remain accepted.

```py
class NotOperatorLinkSubclass2:
    def get_link(self, operator, dttm):
        pass

def get_link(operator, dttm):
    pass

```
