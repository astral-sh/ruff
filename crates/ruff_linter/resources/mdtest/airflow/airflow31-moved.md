# `airflow31-moved` (`AIR321`)

```toml
preview = true
target-version = "py315"
lint.select = ["AIR321"]
```

## Setup and teardown

These names moved into an internal SDK module, so Ruff reports them without an automatic fix.

```py
from __future__ import annotations
from airflow.utils.setup_teardown import (
    BaseSetupTeardownContext,
    SetupTeardownContext,
)
```

```py
# snapshot: airflow31-moved
BaseSetupTeardownContext()
```

```snapshot
error[AIR321]: `airflow.utils.setup_teardown.BaseSetupTeardownContext` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:7:1
  |
7 | BaseSetupTeardownContext()
  | ^^^^^^^^^^^^^^^^^^^^^^^^
help: `BaseSetupTeardownContext` has been moved to `airflow.sdk.definitions._internal.setup_teardown` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

```py
# snapshot: airflow31-moved
SetupTeardownContext()
```

```snapshot
error[AIR321]: `airflow.utils.setup_teardown.SetupTeardownContext` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:9:1
  |
9 | SetupTeardownContext()
  | ^^^^^^^^^^^^^^^^^^^^
help: `SetupTeardownContext` has been moved to `airflow.sdk.definitions._internal.setup_teardown` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

## XCom

The XCom return key moved to an internal module and has no automatic fix.

```py
from __future__ import annotations
from airflow.utils.xcom import XCOM_RETURN_KEY
```

```py
# snapshot: airflow31-moved
XCOM_RETURN_KEY
```

```snapshot
error[AIR321]: `airflow.utils.xcom.XCOM_RETURN_KEY` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:4:1
  |
4 | XCOM_RETURN_KEY
  | ^^^^^^^^^^^^^^^
help: `XCOM_RETURN_KEY` has been moved to `airflow.models.xcom` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

## Task groups

`TaskGroup` moved to the task SDK.

```py
from __future__ import annotations
from airflow.utils.task_group import TaskGroup
```

```py
# snapshot: airflow31-moved
TaskGroup()
```

```snapshot
error[AIR321]: `airflow.utils.task_group.TaskGroup` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:4:1
  |
4 | TaskGroup()
  | ^^^^^^^^^
help: `TaskGroup` has been moved to `airflow.sdk` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
  |
1 | from __future__ import annotations
  - from airflow.utils.task_group import TaskGroup
2 + from airflow.sdk import TaskGroup
3 | # snapshot: airflow31-moved
  |
note: This is an unsafe fix and may change runtime behavior
```

## Timezone utilities

Timezone utilities moved to `airflow.sdk.timezone`.

```py
from __future__ import annotations
from datetime import datetime as dt
from airflow.utils.timezone import (
    coerce_datetime,
    convert_to_utc,
    datetime,
    make_naive,
    parse,
    utc,
    utcnow,
)

current_time = dt.now()
```

```py
# snapshot: airflow31-moved
coerce_datetime(v=current_time, tz=None)
```

```snapshot
error[AIR321]: `airflow.utils.timezone.coerce_datetime` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:15:1
   |
15 | coerce_datetime(v=current_time, tz=None)
   | ^^^^^^^^^^^^^^^
help: `coerce_datetime` has been moved to `airflow.sdk.timezone` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
   |
3  | from airflow.utils.timezone import (
   -     coerce_datetime,
4  |     convert_to_utc,
--------------------------------------------------------------------------------
10 | )
11 + from airflow.sdk.timezone import coerce_datetime
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
convert_to_utc(current_time)
```

```snapshot
error[AIR321]: `airflow.utils.timezone.convert_to_utc` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:17:1
   |
17 | convert_to_utc(current_time)
   | ^^^^^^^^^^^^^^
help: `convert_to_utc` has been moved to `airflow.sdk.timezone` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
   |
4  |     coerce_datetime,
   -     convert_to_utc,
5  |     datetime,
--------------------------------------------------------------------------------
10 | )
11 + from airflow.sdk.timezone import convert_to_utc
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
datetime(2026, 1, 1, 21, 30, 0)
```

```snapshot
error[AIR321]: `airflow.utils.timezone.datetime` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:19:1
   |
19 | datetime(2026, 1, 1, 21, 30, 0)
   | ^^^^^^^^
help: `datetime` has been moved to `airflow.sdk.timezone` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
   |
5  |     convert_to_utc,
   -     datetime,
6  |     make_naive,
--------------------------------------------------------------------------------
10 | )
11 + from airflow.sdk.timezone import datetime
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
make_naive(current_time, tz=None)
```

```snapshot
error[AIR321]: `airflow.utils.timezone.make_naive` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:21:1
   |
21 | make_naive(current_time, tz=None)
   | ^^^^^^^^^^
help: `make_naive` has been moved to `airflow.sdk.timezone` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
   |
6  |     datetime,
   -     make_naive,
7  |     parse,
8  |     utc,
9  |     utcnow,
10 | )
11 + from airflow.sdk.timezone import make_naive
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
parse("2026-01-01 21:30:00")
```

```snapshot
error[AIR321]: `airflow.utils.timezone.parse` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:23:1
   |
23 | parse("2026-01-01 21:30:00")
   | ^^^^^
help: `parse` has been moved to `airflow.sdk.timezone` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
   |
7  |     make_naive,
   -     parse,
8  |     utc,
9  |     utcnow,
10 | )
11 + from airflow.sdk.timezone import parse
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
utc
```

```snapshot
error[AIR321]: `airflow.utils.timezone.utc` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:25:1
   |
25 | utc
   | ^^^
help: `utc` has been moved to `airflow.sdk.timezone` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
   |
8  |     parse,
   -     utc,
9  |     utcnow,
10 | )
11 + from airflow.sdk.timezone import utc
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
utcnow()
```

```snapshot
error[AIR321]: `airflow.utils.timezone.utcnow` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:27:1
   |
27 | utcnow()
   | ^^^^^^
help: `utcnow` has been moved to `airflow.sdk.timezone` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
   |
9  |     utc,
   -     utcnow,
10 | )
11 + from airflow.sdk.timezone import utcnow
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Decorator utilities

Decorator utilities moved to an internal SDK module and have no automatic fix.

```py
from __future__ import annotations
from airflow.utils.decorators import (
    remove_task_decorator,
    fixup_decorator_warning_stack,
)
```

```py
# snapshot: airflow31-moved
remove_task_decorator()
```

```snapshot
error[AIR321]: `airflow.utils.decorators.remove_task_decorator` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:7:1
  |
7 | remove_task_decorator()
  | ^^^^^^^^^^^^^^^^^^^^^
help: `remove_task_decorator` has been moved to `airflow.sdk.definitions._internal.decorators` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

```py
# snapshot: airflow31-moved
fixup_decorator_warning_stack()
```

```snapshot
error[AIR321]: `airflow.utils.decorators.fixup_decorator_warning_stack` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:9:1
  |
9 | fixup_decorator_warning_stack()
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: `fixup_decorator_warning_stack` has been moved to `airflow.sdk.definitions._internal.decorators` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

## Abstract operators

Abstract operator internals moved to an internal SDK module and have no automatic fix.

```py
from __future__ import annotations
from airflow.models.abstractoperator import (
    AbstractOperator,
    NotMapped,
    TaskStateChangeCallback,
)
```

```py
# snapshot: airflow31-moved
AbstractOperator()
```

```snapshot
error[AIR321]: `airflow.models.abstractoperator.AbstractOperator` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:8:1
  |
8 | AbstractOperator()
  | ^^^^^^^^^^^^^^^^
help: `AbstractOperator` has been moved to `airflow.sdk.definitions._internal.abstractoperator` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

```py
# snapshot: airflow31-moved
NotMapped()
```

```snapshot
error[AIR321]: `airflow.models.abstractoperator.NotMapped` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:10:1
   |
10 | NotMapped()
   | ^^^^^^^^^
help: `NotMapped` has been moved to `airflow.sdk.definitions._internal.abstractoperator` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

```py
# snapshot: airflow31-moved
TaskStateChangeCallback()
```

```snapshot
error[AIR321]: `airflow.models.abstractoperator.TaskStateChangeCallback` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:12:1
   |
12 | TaskStateChangeCallback()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: `TaskStateChangeCallback` has been moved to `airflow.sdk.definitions._internal.abstractoperator` since Airflow 3.1. This is an internal module which is not suggested to be used and is subject to change without notice.
```

## Base operators

`BaseOperator` moved to the task SDK.

```py
from __future__ import annotations
from airflow.models.baseoperator import BaseOperator
```

```py
# snapshot: airflow31-moved
BaseOperator()
```

```snapshot
error[AIR321]: `airflow.models.baseoperator.BaseOperator` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:4:1
  |
4 | BaseOperator()
  | ^^^^^^^^^^^^
help: `BaseOperator` has been moved to `airflow.sdk` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
  |
1 | from __future__ import annotations
  - from airflow.models.baseoperator import BaseOperator
2 + from airflow.sdk import BaseOperator
3 | # snapshot: airflow31-moved
  |
note: This is an unsafe fix and may change runtime behavior
```

## Macros

Macro replacements depend on the installed task SDK version.

```py
from __future__ import annotations

from datetime import datetime as dt
from airflow.macros import (
    ds_add,
    ds_format,
    datetime_diff_for_humans,
    ds_format_locale,
)
```

```py
# snapshot: airflow31-moved
ds_add("2026-01-01", 5)
```

```snapshot
error[AIR321]: `airflow.macros.ds_add` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:11:1
   |
11 | ds_add("2026-01-01", 5)
   | ^^^^^^
help: `ds_add` has been moved to `airflow.sdk.execution_time.macros` since Airflow 3.1. Requires `apache-airflow-task-sdk>=1.1.0,<=1.1.6`. For `apache-airflow-task-sdk>=1.1.7`, import from `airflow.sdk` instead.
   |
4  | from airflow.macros import (
   -     ds_add,
5  |     ds_format,
6  |     datetime_diff_for_humans,
7  |     ds_format_locale,
8  | )
9  + from airflow.sdk.execution_time.macros import ds_add
10 | # snapshot: airflow31-moved
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
ds_format("2026-01-01", "%Y-%m-%d", "%m-%d-%y")
```

```snapshot
error[AIR321]: `airflow.macros.ds_format` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:13:1
   |
13 | ds_format("2026-01-01", "%Y-%m-%d", "%m-%d-%y")
   | ^^^^^^^^^
help: `ds_format` has been moved to `airflow.sdk.execution_time.macros` since Airflow 3.1. Requires `apache-airflow-task-sdk>=1.1.0,<=1.1.6`. For `apache-airflow-task-sdk>=1.1.7`, import from `airflow.sdk` instead.
   |
5  |     ds_add,
   -     ds_format,
6  |     datetime_diff_for_humans,
7  |     ds_format_locale,
8  | )
9  + from airflow.sdk.execution_time.macros import ds_format
10 | # snapshot: airflow31-moved
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
datetime_diff_for_humans(
    dt(2026, 1, 1, 21, 30, 0),
    since=dt(2026, 1, 2, 21, 30, 0),
)
```

```snapshot
error[AIR321]: `airflow.macros.datetime_diff_for_humans` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:15:1
   |
15 | datetime_diff_for_humans(
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: `datetime_diff_for_humans` has been moved to `airflow.sdk.execution_time.macros` since Airflow 3.1. Requires `apache-airflow-task-sdk>=1.1.0,<=1.1.6`. For `apache-airflow-task-sdk>=1.1.7`, import from `airflow.sdk` instead.
   |
6  |     ds_format,
   -     datetime_diff_for_humans,
7  |     ds_format_locale,
8  | )
9  + from airflow.sdk.execution_time.macros import datetime_diff_for_humans
10 | # snapshot: airflow31-moved
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
ds_format_locale("01/01/2026", "%d/%m/%Y", "EEEE dd MMMM yyyy", "en_US")
```

```snapshot
error[AIR321]: `airflow.macros.ds_format_locale` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:20:1
   |
20 | ds_format_locale("01/01/2026", "%d/%m/%Y", "EEEE dd MMMM yyyy", "en_US")
   | ^^^^^^^^^^^^^^^^
help: `ds_format_locale` has been moved to `airflow.sdk.execution_time.macros` since Airflow 3.1. Requires `apache-airflow-task-sdk>=1.1.0,<=1.1.6`. For `apache-airflow-task-sdk>=1.1.7`, import from `airflow.sdk` instead.
   |
7  |     datetime_diff_for_humans,
   -     ds_format_locale,
8  | )
9  + from airflow.sdk.execution_time.macros import ds_format_locale
10 | # snapshot: airflow31-moved
   |
note: This is an unsafe fix and may change runtime behavior
```

## I/O

I/O helpers moved to `airflow.sdk.io`.

```py
from __future__ import annotations
from airflow.io import (
    get_fs,
    has_fs,
    Properties,
)
```

```py
# snapshot: airflow31-moved
get_fs()
```

```snapshot
error[AIR321]: `airflow.io.get_fs` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:8:1
  |
8 | get_fs()
  | ^^^^^^
help: `get_fs` has been moved to `airflow.sdk.io` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
  |
2 | from airflow.io import (
  -     get_fs,
3 |     has_fs,
4 |     Properties,
5 | )
6 + from airflow.sdk.io import get_fs
7 | # snapshot: airflow31-moved
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
has_fs()
```

```snapshot
error[AIR321]: `airflow.io.has_fs` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:10:1
   |
10 | has_fs()
   | ^^^^^^
help: `has_fs` has been moved to `airflow.sdk.io` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
  |
3 |     get_fs,
  -     has_fs,
4 |     Properties,
5 | )
6 + from airflow.sdk.io import has_fs
7 | # snapshot: airflow31-moved
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow31-moved
Properties()
```

```snapshot
error[AIR321]: `airflow.io.Properties` is moved in Airflow 3.1
  --> src/mdtest_snippet.py:12:1
   |
12 | Properties()
   | ^^^^^^^^^^
help: `Properties` has been moved to `airflow.sdk.io` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
  |
4 |     has_fs,
  -     Properties,
5 | )
6 + from airflow.sdk.io import Properties
7 | # snapshot: airflow31-moved
  |
note: This is an unsafe fix and may change runtime behavior
```

## Secrets and hooks

The cache and base hook moved to the task SDK.

```py
from __future__ import annotations
from airflow.secrets.cache import SecretCache
```

```py
# snapshot: airflow31-moved
SecretCache()
```

```snapshot
error[AIR321]: `airflow.secrets.cache.SecretCache` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:4:1
  |
4 | SecretCache()
  | ^^^^^^^^^^^
help: `SecretCache` has been moved to `airflow.sdk` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
  |
1 | from __future__ import annotations
  - from airflow.secrets.cache import SecretCache
2 + from airflow.sdk import SecretCache
3 | # snapshot: airflow31-moved
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
from airflow.hooks.base import BaseHook
```

```py
# snapshot: airflow31-moved
BaseHook()
```

```snapshot
error[AIR321]: `airflow.hooks.base.BaseHook` is moved in Airflow 3.1
 --> src/mdtest_snippet.py:7:1
  |
7 | BaseHook()
  | ^^^^^^^^
help: `BaseHook` has been moved to `airflow.sdk` since Airflow 3.1 (with apache-airflow-task-sdk>=1.1.0).
  |
4 | SecretCache()
  - from airflow.hooks.base import BaseHook
5 + from airflow.sdk import BaseHook
6 | # snapshot: airflow31-moved
  |
note: This is an unsafe fix and may change runtime behavior
```
