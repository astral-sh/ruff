# `airflow3-removal` (`AIR301`)

```toml
target-version = "py315"
lint.select = ["AIR301"]
```

## Removed names

The old Python-version constants are removed from the Airflow root.

```py
from __future__ import annotations

from airflow import (
    PY36,
    PY37,
    PY38,
    PY39,
    PY310,
    PY311,
    PY312,
)
from airflow.api_connexion.security import requires_access
from airflow.contrib.aws_athena_hook import AWSAthenaHook
from airflow.datasets import DatasetAliasEvent, DatasetEvent
from airflow.operators.postgres_operator import Mapping
from airflow.operators.subdag import SubDagOperator
from airflow.secrets.local_filesystem import LocalFilesystemBackend
from airflow.triggers.external_task import TaskStateTrigger
from airflow.utils import dates
from airflow.utils.dag_cycle_tester import test_cycle
from airflow.utils.dates import (
    date_range,
    datetime_to_nano,
    days_ago,
    infer_time_unit,
    parse_execution_date,
    round_time,
    scale_time_units,
)
from airflow.utils.db import create_session
from airflow.utils.file import mkdirs
from airflow.utils.state import SHUTDOWN, terminating_states
from airflow.utils.trigger_rule import TriggerRule
from airflow.www.auth import has_access, has_access_dataset
from airflow.www.utils import get_sensitive_variables_fields, should_hide_value_for_key

# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
PY36, PY37, PY38, PY39, PY310, PY311, PY312

```

```snapshot
error[AIR301]: `airflow.PY36` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:1
   |
44 | PY36, PY37, PY38, PY39, PY310, PY311, PY312
   | ^^^^
help: Use `sys.version_info` instead

error[AIR301]: `airflow.PY37` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:7
   |
44 | PY36, PY37, PY38, PY39, PY310, PY311, PY312
   |       ^^^^
help: Use `sys.version_info` instead

error[AIR301]: `airflow.PY38` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:13
   |
44 | PY36, PY37, PY38, PY39, PY310, PY311, PY312
   |             ^^^^
help: Use `sys.version_info` instead

error[AIR301]: `airflow.PY39` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:19
   |
44 | PY36, PY37, PY38, PY39, PY310, PY311, PY312
   |                   ^^^^
help: Use `sys.version_info` instead

error[AIR301]: `airflow.PY310` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:25
   |
44 | PY36, PY37, PY38, PY39, PY310, PY311, PY312
   |                         ^^^^^
help: Use `sys.version_info` instead

error[AIR301]: `airflow.PY311` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:32
   |
44 | PY36, PY37, PY38, PY39, PY310, PY311, PY312
   |                                ^^^^^
help: Use `sys.version_info` instead

error[AIR301]: `airflow.PY312` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:39
   |
44 | PY36, PY37, PY38, PY39, PY310, PY311, PY312
   |                                       ^^^^^
help: Use `sys.version_info` instead
```

Legacy access-control and contributed hook names are reported.

```py
# snapshot: airflow3-removal
requires_access

# snapshot: airflow3-removal
AWSAthenaHook()


```

```snapshot
error[AIR301]: `airflow.api_connexion.security.requires_access` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:47:1
   |
47 | requires_access
   | ^^^^^^^^^^^^^^^
help: Use `airflow.api_fastapi.core_api.security.requires_access_*` instead

error[AIR301]: `airflow.contrib.aws_athena_hook.AWSAthenaHook` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:50:1
   |
50 | AWSAthenaHook()
   | ^^^^^^^^^^^^^
help: The whole `airflow.contrib` module has been removed.
```

Removed dataset events, SubDAG and Postgres operator names are reported; constructing the local filesystem backend alone is accepted.

```py
# snapshot: airflow3-removal
DatasetAliasEvent()
# snapshot: airflow3-removal
DatasetEvent()


# snapshot: airflow3-removal
SubDagOperator()

# snapshot: airflow3-removal
Mapping()

LocalFilesystemBackend()


```

```snapshot
error[AIR301]: `airflow.datasets.DatasetAliasEvent` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:54:1
   |
54 | DatasetAliasEvent()
   | ^^^^^^^^^^^^^^^^^

error[AIR301]: `airflow.datasets.DatasetEvent` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:56:1
   |
56 | DatasetEvent()
   | ^^^^^^^^^^^^
help: `DatasetEvent` has been made private in Airflow 3. Use `dict[str, Any]` for the time being. An `AssetEvent` type will be added to the apache-airflow-task-sdk in a future version.

error[AIR301]: `airflow.operators.subdag.SubDagOperator` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:60:1
   |
60 | SubDagOperator()
   | ^^^^^^^^^^^^^^
help: The whole `airflow.subdag` module has been removed.

error[AIR301]: `airflow.operators.postgres_operator.Mapping` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:63:1
   |
63 | Mapping()
   | ^^^^^^^
```

The external-task trigger and removed date utilities are recognized through both module and direct imports.

```py
# snapshot: airflow3-removal
TaskStateTrigger()

# snapshot: airflow3-removal
dates.date_range
# snapshot: airflow3-removal
dates.days_ago

# snapshot: airflow3-removal
date_range
# snapshot: airflow3-removal
days_ago
# snapshot: airflow3-removal
infer_time_unit
# snapshot: airflow3-removal
parse_execution_date
# snapshot: airflow3-removal
round_time
# snapshot: airflow3-removal
scale_time_units

```

```snapshot
error[AIR301]: `airflow.triggers.external_task.TaskStateTrigger` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:69:1
   |
69 | TaskStateTrigger()
   | ^^^^^^^^^^^^^^^^

error[AIR301]: `airflow.utils.dates.date_range` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:72:1
   |
72 | dates.date_range
   | ^^^^^^^^^^^^^^^^

error[AIR301]: `airflow.utils.dates.days_ago` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:74:1
   |
74 | dates.days_ago
   | ^^^^^^^^^^^^^^
help: Use `pendulum.today('UTC').add(days=-N, ...)` instead

error[AIR301]: `airflow.utils.dates.date_range` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:77:1
   |
77 | date_range
   | ^^^^^^^^^^

error[AIR301]: `airflow.utils.dates.days_ago` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:79:1
   |
79 | days_ago
   | ^^^^^^^^
help: Use `pendulum.today('UTC').add(days=-N, ...)` instead

error[AIR301]: `airflow.utils.dates.infer_time_unit` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:81:1
   |
81 | infer_time_unit
   | ^^^^^^^^^^^^^^^

error[AIR301]: `airflow.utils.dates.parse_execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:83:1
   |
83 | parse_execution_date
   | ^^^^^^^^^^^^^^^^^^^^

error[AIR301]: `airflow.utils.dates.round_time` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:85:1
   |
85 | round_time
   | ^^^^^^^^^^

error[AIR301]: `airflow.utils.dates.scale_time_units` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:87:1
   |
87 | scale_time_units
   | ^^^^^^^^^^^^^^^^
```

`datetime_to_nano` remains accepted through either import form.

```py
datetime_to_nano
dates.datetime_to_nano

```

DAG-cycle, database, filesystem, and state utilities have removed names.

```py
# snapshot: airflow3-removal
test_cycle


# snapshot: airflow3-removal
create_session


# snapshot: airflow3-removal
mkdirs


# snapshot: airflow3-removal
SHUTDOWN
# snapshot: airflow3-removal
terminating_states

```

```snapshot
error[AIR301]: `airflow.utils.dag_cycle_tester.test_cycle` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:93:1
   |
93 | test_cycle
   | ^^^^^^^^^^

error[AIR301]: `airflow.utils.db.create_session` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:97:1
   |
97 | create_session
   | ^^^^^^^^^^^^^^

error[AIR301]: `airflow.utils.file.mkdirs` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:101:1
    |
101 | mkdirs
    | ^^^^^^
help: Use `pathlib.Path({path}).mkdir` instead

error[AIR301]: `airflow.utils.state.SHUTDOWN` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:105:1
    |
105 | SHUTDOWN
    | ^^^^^^^^

error[AIR301]: `airflow.utils.state.terminating_states` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:107:1
    |
107 | terminating_states
    | ^^^^^^^^^^^^^^^^^^
```

The old trigger-rule value and web authentication/utilities are also reported.

```py
# snapshot: airflow3-removal
TriggerRule.DUMMY


# snapshot: airflow3-removal
has_access
# snapshot: airflow3-removal
has_access_dataset

# snapshot: airflow3-removal
get_sensitive_variables_fields
# snapshot: airflow3-removal
should_hide_value_for_key

```

```snapshot
error[AIR301]: `airflow.utils.trigger_rule.TriggerRule.DUMMY` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:110:1
    |
110 | TriggerRule.DUMMY
    | ^^^^^^^^^^^^^^^^^

error[AIR301]: `airflow.www.auth.has_access` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:114:1
    |
114 | has_access
    | ^^^^^^^^^^

error[AIR301]: `airflow.www.auth.has_access_dataset` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:116:1
    |
116 | has_access_dataset
    | ^^^^^^^^^^^^^^^^^^

error[AIR301]: `airflow.www.utils.get_sensitive_variables_fields` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:119:1
    |
119 | get_sensitive_variables_fields
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error[AIR301]: `airflow.www.utils.should_hide_value_for_key` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:121:1
    |
121 | should_hide_value_for_key
    | ^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Removed names with replacements

Dataset-related security and resource-detail names have replacements.

```py
from __future__ import annotations

from airflow.api_connexion.security import requires_access_dataset
from airflow.auth.managers.models.resource_details import (
    DatasetDetails,
)
from airflow.datasets.manager import (
    DatasetManager,
    dataset_manager,
    resolve_dataset_manager,
)
from airflow.lineage.hook import DatasetLineageInfo
from airflow.metrics.validators import AllowListValidator, BlockListValidator
from airflow.secrets.local_filesystem import load_connections
from airflow.security.permissions import RESOURCE_DATASET

# snapshot: airflow3-removal
requires_access_dataset()

# snapshot: airflow3-removal
DatasetDetails()

```

```snapshot
error[AIR301]: `airflow.api_connexion.security.requires_access_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:18:1
   |
18 | requires_access_dataset()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `requires_access_asset` from `airflow.api_fastapi.core_api.security` instead.
   |
15 | from airflow.security.permissions import RESOURCE_DATASET
16 + from airflow.api_fastapi.core_api.security import requires_access_asset
17 |
18 | # snapshot: airflow3-removal
   - requires_access_dataset()
19 + requires_access_asset()
20 |
   |

error[AIR301]: `airflow.auth.managers.models.resource_details.DatasetDetails` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:21:1
   |
21 | DatasetDetails()
   | ^^^^^^^^^^^^^^
help: Use `AssetDetails` from `airflow.api_fastapi.auth.managers.models.resource_details` instead.
   |
15 | from airflow.security.permissions import RESOURCE_DATASET
16 + from airflow.api_fastapi.auth.managers.models.resource_details import AssetDetails
17 |
--------------------------------------------------------------------------------
21 | # snapshot: airflow3-removal
   - DatasetDetails()
22 + AssetDetails()
23 |
   |
```

Dataset manager and lineage names have their own replacements.

```py
# snapshot: airflow3-removal
DatasetManager()
# snapshot: airflow3-removal
dataset_manager()
# snapshot: airflow3-removal
resolve_dataset_manager()

# snapshot: airflow3-removal
DatasetLineageInfo()

```

```snapshot
error[AIR301]: `airflow.datasets.manager.DatasetManager` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:24:1
   |
24 | DatasetManager()
   | ^^^^^^^^^^^^^^
help: Use `AssetManager` from `airflow.assets.manager` instead.
   |
15 | from airflow.security.permissions import RESOURCE_DATASET
16 + from airflow.assets.manager import AssetManager
17 |
--------------------------------------------------------------------------------
24 | # snapshot: airflow3-removal
   - DatasetManager()
25 + AssetManager()
26 | # snapshot: airflow3-removal
   |

error[AIR301]: `airflow.datasets.manager.dataset_manager` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:26:1
   |
26 | dataset_manager()
   | ^^^^^^^^^^^^^^^
help: Use `asset_manager` from `airflow.assets.manager` instead.
   |
15 | from airflow.security.permissions import RESOURCE_DATASET
16 + from airflow.assets.manager import asset_manager
17 |
--------------------------------------------------------------------------------
26 | # snapshot: airflow3-removal
   - dataset_manager()
27 + asset_manager()
28 | # snapshot: airflow3-removal
   |

error[AIR301]: `airflow.datasets.manager.resolve_dataset_manager` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:28:1
   |
28 | resolve_dataset_manager()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `resolve_asset_manager` from `airflow.assets.manager` instead.
   |
15 | from airflow.security.permissions import RESOURCE_DATASET
16 + from airflow.assets.manager import resolve_asset_manager
17 |
--------------------------------------------------------------------------------
28 | # snapshot: airflow3-removal
   - resolve_dataset_manager()
29 + resolve_asset_manager()
30 |
   |

error[AIR301]: `airflow.lineage.hook.DatasetLineageInfo` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:31:1
   |
31 | DatasetLineageInfo()
   | ^^^^^^^^^^^^^^^^^^
help: Use `AssetLineageInfo` from `airflow.lineage.hook` instead.
   |
11 | )
   - from airflow.lineage.hook import DatasetLineageInfo
12 + from airflow.lineage.hook import DatasetLineageInfo, AssetLineageInfo
13 | from airflow.metrics.validators import AllowListValidator, BlockListValidator
--------------------------------------------------------------------------------
30 | # snapshot: airflow3-removal
   - DatasetLineageInfo()
31 + AssetLineageInfo()
32 |
   |
```

Metrics validators, connection loading, and dataset permissions are mapped individually.

```py
# snapshot: airflow3-removal
AllowListValidator()
# snapshot: airflow3-removal
BlockListValidator()

# snapshot: airflow3-removal
load_connections()

# snapshot: airflow3-removal
RESOURCE_DATASET


```

```snapshot
error[AIR301]: `airflow.metrics.validators.AllowListValidator` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:34:1
   |
34 | AllowListValidator()
   | ^^^^^^^^^^^^^^^^^^
help: Use `PatternAllowListValidator` from `airflow.metrics.validators` instead.
   |
12 | from airflow.lineage.hook import DatasetLineageInfo
   - from airflow.metrics.validators import AllowListValidator, BlockListValidator
13 + from airflow.metrics.validators import AllowListValidator, BlockListValidator, PatternAllowListValidator
14 | from airflow.secrets.local_filesystem import load_connections
--------------------------------------------------------------------------------
33 | # snapshot: airflow3-removal
   - AllowListValidator()
34 + PatternAllowListValidator()
35 | # snapshot: airflow3-removal
   |

error[AIR301]: `airflow.metrics.validators.BlockListValidator` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:36:1
   |
36 | BlockListValidator()
   | ^^^^^^^^^^^^^^^^^^
help: Use `PatternBlockListValidator` from `airflow.metrics.validators` instead.
   |
12 | from airflow.lineage.hook import DatasetLineageInfo
   - from airflow.metrics.validators import AllowListValidator, BlockListValidator
13 + from airflow.metrics.validators import AllowListValidator, BlockListValidator, PatternBlockListValidator
14 | from airflow.secrets.local_filesystem import load_connections
--------------------------------------------------------------------------------
35 | # snapshot: airflow3-removal
   - BlockListValidator()
36 + PatternBlockListValidator()
37 |
   |

error[AIR301]: `airflow.secrets.local_filesystem.load_connections` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:39:1
   |
39 | load_connections()
   | ^^^^^^^^^^^^^^^^
help: Use `load_connections_dict` from `airflow.secrets.local_filesystem` instead.
   |
13 | from airflow.metrics.validators import AllowListValidator, BlockListValidator
   - from airflow.secrets.local_filesystem import load_connections
14 + from airflow.secrets.local_filesystem import load_connections, load_connections_dict
15 | from airflow.security.permissions import RESOURCE_DATASET
--------------------------------------------------------------------------------
38 | # snapshot: airflow3-removal
   - load_connections()
39 + load_connections_dict()
40 |
   |

error[AIR301]: `airflow.security.permissions.RESOURCE_DATASET` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:42:1
   |
42 | RESOURCE_DATASET
   | ^^^^^^^^^^^^^^^^
help: Use `RESOURCE_ASSET` from `airflow.security.permissions` instead.
   |
14 | from airflow.secrets.local_filesystem import load_connections
   - from airflow.security.permissions import RESOURCE_DATASET
15 + from airflow.security.permissions import RESOURCE_DATASET, RESOURCE_ASSET
16 |
--------------------------------------------------------------------------------
41 | # snapshot: airflow3-removal
   - RESOURCE_DATASET
42 + RESOURCE_ASSET
43 |
   |
```

Dataset listener hooks have replacement names.

```py
from airflow.listeners.spec.dataset import (
    on_dataset_changed,
    on_dataset_created,
)

# snapshot: airflow3-removal
on_dataset_created()
# snapshot: airflow3-removal
on_dataset_changed()



```

```snapshot
error[AIR301]: `airflow.listeners.spec.dataset.on_dataset_created` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:51:1
   |
51 | on_dataset_created()
   | ^^^^^^^^^^^^^^^^^^
help: Use `on_asset_created` from `airflow.listeners.spec.asset` instead.
   |
48 | )
49 + from airflow.listeners.spec.asset import on_asset_created
50 |
51 | # snapshot: airflow3-removal
   - on_dataset_created()
52 + on_asset_created()
53 | # snapshot: airflow3-removal
   |

error[AIR301]: `airflow.listeners.spec.dataset.on_dataset_changed` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:53:1
   |
53 | on_dataset_changed()
   | ^^^^^^^^^^^^^^^^^^
help: Use `on_asset_changed` from `airflow.listeners.spec.asset` instead.
   |
48 | )
49 + from airflow.listeners.spec.asset import on_asset_changed
50 |
51 | # snapshot: airflow3-removal
52 | on_dataset_created()
53 | # snapshot: airflow3-removal
   - on_dataset_changed()
54 + on_asset_changed()
55 |
   |
```

Provider-specific dataset URI sanitizers moved to their asset modules.

```py
from airflow.providers.mysql.datasets.mysql import sanitize_uri

# snapshot: airflow3-removal
sanitize_uri

from airflow.providers.postgres.datasets.postgres import sanitize_uri

# snapshot: airflow3-removal
sanitize_uri

from airflow.providers.trino.datasets.trino import sanitize_uri

# snapshot: airflow3-removal
sanitize_uri

```

```snapshot
error[AIR301]: `airflow.providers.mysql.datasets.mysql.sanitize_uri` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:60:1
   |
60 | sanitize_uri
   | ^^^^^^^^^^^^
help: Use `sanitize_uri` from `airflow.providers.mysql.assets.mysql` instead.
   |
56 |
   - from airflow.providers.mysql.datasets.mysql import sanitize_uri
57 + from airflow.providers.mysql.assets.mysql import sanitize_uri
58 |
   |
note: This is an unsafe fix and may change runtime behavior

error[AIR301]: `airflow.providers.postgres.datasets.postgres.sanitize_uri` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:65:1
   |
65 | sanitize_uri
   | ^^^^^^^^^^^^
help: Use `sanitize_uri` from `airflow.providers.postgres.assets.postgres` instead.
   |
61 |
   - from airflow.providers.postgres.datasets.postgres import sanitize_uri
62 + from airflow.providers.postgres.assets.postgres import sanitize_uri
63 |
   |
note: This is an unsafe fix and may change runtime behavior

error[AIR301]: `airflow.providers.trino.datasets.trino.sanitize_uri` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:70:1
   |
70 | sanitize_uri
   | ^^^^^^^^^^^^
help: Use `sanitize_uri` from `airflow.providers.trino.assets.trino` instead.
   |
66 |
   - from airflow.providers.trino.datasets.trino import sanitize_uri
67 + from airflow.providers.trino.assets.trino import sanitize_uri
68 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Notifier and authentication manager imports have replacement paths.

```py
from airflow.notifications.basenotifier import BaseNotifier

# snapshot: airflow3-removal
BaseNotifier()

from airflow.auth.managers.base_auth_manager import BaseAuthManager

# snapshot: airflow3-removal
BaseAuthManager()


```

```snapshot
error[AIR301]: `airflow.notifications.basenotifier.BaseNotifier` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:75:1
   |
75 | BaseNotifier()
   | ^^^^^^^^^^^^
help: `BaseNotifier` has been moved to `airflow.sdk.bases.notifier` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
71 |
   - from airflow.notifications.basenotifier import BaseNotifier
72 + from airflow.sdk.bases.notifier import BaseNotifier
73 |
   |
note: This is an unsafe fix and may change runtime behavior

error[AIR301]: `airflow.auth.managers.base_auth_manager.BaseAuthManager` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:80:1
   |
80 | BaseAuthManager()
   | ^^^^^^^^^^^^^^^
help: Use `BaseAuthManager` from `airflow.api_fastapi.auth.managers.base_auth_manager` instead.
   |
76 |
   - from airflow.auth.managers.base_auth_manager import BaseAuthManager
77 + from airflow.api_fastapi.auth.managers.base_auth_manager import BaseAuthManager
78 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Configuration helpers are mapped individually, even when several appear in one expression.

```py
from airflow.configuration import (
    as_dict,
    get,
    getboolean,
    getfloat,
    getint,
    has_option,
    remove_option,
    set,
)

# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
# snapshot: airflow3-removal
get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
```

```snapshot
error[AIR301]: `airflow.configuration.get` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:1
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    | ^^^
help: Use `conf.get` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + conf, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
104 | from airflow.hooks.base_hook import BaseHook
    |

error[AIR301]: `airflow.configuration.getboolean` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:6
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    |      ^^^^^^^^^^
help: Use `conf.getboolean` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + get, conf, getfloat, getint, has_option, remove_option, as_dict, set
104 | from airflow.hooks.base_hook import BaseHook
    |

error[AIR301]: `airflow.configuration.getfloat` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:18
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    |                  ^^^^^^^^
help: Use `conf.getfloat` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + get, getboolean, conf, getint, has_option, remove_option, as_dict, set
104 | from airflow.hooks.base_hook import BaseHook
    |

error[AIR301]: `airflow.configuration.getint` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:28
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    |                            ^^^^^^
help: Use `conf.getint` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + get, getboolean, getfloat, conf, has_option, remove_option, as_dict, set
104 | from airflow.hooks.base_hook import BaseHook
    |

error[AIR301]: `airflow.configuration.has_option` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:36
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    |                                    ^^^^^^^^^^
help: Use `conf.has_option` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + get, getboolean, getfloat, getint, conf, remove_option, as_dict, set
104 | from airflow.hooks.base_hook import BaseHook
    |

error[AIR301]: `airflow.configuration.remove_option` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:48
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    |                                                ^^^^^^^^^^^^^
help: Use `conf.remove_option` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + get, getboolean, getfloat, getint, has_option, conf, as_dict, set
104 | from airflow.hooks.base_hook import BaseHook
    |

error[AIR301]: `airflow.configuration.as_dict` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:63
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    |                                                               ^^^^^^^
help: Use `conf.as_dict` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + get, getboolean, getfloat, getint, has_option, remove_option, conf, set
104 | from airflow.hooks.base_hook import BaseHook
    |

error[AIR301]: `airflow.configuration.set` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:102:72
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    |                                                                        ^^^
help: Use `conf.set` from `airflow.configuration` instead.
    |
91  |     set,
92  + conf,
93  | )
--------------------------------------------------------------------------------
102 | # snapshot: airflow3-removal
    - get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
103 + get, getboolean, getfloat, getint, has_option, remove_option, as_dict, conf
104 | from airflow.hooks.base_hook import BaseHook
    |
```

Legacy hook and sensor imports are recognized across repeated uses.

```py
from airflow.hooks.base_hook import BaseHook

# snapshot: airflow3-removal
BaseHook()

from airflow.sensors.base_sensor_operator import BaseSensorOperator

# snapshot: airflow3-removal
BaseSensorOperator()
# error: [airflow3-removal] "`airflow.hooks.base_hook.BaseHook` is removed in Airflow 3.0"
BaseHook()

```

```snapshot
error[AIR301]: `airflow.hooks.base_hook.BaseHook` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:106:1
    |
106 | BaseHook()
    | ^^^^^^^^
help: `BaseHook` has been moved to `airflow.hooks.base` since Airflow 3.0. Import `BaseHook` from `airflow.hooks.base` is suggested in Airflow 3.0, but it is deprecated in Airflow 3.1+.
    |
102 | get, getboolean, getfloat, getint, has_option, remove_option, as_dict, set
    - from airflow.hooks.base_hook import BaseHook
103 + from airflow.hooks.base import BaseHook
104 |
    |
note: This is an unsafe fix and may change runtime behavior

error[AIR301]: `airflow.sensors.base_sensor_operator.BaseSensorOperator` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:111:1
    |
111 | BaseSensorOperator()
    | ^^^^^^^^^^^^^^^^^^
help: `BaseSensorOperator` has been moved to `airflow.sdk.bases.sensor` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
107 |
    - from airflow.sensors.base_sensor_operator import BaseSensorOperator
108 + from airflow.sdk.bases.sensor import BaseSensorOperator
109 |
    |
note: This is an unsafe fix and may change runtime behavior
```

The helper imports retain their aliases in their replacements.

```py
from airflow.utils.helpers import chain as helper_chain
from airflow.utils.helpers import cross_downstream as helper_cross_downstream

# snapshot: airflow3-removal
helper_chain
# snapshot: airflow3-removal
helper_cross_downstream

```

```snapshot
error[AIR301]: `airflow.utils.helpers.chain` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:119:1
    |
119 | helper_chain
    | ^^^^^^^^^^^^
help: `chain` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
116 | from airflow.utils.helpers import cross_downstream as helper_cross_downstream
117 + from airflow.sdk import chain
118 |
119 | # snapshot: airflow3-removal
    - helper_chain
120 + chain
121 | # snapshot: airflow3-removal
    |

error[AIR301]: `airflow.utils.helpers.cross_downstream` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:121:1
    |
121 | helper_cross_downstream
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: `cross_downstream` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
116 | from airflow.utils.helpers import cross_downstream as helper_cross_downstream
117 + from airflow.sdk import cross_downstream
118 |
119 | # snapshot: airflow3-removal
120 | helper_chain
121 | # snapshot: airflow3-removal
    - helper_cross_downstream
122 + cross_downstream
123 |
    |
```

Filesystem and secrets-masking utilities have replacement paths.

```py
from airflow.utils.file import TemporaryDirectory

# snapshot: airflow3-removal
TemporaryDirectory()

from airflow.utils.log import secrets_masker

# snapshot: airflow3-removal
secrets_masker

```

```snapshot
error[AIR301]: `airflow.utils.file.TemporaryDirectory` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:126:1
    |
126 | TemporaryDirectory()
    | ^^^^^^^^^^^^^^^^^^
help: Use `TemporaryDirectory` from `tempfile` instead.
    |
122 |
    - from airflow.utils.file import TemporaryDirectory
123 + from tempfile import TemporaryDirectory
124 |
    |
note: This is an unsafe fix and may change runtime behavior

error[AIR301]: `airflow.utils.log.secrets_masker` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:131:1
    |
131 | secrets_masker
    | ^^^^^^^^^^^^^^
help: `secrets_masker` has been moved to `airflow.sdk.execution_time` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
127 |
    - from airflow.utils.log import secrets_masker
128 + from airflow.sdk.execution_time import secrets_masker
129 |
    |
note: This is an unsafe fix and may change runtime behavior
```

## Removed class attributes

A dataset imported from the Airflow root has removed iteration methods.

```py
from __future__ import annotations

from airflow import (
    Dataset as DatasetFromRoot,
)
from airflow.datasets import (
    Dataset,
    DatasetAlias,
    DatasetAny,
)
from airflow.datasets.manager import DatasetManager
from airflow.lineage.hook import DatasetLineageInfo, HookLineageCollector
from airflow.models.dag import DAG
from airflow.providers.amazon.aws.auth_manager.aws_auth_manager import AwsAuthManager
from airflow.providers.apache.beam.hooks import BeamHook, NotAir302HookError
from airflow.providers.google.cloud.secrets.secret_manager import (
    CloudSecretManagerBackend,
)
from airflow.providers.hashicorp.secrets.vault import NotAir302SecretError, VaultBackend
from airflow.providers_manager import ProvidersManager
from airflow.secrets.base_secrets import BaseSecretsBackend
from airflow.secrets.local_filesystem import LocalFilesystemBackend


dataset_from_root = DatasetFromRoot()
# snapshot: airflow3-removal
dataset_from_root.iter_datasets()
# snapshot: airflow3-removal
dataset_from_root.iter_dataset_aliases()

```

```snapshot
error[AIR301]: `iter_datasets` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:27:19
   |
27 | dataset_from_root.iter_datasets()
   |                   ^^^^^^^^^^^^^
help: Use `iter_assets` instead
   |
26 | # snapshot: airflow3-removal
   - dataset_from_root.iter_datasets()
27 + dataset_from_root.iter_assets()
28 | # snapshot: airflow3-removal
   |

error[AIR301]: `iter_dataset_aliases` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:29:19
   |
29 | dataset_from_root.iter_dataset_aliases()
   |                   ^^^^^^^^^^^^^^^^^^^^
help: Use `iter_asset_aliases` instead
   |
28 | # snapshot: airflow3-removal
   - dataset_from_root.iter_dataset_aliases()
29 + dataset_from_root.iter_asset_aliases()
30 |
   |
```

The same methods are recognized on dataset, alias, and collection objects.

```py
dataset_to_test_method_call = Dataset()
# snapshot: airflow3-removal
dataset_to_test_method_call.iter_datasets()
# snapshot: airflow3-removal
dataset_to_test_method_call.iter_dataset_aliases()

alias_to_test_method_call = DatasetAlias()
# snapshot: airflow3-removal
alias_to_test_method_call.iter_datasets()
# snapshot: airflow3-removal
alias_to_test_method_call.iter_dataset_aliases()

any_to_test_method_call = DatasetAny()
# snapshot: airflow3-removal
any_to_test_method_call.iter_datasets()
# snapshot: airflow3-removal
any_to_test_method_call.iter_dataset_aliases()

```

```snapshot
error[AIR301]: `iter_datasets` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:33:29
   |
33 | dataset_to_test_method_call.iter_datasets()
   |                             ^^^^^^^^^^^^^
help: Use `iter_assets` instead
   |
32 | # snapshot: airflow3-removal
   - dataset_to_test_method_call.iter_datasets()
33 + dataset_to_test_method_call.iter_assets()
34 | # snapshot: airflow3-removal
   |

error[AIR301]: `iter_dataset_aliases` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:35:29
   |
35 | dataset_to_test_method_call.iter_dataset_aliases()
   |                             ^^^^^^^^^^^^^^^^^^^^
help: Use `iter_asset_aliases` instead
   |
34 | # snapshot: airflow3-removal
   - dataset_to_test_method_call.iter_dataset_aliases()
35 + dataset_to_test_method_call.iter_asset_aliases()
36 |
   |

error[AIR301]: `iter_datasets` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:39:27
   |
39 | alias_to_test_method_call.iter_datasets()
   |                           ^^^^^^^^^^^^^
help: Use `iter_assets` instead
   |
38 | # snapshot: airflow3-removal
   - alias_to_test_method_call.iter_datasets()
39 + alias_to_test_method_call.iter_assets()
40 | # snapshot: airflow3-removal
   |

error[AIR301]: `iter_dataset_aliases` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:41:27
   |
41 | alias_to_test_method_call.iter_dataset_aliases()
   |                           ^^^^^^^^^^^^^^^^^^^^
help: Use `iter_asset_aliases` instead
   |
40 | # snapshot: airflow3-removal
   - alias_to_test_method_call.iter_dataset_aliases()
41 + alias_to_test_method_call.iter_asset_aliases()
42 |
   |

error[AIR301]: `iter_datasets` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:45:25
   |
45 | any_to_test_method_call.iter_datasets()
   |                         ^^^^^^^^^^^^^
help: Use `iter_assets` instead
   |
44 | # snapshot: airflow3-removal
   - any_to_test_method_call.iter_datasets()
45 + any_to_test_method_call.iter_assets()
46 | # snapshot: airflow3-removal
   |

error[AIR301]: `iter_dataset_aliases` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:47:25
   |
47 | any_to_test_method_call.iter_dataset_aliases()
   |                         ^^^^^^^^^^^^^^^^^^^^
help: Use `iter_asset_aliases` instead
   |
46 | # snapshot: airflow3-removal
   - any_to_test_method_call.iter_dataset_aliases()
47 + any_to_test_method_call.iter_asset_aliases()
48 |
   |
```

Dataset manager methods have individual replacements.

```py
# snapshot: airflow3-removal
dm = DatasetManager()
# snapshot: airflow3-removal
dm.register_dataset_change()
# snapshot: airflow3-removal
dm.create_datasets()
# snapshot: airflow3-removal
dm.notify_dataset_created()
# snapshot: airflow3-removal
dm.notify_dataset_changed()
# snapshot: airflow3-removal
dm.notify_dataset_alias_created()

```

```snapshot
error[AIR301]: `airflow.datasets.manager.DatasetManager` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:50:6
   |
50 | dm = DatasetManager()
   |      ^^^^^^^^^^^^^^
help: Use `AssetManager` from `airflow.assets.manager` instead.
   |
22 | from airflow.secrets.local_filesystem import LocalFilesystemBackend
23 + from airflow.assets.manager import AssetManager
24 |
--------------------------------------------------------------------------------
50 | # snapshot: airflow3-removal
   - dm = DatasetManager()
51 + dm = AssetManager()
52 | # snapshot: airflow3-removal
   |

error[AIR301]: `register_dataset_change` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:52:4
   |
52 | dm.register_dataset_change()
   |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `register_asset_change` instead
   |
51 | # snapshot: airflow3-removal
   - dm.register_dataset_change()
52 + dm.register_asset_change()
53 | # snapshot: airflow3-removal
   |

error[AIR301]: `create_datasets` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:54:4
   |
54 | dm.create_datasets()
   |    ^^^^^^^^^^^^^^^
help: Use `create_assets` instead
   |
53 | # snapshot: airflow3-removal
   - dm.create_datasets()
54 + dm.create_assets()
55 | # snapshot: airflow3-removal
   |

error[AIR301]: `notify_dataset_created` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:56:4
   |
56 | dm.notify_dataset_created()
   |    ^^^^^^^^^^^^^^^^^^^^^^
help: Use `notify_asset_created` instead
   |
55 | # snapshot: airflow3-removal
   - dm.notify_dataset_created()
56 + dm.notify_asset_created()
57 | # snapshot: airflow3-removal
   |

error[AIR301]: `notify_dataset_changed` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:58:4
   |
58 | dm.notify_dataset_changed()
   |    ^^^^^^^^^^^^^^^^^^^^^^
help: Use `notify_asset_changed` instead
   |
57 | # snapshot: airflow3-removal
   - dm.notify_dataset_changed()
58 + dm.notify_asset_changed()
59 | # snapshot: airflow3-removal
   |

error[AIR301]: `notify_dataset_alias_created` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:60:4
   |
60 | dm.notify_dataset_alias_created()
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `notify_asset_alias_created` instead
   |
59 | # snapshot: airflow3-removal
   - dm.notify_dataset_alias_created()
60 + dm.notify_asset_alias_created()
61 |
   |
```

Dataset lineage attributes and collector methods are recognized.

```py
# snapshot: airflow3-removal
dl_info = DatasetLineageInfo()
# snapshot: airflow3-removal
dl_info.dataset

hlc = HookLineageCollector()
# snapshot: airflow3-removal
hlc.create_dataset()
# snapshot: airflow3-removal
hlc.add_input_dataset()
# snapshot: airflow3-removal
hlc.add_output_dataset()
# snapshot: airflow3-removal
hlc.collected_datasets()

```

```snapshot
error[AIR301]: `airflow.lineage.hook.DatasetLineageInfo` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:63:11
   |
63 | dl_info = DatasetLineageInfo()
   |           ^^^^^^^^^^^^^^^^^^
help: Use `AssetLineageInfo` from `airflow.lineage.hook` instead.
   |
11 | from airflow.datasets.manager import DatasetManager
   - from airflow.lineage.hook import DatasetLineageInfo, HookLineageCollector
12 + from airflow.lineage.hook import DatasetLineageInfo, HookLineageCollector, AssetLineageInfo
13 | from airflow.models.dag import DAG
--------------------------------------------------------------------------------
62 | # snapshot: airflow3-removal
   - dl_info = DatasetLineageInfo()
63 + dl_info = AssetLineageInfo()
64 | # snapshot: airflow3-removal
   |

error[AIR301]: `dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:65:9
   |
65 | dl_info.dataset
   |         ^^^^^^^
help: Use `asset` instead
   |
64 | # snapshot: airflow3-removal
   - dl_info.dataset
65 + dl_info.asset
66 |
   |

error[AIR301]: `create_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:69:5
   |
69 | hlc.create_dataset()
   |     ^^^^^^^^^^^^^^
help: Use `create_asset` instead
   |
68 | # snapshot: airflow3-removal
   - hlc.create_dataset()
69 + hlc.create_asset()
70 | # snapshot: airflow3-removal
   |

error[AIR301]: `add_input_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:71:5
   |
71 | hlc.add_input_dataset()
   |     ^^^^^^^^^^^^^^^^^
help: Use `add_input_asset` instead
   |
70 | # snapshot: airflow3-removal
   - hlc.add_input_dataset()
71 + hlc.add_input_asset()
72 | # snapshot: airflow3-removal
   |

error[AIR301]: `add_output_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:73:5
   |
73 | hlc.add_output_dataset()
   |     ^^^^^^^^^^^^^^^^^^
help: Use `add_output_asset` instead
   |
72 | # snapshot: airflow3-removal
   - hlc.add_output_dataset()
73 + hlc.add_output_asset()
74 | # snapshot: airflow3-removal
   |

error[AIR301]: `collected_datasets` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:75:5
   |
75 | hlc.collected_datasets()
   |     ^^^^^^^^^^^^^^^^^^
help: Use `collected_assets` instead
   |
74 | # snapshot: airflow3-removal
   - hlc.collected_datasets()
75 + hlc.collected_assets()
76 |
   |
```

DAG creation and AWS authorization methods are also checked.

```py
test_dag = DAG(dag_id="test_dag")
# snapshot: airflow3-removal
test_dag.create_dagrun()

aam = AwsAuthManager()
# snapshot: airflow3-removal
aam.is_authorized_dataset()

```

```snapshot
error[AIR301]: `create_dagrun` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:79:10
   |
79 | test_dag.create_dagrun()
   |          ^^^^^^^^^^^^^

error[AIR301]: `is_authorized_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:83:5
   |
83 | aam.is_authorized_dataset()
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Use `is_authorized_asset` instead
   |
82 | # snapshot: airflow3-removal
   - aam.is_authorized_dataset()
83 + aam.is_authorized_asset()
84 |
   |
```

Calls on `BeamHook` and the unrelated hook instance are accepted.

```py
beam_hook = BeamHook()
beam_hook.get_conn_uri()

not_an_error = NotAir302HookError()
not_an_error.get_conn_uri()

```

Google and HashiCorp secret backends have removed connection methods; an unrelated object is accepted.

```py
csm_backend = CloudSecretManagerBackend()
# snapshot: airflow3-removal
csm_backend.get_conn_uri()
# snapshot: airflow3-removal
csm_backend.get_connections()

vault_backend = VaultBackend()
# snapshot: airflow3-removal
vault_backend.get_conn_uri()
# snapshot: airflow3-removal
vault_backend.get_connections()

not_an_error = NotAir302SecretError()
not_an_error.get_conn_uri()

```

```snapshot
error[AIR301]: `get_conn_uri` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:93:13
   |
93 | csm_backend.get_conn_uri()
   |             ^^^^^^^^^^^^
help: Use `get_conn_value` instead
   |
92 | # snapshot: airflow3-removal
   - csm_backend.get_conn_uri()
93 + csm_backend.get_conn_value()
94 | # snapshot: airflow3-removal
   |

error[AIR301]: `get_connections` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:95:13
   |
95 | csm_backend.get_connections()
   |             ^^^^^^^^^^^^^^^
help: Use `get_connection` instead
   |
94 | # snapshot: airflow3-removal
   - csm_backend.get_connections()
95 + csm_backend.get_connection()
96 |
   |

error[AIR301]: `get_conn_uri` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:99:15
   |
99 | vault_backend.get_conn_uri()
   |               ^^^^^^^^^^^^
help: Use `get_conn_value` instead
    |
98  | # snapshot: airflow3-removal
    - vault_backend.get_conn_uri()
99  + vault_backend.get_conn_value()
100 | # snapshot: airflow3-removal
    |

error[AIR301]: `get_connections` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:101:15
    |
101 | vault_backend.get_connections()
    |               ^^^^^^^^^^^^^^^
help: Use `get_connection` instead
    |
100 | # snapshot: airflow3-removal
    - vault_backend.get_connections()
101 + vault_backend.get_connection()
102 |
    |
```

Provider-manager dataset attributes and initialization methods are reported.

```py
pm = ProvidersManager()
# snapshot: airflow3-removal
pm.initialize_providers_dataset_uri_resources()
# snapshot: airflow3-removal
pm.dataset_factories
# snapshot: airflow3-removal
pm.dataset_uri_handlers
# snapshot: airflow3-removal
pm.dataset_to_openlineage_converters

```

```snapshot
error[AIR301]: `initialize_providers_dataset_uri_resources` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:108:4
    |
108 | pm.initialize_providers_dataset_uri_resources()
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `initialize_providers_asset_uri_resources` instead
    |
107 | # snapshot: airflow3-removal
    - pm.initialize_providers_dataset_uri_resources()
108 + pm.initialize_providers_asset_uri_resources()
109 | # snapshot: airflow3-removal
    |

error[AIR301]: `dataset_factories` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:110:4
    |
110 | pm.dataset_factories
    |    ^^^^^^^^^^^^^^^^^
help: Use `asset_factories` instead
    |
109 | # snapshot: airflow3-removal
    - pm.dataset_factories
110 + pm.asset_factories
111 | # snapshot: airflow3-removal
    |

error[AIR301]: `dataset_uri_handlers` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:112:4
    |
112 | pm.dataset_uri_handlers
    |    ^^^^^^^^^^^^^^^^^^^^
help: Use `asset_uri_handlers` instead
    |
111 | # snapshot: airflow3-removal
    - pm.dataset_uri_handlers
112 + pm.asset_uri_handlers
113 | # snapshot: airflow3-removal
    |

error[AIR301]: `dataset_to_openlineage_converters` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:114:4
    |
114 | pm.dataset_to_openlineage_converters
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `asset_to_openlineage_converters` instead
    |
113 | # snapshot: airflow3-removal
    - pm.dataset_to_openlineage_converters
114 + pm.asset_to_openlineage_converters
115 |
    |
```

Base and local filesystem secret backends are checked too.

```py
base_secret_backend = BaseSecretsBackend()
# snapshot: airflow3-removal
base_secret_backend.get_conn_uri()
# snapshot: airflow3-removal
base_secret_backend.get_connections()

lfb = LocalFilesystemBackend()
# snapshot: airflow3-removal
lfb.get_connections()

```

```snapshot
error[AIR301]: `get_conn_uri` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:118:21
    |
118 | base_secret_backend.get_conn_uri()
    |                     ^^^^^^^^^^^^
help: Use `get_conn_value` instead
    |
117 | # snapshot: airflow3-removal
    - base_secret_backend.get_conn_uri()
118 + base_secret_backend.get_conn_value()
119 | # snapshot: airflow3-removal
    |

error[AIR301]: `get_connections` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:120:21
    |
120 | base_secret_backend.get_connections()
    |                     ^^^^^^^^^^^^^^^
help: Use `get_connection` instead
    |
119 | # snapshot: airflow3-removal
    - base_secret_backend.get_connections()
120 + base_secret_backend.get_connection()
121 |
    |

error[AIR301]: `get_connections` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:124:5
    |
124 | lfb.get_connections()
    |     ^^^^^^^^^^^^^^^
help: Use `get_connection` instead
    |
123 | # snapshot: airflow3-removal
    - lfb.get_connections()
124 + lfb.get_connection()
125 |
    |
```

The check recognizes DAG objects imported through either models or the Airflow root.

```py
from airflow.models import DAG

test_dag = DAG(dag_id="test_dag")
# snapshot: airflow3-removal
test_dag.create_dagrun()

from airflow import DAG

test_dag = DAG(dag_id="test_dag")
# snapshot: airflow3-removal
test_dag.create_dagrun()

```

```snapshot
error[AIR301]: `create_dagrun` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:130:10
    |
130 | test_dag.create_dagrun()
    |          ^^^^^^^^^^^^^

error[AIR301]: `create_dagrun` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:136:10
    |
136 | test_dag.create_dagrun()
    |          ^^^^^^^^^^^^^
```

## Removed arguments and values

DAG constructors accept `schedule` but report removed scheduling, concurrency, and display arguments.

```py
from __future__ import annotations

from datetime import timedelta

from airflow import DAG, dag
from airflow.operators.datetime import BranchDateTimeOperator
from airflow.operators.trigger_dagrun import TriggerDagRunOperator
from airflow.operators.weekday import BranchDayOfWeekOperator
from airflow.providers.amazon.aws.log.s3_task_handler import S3TaskHandler
from airflow.providers.apache.hdfs.log.hdfs_task_handler import HdfsTaskHandler
from airflow.providers.elasticsearch.log.es_task_handler import ElasticsearchTaskHandler
from airflow.providers.fab.auth_manager.fab_auth_manager import FabAuthManager
from airflow.providers.google.cloud.log.gcs_task_handler import GCSTaskHandler
from airflow.providers.standard.operators import datetime, trigger_dagrun
from airflow.providers.standard.sensors import weekday
from airflow.sensors.weekday import DayOfWeekSensor
from airflow.timetables.simple import NullTimetable

DAG(dag_id="class_schedule", schedule="@hourly")

# snapshot: airflow3-removal
DAG(dag_id="class_schedule_interval", schedule_interval="@hourly")

# snapshot: airflow3-removal
DAG(dag_id="class_timetable", timetable=NullTimetable())

# snapshot: airflow3-removal
DAG(dag_id="class_concurrency", concurrency=12)

# snapshot: airflow3-removal
DAG(dag_id="class_fail_stop", fail_stop=True)

# snapshot: airflow3-removal
DAG(dag_id="class_default_view", default_view="dag_default_view")

# snapshot: airflow3-removal
DAG(dag_id="class_orientation", orientation="BT")

allow_future_exec_dates_dag = DAG(dag_id="class_allow_future_exec_dates")
allow_future_exec_dates_dag.allow_future_exec_dates


```

```snapshot
error[AIR301]: `schedule_interval` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:22:39
   |
22 | DAG(dag_id="class_schedule_interval", schedule_interval="@hourly")
   |                                       ^^^^^^^^^^^^^^^^^
help: Use `schedule` instead
   |
21 | # snapshot: airflow3-removal
   - DAG(dag_id="class_schedule_interval", schedule_interval="@hourly")
22 + DAG(dag_id="class_schedule_interval", schedule="@hourly")
23 |
   |

error[AIR301]: `timetable` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:25:31
   |
25 | DAG(dag_id="class_timetable", timetable=NullTimetable())
   |                               ^^^^^^^^^
help: Use `schedule` instead
   |
24 | # snapshot: airflow3-removal
   - DAG(dag_id="class_timetable", timetable=NullTimetable())
25 + DAG(dag_id="class_timetable", schedule=NullTimetable())
26 |
   |

error[AIR301]: `concurrency` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:28:33
   |
28 | DAG(dag_id="class_concurrency", concurrency=12)
   |                                 ^^^^^^^^^^^
help: Use `max_active_tasks` instead
   |
27 | # snapshot: airflow3-removal
   - DAG(dag_id="class_concurrency", concurrency=12)
28 + DAG(dag_id="class_concurrency", max_active_tasks=12)
29 |
   |

error[AIR301]: `fail_stop` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:31:31
   |
31 | DAG(dag_id="class_fail_stop", fail_stop=True)
   |                               ^^^^^^^^^
help: Use `fail_fast` instead
   |
30 | # snapshot: airflow3-removal
   - DAG(dag_id="class_fail_stop", fail_stop=True)
31 + DAG(dag_id="class_fail_stop", fail_fast=True)
32 |
   |

error[AIR301]: `default_view` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:34:34
   |
34 | DAG(dag_id="class_default_view", default_view="dag_default_view")
   |                                  ^^^^^^^^^^^^

error[AIR301]: `orientation` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:37:33
   |
37 | DAG(dag_id="class_orientation", orientation="BT")
   |                                 ^^^^^^^^^^^
```

The DAG decorator also reports the removed scheduling arguments.

```py
@dag(schedule="0 * * * *")
def decorator_schedule():
    pass


# snapshot: airflow3-removal
@dag(schedule_interval="0 * * * *")
def decorator_schedule_interval():
    pass


# snapshot: airflow3-removal
@dag(timetable=NullTimetable())
def decorator_timetable():
    pass


```

```snapshot
error[AIR301]: `schedule_interval` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:49:6
   |
49 | @dag(schedule_interval="0 * * * *")
   |      ^^^^^^^^^^^^^^^^^
help: Use `schedule` instead
   |
48 | # snapshot: airflow3-removal
   - @dag(schedule_interval="0 * * * *")
49 + @dag(schedule="0 * * * *")
50 | def decorator_schedule_interval():
   |

error[AIR301]: `timetable` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:55:6
   |
55 | @dag(timetable=NullTimetable())
   |      ^^^^^^^^^
help: Use `schedule` instead
   |
54 | # snapshot: airflow3-removal
   - @dag(timetable=NullTimetable())
55 + @dag(schedule=NullTimetable())
56 | def decorator_timetable():
   |
```

Inside a DAG, operator-specific keyword replacements are checked without changing the surrounding task dependencies.

<!-- fmt:off -->

```py
@dag()
def decorator_deprecated_operator_args():
    trigger_dagrun_op = trigger_dagrun.TriggerDagRunOperator(
        # snapshot: airflow3-removal
        task_id="trigger_dagrun_op1", trigger_dag_id="test", execution_date="2024-12-04"
    )
    trigger_dagrun_op2 = TriggerDagRunOperator(
        # snapshot: airflow3-removal
        task_id="trigger_dagrun_op2", trigger_dag_id="test", execution_date="2024-12-04"
    )

    branch_dt_op = datetime.BranchDateTimeOperator(
        # snapshot: airflow3-removal
        # snapshot: airflow3-removal
        task_id="branch_dt_op", use_task_execution_day=True, task_concurrency=5
    )
    branch_dt_op2 = BranchDateTimeOperator(
        task_id="branch_dt_op2",
        # snapshot: airflow3-removal
        use_task_execution_day=True,
        sla=timedelta(seconds=10),
    )

    dof_task_sensor = weekday.DayOfWeekSensor(
        task_id="dof_task_sensor",
        week_day=1,
        use_task_execution_day=True,
    )
    dof_task_sensor2 = DayOfWeekSensor(
        task_id="dof_task_sensor2",
        week_day=1,
        use_task_execution_day=True,
    )

    bdow_op = weekday.BranchDayOfWeekOperator(
        task_id="bdow_op",
        follow_task_ids_if_false=None,
        follow_task_ids_if_true=None,
        week_day=1,
        use_task_execution_day=True,
    )
    bdow_op2 = BranchDayOfWeekOperator(
        task_id="bdow_op2",
        follow_task_ids_if_false=None,
        follow_task_ids_if_true=None,
        week_day=1,
        # snapshot: airflow3-removal
        use_task_execution_day=True,
    )

    trigger_dagrun_op >> trigger_dagrun_op2
    branch_dt_op >> branch_dt_op2
    dof_task_sensor >> dof_task_sensor2
    bdow_op >> bdow_op2


```

<!-- fmt:on -->

```snapshot
error[AIR301]: `execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:64:62
   |
64 |         task_id="trigger_dagrun_op1", trigger_dag_id="test", execution_date="2024-12-04"
   |                                                              ^^^^^^^^^^^^^^
help: Use `logical_date` instead
   |
63 |         # snapshot: airflow3-removal
   -         task_id="trigger_dagrun_op1", trigger_dag_id="test", execution_date="2024-12-04"
64 +         task_id="trigger_dagrun_op1", trigger_dag_id="test", logical_date="2024-12-04"
65 |     )
   |

error[AIR301]: `execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:68:62
   |
68 |         task_id="trigger_dagrun_op2", trigger_dag_id="test", execution_date="2024-12-04"
   |                                                              ^^^^^^^^^^^^^^
help: Use `logical_date` instead
   |
67 |         # snapshot: airflow3-removal
   -         task_id="trigger_dagrun_op2", trigger_dag_id="test", execution_date="2024-12-04"
68 +         task_id="trigger_dagrun_op2", trigger_dag_id="test", logical_date="2024-12-04"
69 |     )
   |

error[AIR301]: `use_task_execution_day` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:74:33
   |
74 |         task_id="branch_dt_op", use_task_execution_day=True, task_concurrency=5
   |                                 ^^^^^^^^^^^^^^^^^^^^^^
help: Use `use_task_logical_date` instead
   |
73 |         # snapshot: airflow3-removal
   -         task_id="branch_dt_op", use_task_execution_day=True, task_concurrency=5
74 +         task_id="branch_dt_op", use_task_logical_date=True, task_concurrency=5
75 |     )
   |

error[AIR301]: `task_concurrency` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:74:62
   |
74 |         task_id="branch_dt_op", use_task_execution_day=True, task_concurrency=5
   |                                                              ^^^^^^^^^^^^^^^^
help: Use `max_active_tis_per_dag` instead
   |
73 |         # snapshot: airflow3-removal
   -         task_id="branch_dt_op", use_task_execution_day=True, task_concurrency=5
74 +         task_id="branch_dt_op", use_task_execution_day=True, max_active_tis_per_dag=5
75 |     )
   |

error[AIR301]: `use_task_execution_day` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:79:9
   |
79 |         use_task_execution_day=True,
   |         ^^^^^^^^^^^^^^^^^^^^^^
help: Use `use_task_logical_date` instead
   |
78 |         # snapshot: airflow3-removal
   -         use_task_execution_day=True,
79 +         use_task_logical_date=True,
80 |         sla=timedelta(seconds=10),
   |

error[AIR301]: `use_task_execution_day` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:107:9
    |
107 |         use_task_execution_day=True,
    |         ^^^^^^^^^^^^^^^^^^^^^^
help: Use `use_task_logical_date` instead
    |
106 |         # snapshot: airflow3-removal
    -         use_task_execution_day=True,
107 +         use_task_logical_date=True,
108 |     )
    |
```

Ruff reports `filename_template` on task handlers and the old FAB auth-manager argument.

```py
# snapshot: airflow3-removal
S3TaskHandler(filename_template="/tmp/test")
# snapshot: airflow3-removal
HdfsTaskHandler(filename_template="/tmp/test")
# snapshot: airflow3-removal
ElasticsearchTaskHandler(filename_template="/tmp/test")
# snapshot: airflow3-removal
GCSTaskHandler(filename_template="/tmp/test")

# snapshot: airflow3-removal
FabAuthManager(None)


```

```snapshot
error[AIR301]: `filename_template` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:117:15
    |
117 | S3TaskHandler(filename_template="/tmp/test")
    |               ^^^^^^^^^^^^^^^^^

error[AIR301]: `filename_template` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:119:17
    |
119 | HdfsTaskHandler(filename_template="/tmp/test")
    |                 ^^^^^^^^^^^^^^^^^

error[AIR301]: `filename_template` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:121:26
    |
121 | ElasticsearchTaskHandler(filename_template="/tmp/test")
    |                          ^^^^^^^^^^^^^^^^^

error[AIR301]: `filename_template` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:123:16
    |
123 | GCSTaskHandler(filename_template="/tmp/test")
    |                ^^^^^^^^^^^^^^^^^

error[AIR301]: `appbuilder` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:126:15
    |
126 | FabAuthManager(None)
    |               ^^^^^^
help: The constructor takes no parameter now
```

SDK variables report `default_var` but accept the current `default` and other supported arguments.

```py
from airflow.sdk import Variable

# snapshot: airflow3-removal
Variable.get("key", default_var="deprecated")
# snapshot: airflow3-removal
Variable.get(key="key", default_var="deprecated")

Variable.get("key", default="default")
Variable.get(key="key", default="default")
Variable.get("key")
Variable.get("key", deserialize_json=True)


```

```snapshot
error[AIR301]: `default_var` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:132:21
    |
132 | Variable.get("key", default_var="deprecated")
    |                     ^^^^^^^^^^^
help: Use `default` instead
    |
131 | # snapshot: airflow3-removal
    - Variable.get("key", default_var="deprecated")
132 + Variable.get("key", default="deprecated")
133 | # snapshot: airflow3-removal
    |

error[AIR301]: `default_var` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:134:25
    |
134 | Variable.get(key="key", default_var="deprecated")
    |                         ^^^^^^^^^^^
help: Use `default` instead
    |
133 | # snapshot: airflow3-removal
    - Variable.get(key="key", default_var="deprecated")
134 + Variable.get(key="key", default="deprecated")
135 |
    |
```

Standard-provider Python operators report the removed `provide_context` argument.

```py
def virtualenv_callable():
    pass

from airflow.providers.standard.operators.python import (
    PythonOperator,
    BranchPythonOperator,
    ShortCircuitOperator,
    PythonVirtualenvOperator,
    BranchPythonVirtualenvOperator,
    ExternalPythonOperator,
    BranchExternalPythonOperator,
)

# snapshot: airflow3-removal
PythonOperator(task_id="task", python_callable=lambda: None, provide_context=True)
# error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
BranchPythonOperator(task_id="task", python_callable=lambda: None, provide_context=True)
# error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
ShortCircuitOperator(task_id="task", python_callable=lambda: None, provide_context=True)
PythonVirtualenvOperator(
    task_id="virtualenv_python",
    python_callable=virtualenv_callable,
    requirements=["colorama==0.4.0"],
    system_site_packages=False,
    # snapshot: airflow3-removal
    provide_context=True,
)
BranchPythonVirtualenvOperator(
    task_id="branching_venv",
    requirements=["numpy~=1.26.0"],
    venv_cache_path="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
    # error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
    provide_context=True,
)
ExternalPythonOperator(
    task_id="external_python",
    python_callable=virtualenv_callable,
    python="some_path",
    # error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
    provide_context=True,
)
BranchExternalPythonOperator(
    task_id="branching_ext_python",
    python="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
    # error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
    provide_context=True,
)

```

```snapshot
error[AIR301]: `provide_context` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:156:62
    |
156 | PythonOperator(task_id="task", python_callable=lambda: None, provide_context=True)
    |                                                              ^^^^^^^^^^^^^^^

error[AIR301]: `provide_context` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:167:5
    |
167 |     provide_context=True,
    |     ^^^^^^^^^^^^^^^
```

The same operators are accepted when that argument is omitted.

```py
PythonOperator(task_id="task", python_callable=lambda: None)
BranchPythonOperator(task_id="task", python_callable=lambda: None)
ShortCircuitOperator(task_id="task", python_callable=lambda: None)
PythonVirtualenvOperator(
    task_id="virtualenv_python",
    python_callable=virtualenv_callable,
    requirements=["colorama==0.4.0"],
    system_site_packages=False,
)
BranchPythonVirtualenvOperator(
    task_id="branching_venv",
    requirements=["numpy~=1.26.0"],
    venv_cache_path="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
)
ExternalPythonOperator(
    task_id="external_python",
    python_callable=virtualenv_callable,
    python="some_path",
)
BranchExternalPythonOperator(
    task_id="branching_ext_python",
    python="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
)

```

The older core Python operator imports are checked as well.

```py
from airflow.operators.python import (
    PythonOperator,
    BranchPythonOperator,
    ShortCircuitOperator,
    PythonVirtualenvOperator,
    BranchPythonVirtualenvOperator,
    ExternalPythonOperator,
    BranchExternalPythonOperator,
)

# snapshot: airflow3-removal
PythonOperator(task_id="task", python_callable=lambda: None, provide_context=True)
# error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
BranchPythonOperator(task_id="task", python_callable=lambda: None, provide_context=True)
# error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
ShortCircuitOperator(task_id="task", python_callable=lambda: None, provide_context=True)
PythonVirtualenvOperator(
    task_id="virtualenv_python",
    python_callable=virtualenv_callable,
    requirements=["colorama==0.4.0"],
    system_site_packages=False,
    # snapshot: airflow3-removal
    provide_context=True,
)
BranchPythonVirtualenvOperator(
    task_id="branching_venv",
    requirements=["numpy~=1.26.0"],
    venv_cache_path="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
    # error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
    provide_context=True,
)
ExternalPythonOperator(
    task_id="external_python",
    python_callable=virtualenv_callable,
    python="some_path",
    # error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
    provide_context=True,
)
BranchExternalPythonOperator(
    task_id="branching_ext_python",
    python="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
    # error: [airflow3-removal] "`provide_context` is removed in Airflow 3.0"
    provide_context=True,
)

```

```snapshot
error[AIR301]: `provide_context` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:233:62
    |
233 | PythonOperator(task_id="task", python_callable=lambda: None, provide_context=True)
    |                                                              ^^^^^^^^^^^^^^^

error[AIR301]: `provide_context` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:244:5
    |
244 |     provide_context=True,
    |     ^^^^^^^^^^^^^^^
```

Those core imports are accepted without `provide_context`.

```py
PythonOperator(task_id="task", python_callable=lambda: None)
BranchPythonOperator(task_id="task", python_callable=lambda: None)
ShortCircuitOperator(task_id="task", python_callable=lambda: None)
PythonVirtualenvOperator(
    task_id="virtualenv_python",
    python_callable=virtualenv_callable,
    requirements=["colorama==0.4.0"],
    system_site_packages=False,
)
BranchPythonVirtualenvOperator(
    task_id="branching_venv",
    requirements=["numpy~=1.26.0"],
    venv_cache_path="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
)
ExternalPythonOperator(
    task_id="external_python",
    python_callable=virtualenv_callable,
    python="some_path",
)
BranchExternalPythonOperator(
    task_id="branching_ext_python",
    python="some_path",
    python_callable=virtualenv_callable,
    op_args=["some_args"],
)


```

The old trigger-rule string and enum value are reported on task decorators and Python operators; `all_success` is accepted.

```py
from airflow.decorators import task
from airflow.operators.python import PythonOperator
from airflow.utils.trigger_rule import TriggerRule

# snapshot: airflow3-removal
@task(trigger_rule="none_failed_or_skipped")
def invalid_trigger_rule_task():
    pass

# snapshot: airflow3-removal
@task(trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED)
def invalid_trigger_rule_task():
    pass

@task(trigger_rule="all_success")
def valid_trigger_rule_task():
    pass

PythonOperator(
    task_id="invalid_trigger_rule_task",
    python_callable=lambda: None,
    # snapshot: airflow3-removal
    trigger_rule="none_failed_or_skipped",
)

PythonOperator(
    task_id="invalid_trigger_rule_task",
    python_callable=lambda: None,
    # snapshot: airflow3-removal
    trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
)

PythonOperator(task_id="valid_trigger_rule_task", python_callable=lambda: None, trigger_rule="all_success")

```

```snapshot
error[AIR301]: `none_failed_or_skipped` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:305:20
    |
305 | @task(trigger_rule="none_failed_or_skipped")
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `none_failed_min_one_success` instead
    |
304 | # snapshot: airflow3-removal
    - @task(trigger_rule="none_failed_or_skipped")
305 + @task(trigger_rule="none_failed_min_one_success")
306 | def invalid_trigger_rule_task():
    |

error[AIR301]: `airflow.utils.trigger_rule.TriggerRule.NONE_FAILED_OR_SKIPPED` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:310:20
    |
310 | @task(trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED)
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `NONE_FAILED_MIN_ONE_SUCCESS` instead
    |
309 | # snapshot: airflow3-removal
    - @task(trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED)
310 + @task(trigger_rule=TriggerRule.NONE_FAILED_MIN_ONE_SUCCESS)
311 | def invalid_trigger_rule_task():
    |

error[AIR301]: `none_failed_or_skipped` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:322:18
    |
322 |     trigger_rule="none_failed_or_skipped",
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `none_failed_min_one_success` instead
    |
321 |     # snapshot: airflow3-removal
    -     trigger_rule="none_failed_or_skipped",
322 +     trigger_rule="none_failed_min_one_success",
323 | )
    |

error[AIR301]: `airflow.utils.trigger_rule.TriggerRule.NONE_FAILED_OR_SKIPPED` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:329:18
    |
329 |     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `NONE_FAILED_MIN_ONE_SUCCESS` instead
    |
328 |     # snapshot: airflow3-removal
    -     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
329 +     trigger_rule=TriggerRule.NONE_FAILED_MIN_ONE_SUCCESS,
330 | )
    |
```

The SDK decorator and standard-provider operator recognize the same trigger-rule values.

```py
from airflow.sdk import task
from airflow.providers.standard.operators.python import PythonOperator

# snapshot: airflow3-removal
@task(trigger_rule="none_failed_or_skipped")
def invalid_trigger_rule_task():
    pass

# snapshot: airflow3-removal
@task(trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED)
def invalid_trigger_rule_task():
    pass

@task(trigger_rule="all_success")
def valid_trigger_rule_task():
    pass

PythonOperator(
    task_id="invalid_trigger_rule_task",
    python_callable=lambda: None,
    # snapshot: airflow3-removal
    trigger_rule="none_failed_or_skipped",
)

PythonOperator(
    task_id="invalid_trigger_rule_task",
    python_callable=lambda: None,
    # snapshot: airflow3-removal
    trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
)

PythonOperator(task_id="valid_trigger_rule_task", python_callable=lambda: None, trigger_rule="all_success")

```

```snapshot
error[AIR301]: `none_failed_or_skipped` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:338:20
    |
338 | @task(trigger_rule="none_failed_or_skipped")
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `none_failed_min_one_success` instead
    |
337 | # snapshot: airflow3-removal
    - @task(trigger_rule="none_failed_or_skipped")
338 + @task(trigger_rule="none_failed_min_one_success")
339 | def invalid_trigger_rule_task():
    |

error[AIR301]: `airflow.utils.trigger_rule.TriggerRule.NONE_FAILED_OR_SKIPPED` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:343:20
    |
343 | @task(trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED)
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `NONE_FAILED_MIN_ONE_SUCCESS` instead
    |
342 | # snapshot: airflow3-removal
    - @task(trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED)
343 + @task(trigger_rule=TriggerRule.NONE_FAILED_MIN_ONE_SUCCESS)
344 | def invalid_trigger_rule_task():
    |

error[AIR301]: `none_failed_or_skipped` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:355:18
    |
355 |     trigger_rule="none_failed_or_skipped",
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `none_failed_min_one_success` instead
    |
354 |     # snapshot: airflow3-removal
    -     trigger_rule="none_failed_or_skipped",
355 +     trigger_rule="none_failed_min_one_success",
356 | )
    |

error[AIR301]: `airflow.utils.trigger_rule.TriggerRule.NONE_FAILED_OR_SKIPPED` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:362:18
    |
362 |     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `NONE_FAILED_MIN_ONE_SUCCESS` instead
    |
361 |     # snapshot: airflow3-removal
    -     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
362 +     trigger_rule=TriggerRule.NONE_FAILED_MIN_ONE_SUCCESS,
363 | )
    |
```

The check applies to SQL provider operators as well.

```py
from airflow.providers.common.sql.operators.sql import SQLExecuteQueryOperator

execute_query = SQLExecuteQueryOperator(
    task_id="execute_query",
    sql="SELECT 1; SELECT * FROM AIRFLOW_DB_METADATA_TABLE LIMIT 1;",
    split_statements=True,
    return_last=False,
    # snapshot: airflow3-removal
    trigger_rule="none_failed_or_skipped",
)

execute_query = SQLExecuteQueryOperator(
    task_id="execute_query",
    sql="SELECT 1; SELECT * FROM AIRFLOW_DB_METADATA_TABLE LIMIT 1;",
    split_statements=True,
    return_last=False,
    # snapshot: airflow3-removal
    trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
)

```

```snapshot
error[AIR301]: `none_failed_or_skipped` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:375:18
    |
375 |     trigger_rule="none_failed_or_skipped",
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `none_failed_min_one_success` instead
    |
374 |     # snapshot: airflow3-removal
    -     trigger_rule="none_failed_or_skipped",
375 +     trigger_rule="none_failed_min_one_success",
376 | )
    |

error[AIR301]: `airflow.utils.trigger_rule.TriggerRule.NONE_FAILED_OR_SKIPPED` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:384:18
    |
384 |     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `NONE_FAILED_MIN_ONE_SUCCESS` instead
    |
383 |     # snapshot: airflow3-removal
    -     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
384 +     trigger_rule=TriggerRule.NONE_FAILED_MIN_ONE_SUCCESS,
385 | )
    |
```

Amazon provider operators are checked for the removed trigger-rule values too.

```py
from airflow.providers.amazon.aws.operators.s3 import S3FileTransformOperator

file_transform = S3FileTransformOperator(
    task_id="file_transform",
    source_s3_key="s3://bucket/key",
    dest_s3_key="s3://bucket_2/key_2",
    transform_script="cp",
    replace=True,
    # snapshot: airflow3-removal
    trigger_rule="none_failed_or_skipped",
)

file_transform = S3FileTransformOperator(
    task_id="file_transform",
    source_s3_key="s3://bucket/key",
    dest_s3_key="s3://bucket_2/key_2",
    transform_script="cp",
    replace=True,
    # snapshot: airflow3-removal
    trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
)

```

```snapshot
error[AIR301]: `none_failed_or_skipped` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:396:18
    |
396 |     trigger_rule="none_failed_or_skipped",
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `none_failed_min_one_success` instead
    |
395 |     # snapshot: airflow3-removal
    -     trigger_rule="none_failed_or_skipped",
396 +     trigger_rule="none_failed_min_one_success",
397 | )
    |

error[AIR301]: `airflow.utils.trigger_rule.TriggerRule.NONE_FAILED_OR_SKIPPED` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:406:18
    |
406 |     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `NONE_FAILED_MIN_ONE_SUCCESS` instead
    |
405 |     # snapshot: airflow3-removal
    -     trigger_rule=TriggerRule.NONE_FAILED_OR_SKIPPED,
406 +     trigger_rule=TriggerRule.NONE_FAILED_MIN_ONE_SUCCESS,
407 | )
    |
```

## Removed context entries

The Dag below passes this function to `PythonOperator`, so its keyword arguments include the task
context.

```py
from __future__ import annotations

from datetime import datetime

import pendulum
from airflow.decorators import dag, task
from airflow.models import DAG
from airflow.models.baseoperator import BaseOperator
from airflow.operators.dummy import DummyOperator
from airflow.plugins_manager import AirflowPlugin
from airflow.providers.standard.operators.python import PythonOperator
from airflow.utils.context import get_current_context


def access_invalid_key_in_context(**context):
    print("access invalid key", context["conf"])  # error: [airflow3-removal]
    print("access invalid key", context.get("conf"))  # error: [airflow3-removal]


```

Task-decorated functions report removed context keys and explicit context parameters.

```py
@task
def access_invalid_key_task_out_of_dag(**context):
    # snapshot: airflow3-removal
    print("access invalid key", context["conf"])
    # snapshot: airflow3-removal
    print("access invalid key", context.get("conf"))


@task
def access_invalid_argument_task_out_of_dag(
    # snapshot: airflow3-removal
    # snapshot: airflow3-removal
    execution_date, tomorrow_ds, logical_date, **context
):
    print("execution date", execution_date)
    # snapshot: airflow3-removal
    print("access invalid key", context.get("conf"))


```

```snapshot
error[AIR301]: `conf` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:23:41
   |
23 |     print("access invalid key", context["conf"])
   |                                         ^^^^^^

error[AIR301]: `conf` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:25:45
   |
25 |     print("access invalid key", context.get("conf"))
   |                                             ^^^^^^

error[AIR301]: `execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:32:5
   |
32 |     execution_date, tomorrow_ds, logical_date, **context
   |     ^^^^^^^^^^^^^^

error[AIR301]: `tomorrow_ds` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:32:21
   |
32 |     execution_date, tomorrow_ds, logical_date, **context
   |                     ^^^^^^^^^^^

error[AIR301]: `conf` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:36:45
   |
36 |     print("access invalid key", context.get("conf"))
   |                                             ^^^^^^
```

The task context reports each removed scheduling and dataset-event key while accepting `logical_date`.

```py
@task
def print_config(**context):
    # This should not throw an error as logical_date is part of airflow context.
    logical_date = context["logical_date"]

    # Removed usage - should trigger violations
    # snapshot: airflow3-removal
    execution_date = context["execution_date"]
    # snapshot: airflow3-removal
    next_ds = context["next_ds"]
    # snapshot: airflow3-removal
    next_ds_nodash = context["next_ds_nodash"]
    # snapshot: airflow3-removal
    next_execution_date = context["next_execution_date"]
    # snapshot: airflow3-removal
    prev_ds = context["prev_ds"]
    # snapshot: airflow3-removal
    prev_ds_nodash = context["prev_ds_nodash"]
    # snapshot: airflow3-removal
    prev_execution_date = context["prev_execution_date"]
    # snapshot: airflow3-removal
    prev_execution_date_success = context["prev_execution_date_success"]
    # snapshot: airflow3-removal
    tomorrow_ds = context["tomorrow_ds"]
    # snapshot: airflow3-removal
    yesterday_ds = context["yesterday_ds"]
    # snapshot: airflow3-removal
    yesterday_ds_nodash = context["yesterday_ds_nodash"]
    # snapshot: airflow3-removal
    events = context["triggering_dataset_events"]


```

```snapshot
error[AIR301]: `execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:46:30
   |
46 |     execution_date = context["execution_date"]
   |                              ^^^^^^^^^^^^^^^^

error[AIR301]: `next_ds` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:48:23
   |
48 |     next_ds = context["next_ds"]
   |                       ^^^^^^^^^

error[AIR301]: `next_ds_nodash` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:50:30
   |
50 |     next_ds_nodash = context["next_ds_nodash"]
   |                              ^^^^^^^^^^^^^^^^

error[AIR301]: `next_execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:52:35
   |
52 |     next_execution_date = context["next_execution_date"]
   |                                   ^^^^^^^^^^^^^^^^^^^^^

error[AIR301]: `prev_ds` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:54:23
   |
54 |     prev_ds = context["prev_ds"]
   |                       ^^^^^^^^^

error[AIR301]: `prev_ds_nodash` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:56:30
   |
56 |     prev_ds_nodash = context["prev_ds_nodash"]
   |                              ^^^^^^^^^^^^^^^^

error[AIR301]: `prev_execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:58:35
   |
58 |     prev_execution_date = context["prev_execution_date"]
   |                                   ^^^^^^^^^^^^^^^^^^^^^

error[AIR301]: `prev_execution_date_success` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:60:43
   |
60 |     prev_execution_date_success = context["prev_execution_date_success"]
   |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error[AIR301]: `tomorrow_ds` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:62:27
   |
62 |     tomorrow_ds = context["tomorrow_ds"]
   |                           ^^^^^^^^^^^^^

error[AIR301]: `yesterday_ds` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:64:28
   |
64 |     yesterday_ds = context["yesterday_ds"]
   |                            ^^^^^^^^^^^^^^

error[AIR301]: `yesterday_ds_nodash` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:66:35
   |
66 |     yesterday_ds_nodash = context["yesterday_ds_nodash"]
   |                                   ^^^^^^^^^^^^^^^^^^^^^

error[AIR301]: `triggering_dataset_events` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:68:22
   |
68 |     events = context["triggering_dataset_events"]
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `triggering_asset_events` instead
   |
67 |     # snapshot: airflow3-removal
   -     events = context["triggering_dataset_events"]
68 +     events = context["triggering_asset_events"]
69 |
   |
```

The same keys are recognized in a context returned by `get_current_context`.

```py
@task
def print_config_with_get_current_context():
    context = get_current_context()
    # snapshot: airflow3-removal
    execution_date = context["execution_date"]
    # error: [airflow3-removal] "`next_ds` is removed in Airflow 3.0"
    next_ds = context["next_ds"]
    # error: [airflow3-removal] "`next_ds_nodash` is removed in Airflow 3.0"
    next_ds_nodash = context["next_ds_nodash"]
    # error: [airflow3-removal] "`next_execution_date` is removed in Airflow 3.0"
    next_execution_date = context["next_execution_date"]
    # error: [airflow3-removal] "`prev_ds` is removed in Airflow 3.0"
    prev_ds = context["prev_ds"]
    # error: [airflow3-removal] "`prev_ds_nodash` is removed in Airflow 3.0"
    prev_ds_nodash = context["prev_ds_nodash"]
    # error: [airflow3-removal] "`prev_execution_date` is removed in Airflow 3.0"
    prev_execution_date = context["prev_execution_date"]
    # error: [airflow3-removal] "`prev_execution_date_success` is removed in Airflow 3.0"
    prev_execution_date_success = context["prev_execution_date_success"]
    # error: [airflow3-removal] "`tomorrow_ds` is removed in Airflow 3.0"
    tomorrow_ds = context["tomorrow_ds"]
    # error: [airflow3-removal] "`yesterday_ds` is removed in Airflow 3.0"
    yesterday_ds = context["yesterday_ds"]
    # error: [airflow3-removal] "`yesterday_ds_nodash` is removed in Airflow 3.0"
    yesterday_ds_nodash = context["yesterday_ds_nodash"]
    # error: [airflow3-removal] "`triggering_dataset_events` is removed in Airflow 3.0"
    events = context["triggering_dataset_events"]


```

```snapshot
error[AIR301]: `execution_date` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:75:30
   |
75 |     execution_date = context["execution_date"]
   |                              ^^^^^^^^^^^^^^^^
```

Context aliases and `.get` access are recognized too.

```py
@task(task_id="print_the_context")
def print_context(ds=None, **kwargs):
    """Print the Airflow context and ds variable from the context."""
    print(ds)
    # snapshot: airflow3-removal
    print(kwargs.get("tomorrow_ds"))
    c = get_current_context()
    # snapshot: airflow3-removal
    c.get("execution_date")


```

```snapshot
error[AIR301]: `tomorrow_ds` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:105:22
    |
105 |     print(kwargs.get("tomorrow_ds"))
    |                      ^^^^^^^^^^^^^

error[AIR301]: `execution_date` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:108:11
    |
108 |     c.get("execution_date")
    |           ^^^^^^^^^^^^^^^^
```

Nested task definitions inside a DAG retain their context checks and bindings.

```py
@dag(
    schedule=None,
    start_date=pendulum.datetime(2021, 1, 1, tz="UTC"),
    catchup=False,
    tags=[""],
)
def invalid_dag():
    @task()
    def access_invalid_key_task(**context):
        # snapshot: airflow3-removal
        print("access invalid key", context.get("conf"))

    @task()
    # snapshot: airflow3-removal
    def access_invalid_key_explicit_task(execution_date):
        print(execution_date)

    task1 = PythonOperator(
        task_id="task1",
        python_callable=access_invalid_key_in_context,
    )

    access_invalid_key_task() >> task1
    access_invalid_key_explicit_task()
    access_invalid_argument_task_out_of_dag()
    access_invalid_key_task_out_of_dag()
    print_config()
    print_config_with_get_current_context()
    print_context()


invalid_dag()

```

```snapshot
error[AIR301]: `conf` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:121:49
    |
121 |         print("access invalid key", context.get("conf"))
    |                                                 ^^^^^^

error[AIR301]: `execution_date` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:125:42
    |
125 |     def access_invalid_key_explicit_task(execution_date):
    |                                          ^^^^^^^^^^^^^^
```

A DAG constructor still reports its removed scheduling argument; template text remains untouched.

```py
with DAG(
    dag_id="example_dag",
    # snapshot: airflow3-removal
    schedule_interval="@daily",
    start_date=datetime(2023, 1, 1),
    template_searchpath=["/templates"],
) as dag:
    task1 = DummyOperator(
        task_id="task1",
        params={
            # Removed variables in template
            "execution_date": "{{ execution_date }}",
            "next_ds": "{{ next_ds }}",
            "prev_ds": "{{ prev_ds }}",
        },
    )


```

```snapshot
error[AIR301]: `schedule_interval` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:147:5
    |
147 |     schedule_interval="@daily",
    |     ^^^^^^^^^^^^^^^^^
help: Use `schedule` instead
    |
146 |     # snapshot: airflow3-removal
    -     schedule_interval="@daily",
147 +     schedule="@daily",
148 |     start_date=datetime(2023, 1, 1),
    |
```

Context accesses in plugin macros and custom operator bodies are not reported, but the removed
named `execute` parameter is.

```py
class CustomMacrosPlugin(AirflowPlugin):
    name = "custom_macros"
    macros = {
        "execution_date_macro": lambda context: context["execution_date"],
        "next_ds_macro": lambda context: context["next_ds"],
    }


class CustomOperator(BaseOperator):
    # snapshot: airflow3-removal
    def execute(self, next_ds, context):
        execution_date = context["execution_date"]
        next_ds = context["next_ds"]
        next_ds_nodash = context["next_ds_nodash"]
        next_execution_date = context["next_execution_date"]
        prev_ds = context["prev_ds"]
        prev_ds_nodash = context["prev_ds_nodash"]
        prev_execution_date = context["prev_execution_date"]
        prev_execution_date_success = context["prev_execution_date_success"]
        tomorrow_ds = context["tomorrow_ds"]
        yesterday_ds = context["yesterday_ds"]
        yesterday_ds_nodash = context["yesterday_ds_nodash"]
        events = context["triggering_dataset_events"]


class CustomOperatorNew(BaseOperator):
    def execute(self, context):
        execution_date = context.get("execution_date")
        next_ds = context.get("next_ds")


```

```snapshot
error[AIR301]: `next_ds` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:172:23
    |
172 |     def execute(self, next_ds, context):
    |                       ^^^^^^^
```

The removed `dag_run.external_trigger` attribute is recognized through context aliases and direct accesses.

```py
@task
def test_dag_run_external_trigger_via_variable(**context):
    dag_run = context["dag_run"]
    # snapshot: airflow3-removal
    print(dag_run.external_trigger)
    print(dag_run.run_type)
    print(dag_run.dag_id)

@task
def test_dag_run_external_trigger_via_get(**context):
    dag_run = context.get("dag_run")
    # snapshot: airflow3-removal
    print(dag_run.external_trigger)

@task
def test_dag_run_external_trigger_direct_subscript(**context):
    # snapshot: airflow3-removal
    print(context["dag_run"].external_trigger)

@task
def test_dag_run_external_trigger_direct_get(**context):
    # snapshot: airflow3-removal
    print(context.get("dag_run").external_trigger)

@task
def test_dag_run_external_trigger_get_current_context():
    context = get_current_context()
    dag_run = context["dag_run"]
    # snapshot: airflow3-removal
    print(dag_run.external_trigger)

```

```snapshot
error[AIR301]: `external_trigger` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:197:19
    |
197 |     print(dag_run.external_trigger)
    |                   ^^^^^^^^^^^^^^^^
help: `external_trigger` is removed; it cannot be accessed from `context["dag_run"]`

error[AIR301]: `external_trigger` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:205:19
    |
205 |     print(dag_run.external_trigger)
    |                   ^^^^^^^^^^^^^^^^
help: `external_trigger` is removed; it cannot be accessed from `context["dag_run"]`

error[AIR301]: `external_trigger` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:210:30
    |
210 |     print(context["dag_run"].external_trigger)
    |                              ^^^^^^^^^^^^^^^^
help: `external_trigger` is removed; it cannot be accessed from `context["dag_run"]`

error[AIR301]: `external_trigger` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:215:34
    |
215 |     print(context.get("dag_run").external_trigger)
    |                                  ^^^^^^^^^^^^^^^^
help: `external_trigger` is removed; it cannot be accessed from `context["dag_run"]`

error[AIR301]: `external_trigger` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:222:19
    |
222 |     print(dag_run.external_trigger)
    |                   ^^^^^^^^^^^^^^^^
help: `external_trigger` is removed; it cannot be accessed from `context["dag_run"]`
```

String keys used to access inlet events are reported; Dataset and Asset keys are accepted.

```py
@task
def test_inlet_events_string_subscript(**context):
    # snapshot: airflow3-removal
    print(context["inlet_events"]["this://is-url"])
    # snapshot: airflow3-removal
    print(context.get("inlet_events")["this://is-url"])
    # snapshot: airflow3-removal
    print(context["inlet_events"].get("this://is-url"))
    # snapshot: airflow3-removal
    print(context.get("inlet_events").get("this://is-url"))


@task
def test_inlet_events_string_subscript_via_variable(**context):
    inlet_events = context["inlet_events"]
    # snapshot: airflow3-removal
    print(inlet_events["this://is-url"])
    # snapshot: airflow3-removal
    print(inlet_events.get("this://is-url"))


@task
def test_inlet_events_dataset_subscript_ok(**context):
    from airflow.datasets import Dataset
    from airflow.sdk import Asset

    print(context["inlet_events"][Dataset("this://is-url")])
    print(context["inlet_events"][Asset("this://is-url")])


```

```snapshot
error[AIR301]: `inlet_events["<uri>"]` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:227:35
    |
227 |     print(context["inlet_events"]["this://is-url"])
    |                                   ^^^^^^^^^^^^^^^
help: Accessing `inlet_events` via a string key is deprecated; use `context["inlet_events"][Asset(uri="this://is-url")]` instead of `context["inlet_events"]["this://is-url"]`.

error[AIR301]: `inlet_events["<uri>"]` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:229:39
    |
229 |     print(context.get("inlet_events")["this://is-url"])
    |                                       ^^^^^^^^^^^^^^^
help: Accessing `inlet_events` via a string key is deprecated; use `context["inlet_events"][Asset(uri="this://is-url")]` instead of `context["inlet_events"]["this://is-url"]`.

error[AIR301]: `inlet_events["<uri>"]` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:231:39
    |
231 |     print(context["inlet_events"].get("this://is-url"))
    |                                       ^^^^^^^^^^^^^^^
help: Accessing `inlet_events` via a string key is deprecated; use `context["inlet_events"][Asset(uri="this://is-url")]` instead of `context["inlet_events"]["this://is-url"]`.

error[AIR301]: `inlet_events["<uri>"]` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:233:43
    |
233 |     print(context.get("inlet_events").get("this://is-url"))
    |                                           ^^^^^^^^^^^^^^^
help: Accessing `inlet_events` via a string key is deprecated; use `context["inlet_events"][Asset(uri="this://is-url")]` instead of `context["inlet_events"]["this://is-url"]`.

error[AIR301]: `inlet_events["<uri>"]` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:240:24
    |
240 |     print(inlet_events["this://is-url"])
    |                        ^^^^^^^^^^^^^^^
help: Accessing `inlet_events` via a string key is deprecated; use `context["inlet_events"][Asset(uri="this://is-url")]` instead of `context["inlet_events"]["this://is-url"]`.

error[AIR301]: `inlet_events["<uri>"]` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:242:28
    |
242 |     print(inlet_events.get("this://is-url"))
    |                            ^^^^^^^^^^^^^^^
help: Accessing `inlet_events` via a string key is deprecated; use `context["inlet_events"][Asset(uri="this://is-url")]` instead of `context["inlet_events"]["this://is-url"]`.
```

Task decorators imported through the SDK recognize removed keys and accept current keys.

```py
from airflow.sdk import task as sdk_task


@sdk_task
def sdk_access_deprecated_context_key(**context):
    # snapshot: airflow3-removal
    execution_date = context["execution_date"]
    # snapshot: airflow3-removal
    next_ds = context["next_ds"]


@sdk_task
def sdk_access_valid_context_key(**context):
    logical_date = context["logical_date"]


```

```snapshot
error[AIR301]: `execution_date` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:260:30
    |
260 |     execution_date = context["execution_date"]
    |                              ^^^^^^^^^^^^^^^^

error[AIR301]: `next_ds` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:262:23
    |
262 |     next_ds = context["next_ds"]
    |                       ^^^^^^^^^
```

Branch and short-circuit task decorator forms are checked as well.

```py
@task.branch
def branch_task_with_deprecated_context(**context):
    # snapshot: airflow3-removal
    execution_date = context["execution_date"]
    return "some_task"


@task.short_circuit
def short_circuit_task_with_deprecated_context(**context):
    # snapshot: airflow3-removal
    next_ds = context["next_ds"]
    return True


@task.branch()
def branch_task_with_call_and_deprecated_context(**context):
    # snapshot: airflow3-removal
    tomorrow_ds = context["tomorrow_ds"]
    return "some_task"

```

```snapshot
error[AIR301]: `execution_date` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:273:30
    |
273 |     execution_date = context["execution_date"]
    |                              ^^^^^^^^^^^^^^^^

error[AIR301]: `next_ds` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:280:23
    |
280 |     next_ds = context["next_ds"]
    |                       ^^^^^^^^^

error[AIR301]: `tomorrow_ds` is removed in Airflow 3.0
   --> src/mdtest_snippet.py:287:27
    |
287 |     tomorrow_ds = context["tomorrow_ds"]
    |                           ^^^^^^^^^^^^^
```

## PythonOperator context keys

A callable can be shared by several operators. Report each read once if any operator relies on
Airflow to supply the key.

```py
from airflow.operators.python import PythonOperator as Operator

def run(**kw):
    print(kw["ti"])
    print(kw.get("prev_ds"))
    # snapshot: airflow3-removal
    print(kw["execution_date"])

Operator(
    task_id="first",
    python_callable=run,
    op_kwargs={"prev_ds": "yesterday", "execution_date": "today"},
)
Operator(task_id="second", python_callable=run, op_kwargs={"prev_ds": "yesterday"})
Operator(task_id="third", python_callable=run, op_kwargs={"prev_ds": "yesterday"})
```

```snapshot
error[AIR301]: `execution_date` is removed in Airflow 3.0
 --> src/mdtest_snippet.py:7:14
  |
7 |     print(kw["execution_date"])
  |              ^^^^^^^^^^^^^^^^
```

## Supplied or unknown PythonOperator arguments

An explicit override supplies the key. Unknown arguments could also supply it.

```py
from airflow.providers.standard.operators.python import PythonOperator

def run(**context):
    print(context["execution_date"])

PythonOperator(task_id="explicit", python_callable=run, op_kwargs={"execution_date": "today"})
PythonOperator(task_id="dynamic", python_callable=run, op_kwargs=options)
PythonOperator(task_id="unpacked", python_callable=run, op_kwargs={**options})
PythonOperator(task_id="computed", python_callable=run, op_kwargs={key: "today"})
PythonOperator(task_id="unknown", python_callable=run, **options)
PythonOperator(task_id="defaults", python_callable=run, default_args=defaults)
```

## Inherited PythonOperator arguments

Both a Dag and a task group can supply `op_kwargs` through `default_args`. A group that sets
only `retries` still inherits the Dag's `op_kwargs`.

```py
from airflow.providers.standard.operators.python import PythonOperator
from airflow.sdk import DAG, TaskGroup as Group

def run(**context):
    print(context["execution_date"])
    print(context.get("prev_ds"))  # error: [airflow3-removal]

defaults = {"op_kwargs": {"execution_date": "today"}}

with DAG("dag_defaults", default_args=defaults):
    PythonOperator(task_id="direct", python_callable=run)
    with Group("extract", default_args={"retries": 2}):
        PythonOperator(task_id="nested", python_callable=run)

with DAG("group_defaults"):
    with Group("extract", default_args=defaults):
        PythonOperator(task_id="grouped", python_callable=run)
```

## PythonOperator override precedence

A nearer `op_kwargs` replaces the entire inherited mapping, including when it is empty.

```py
from airflow.operators.python import PythonOperator
from airflow import DAG
from airflow.utils.task_group import TaskGroup

def grouped(**kw):
    print(kw["execution_date"])  # error: [airflow3-removal]
    print(kw["prev_ds"])

def direct(**kw):
    print(kw["execution_date"])  # error: [airflow3-removal]

with DAG("example", default_args={"op_kwargs": {"execution_date": "today"}}):
    with TaskGroup("extract", default_args={"op_kwargs": {"prev_ds": "yesterday"}}):
        PythonOperator(task_id="grouped", python_callable=grouped)
    PythonOperator(task_id="direct", python_callable=direct, op_kwargs={})
```

## PythonOperator defaults apply only to the enclosing Dag

Supplying a key in one Dag does not protect a second use of the callable in another Dag.

```py
from airflow.providers.standard.operators.python import PythonOperator
from airflow.sdk import DAG

def run(**kw):
    print(kw["execution_date"])  # error: [airflow3-removal]

with DAG("supplied", default_args={"op_kwargs": {"execution_date": "today"}}):
    PythonOperator(task_id="first", python_callable=run)

with DAG("missing", default_args={"retries": 2}):
    PythonOperator(task_id="second", python_callable=run)
```

## Unknown inherited PythonOperator arguments

An unknown mapping could supply the key.

```py
from airflow.providers.standard.operators.python import PythonOperator
from airflow.sdk import DAG

def run(**context):
    print(context["execution_date"])

with DAG("dynamic", default_args=get_defaults()):
    PythonOperator(task_id="dynamic", python_callable=run)

with DAG("unpacked", default_args={**options, "retries": 2}):
    PythonOperator(task_id="unpacked", python_callable=run)
```

## PythonOperator callable and parameter bindings

Only reads from the callable's own variadic keyword parameter use the task context.

```py
from airflow.operators.python_operator import PythonOperator

def run(data, **context):
    print(data["conf"])
    context["conf"] = "custom"
    print(context["execution_date"])  # error: [airflow3-removal]

    def nested(**context):
        print(context["conf"])

PythonOperator(task_id="run", python_callable=run, op_args=[{}])

def rebound(**context):
    context = {}
    print(context["conf"])

PythonOperator(task_id="rebound", python_callable=rebound)

def unrelated(**context):
    print(context["conf"])

other.PythonOperator(task_id="other", python_callable=unrelated)
PythonOperator(task_id="indirect", python_callable=choose(unrelated))
PythonOperator(task_id="callback", python_callable=unknown, on_success_callback=unrelated)

if condition:
    def ambiguous(**context):
        print(context["conf"])
else:
    def ambiguous(**context):
        print(context["conf"])

PythonOperator(task_id="ambiguous", python_callable=ambiguous)
```

## Removed plugin extensions

Airflow 3 no longer accepts operator, sensor, hook, or executor extensions on `AirflowPlugin`; the
other extension fields remain accepted.

```py
from airflow.plugins_manager import AirflowPlugin

class AirflowTestPlugin(AirflowPlugin):
    name = "test_plugin"
    # --- Invalid extensions start
    # snapshot: airflow3-removal
    operators = [PluginOperator]
    # error: [airflow3-removal] "`sensors` is removed in Airflow 3.0"
    sensors = [PluginSensorOperator]
    # error: [airflow3-removal] "`hooks` is removed in Airflow 3.0"
    hooks = [PluginHook]
    # error: [airflow3-removal] "`executors` is removed in Airflow 3.0"
    executors = [PluginExecutor]
    # --- Invalid extensions end
    macros = [plugin_macro]
    flask_blueprints = [bp]
    appbuilder_views = [v_appbuilder_package]
    appbuilder_menu_items = [appbuilder_mitem, appbuilder_mitem_toplevel]
    global_operator_extra_links = [
        AirflowLink(),
        GithubLink(),
    ]
    operator_extra_links = [
        GoogleLink(),
        AirflowLink2(),
        CustomOpLink(),
        CustomBaseIndexOpLink(1),
    ]
    timetables = [CustomCronDataIntervalTimetable]
    listeners = [empty_listener, ClassBasedListener()]
    ti_deps = [CustomTestTriggerRule()]
    priority_weight_strategies = [CustomPriorityWeightStrategy]

```

```snapshot
error[AIR301]: `operators` is removed in Airflow 3.0
 --> src/mdtest_snippet.py:7:5
  |
7 |     operators = [PluginOperator]
  |     ^^^^^^^^^
help: This extension should just be imported as a regular python module.
```

## Removed decorator

The obsolete `@apply_defaults` decorator has a safe deletion fix.

```py
from airflow.models.baseoperator import BaseOperator
from airflow.utils.decorators import apply_defaults

class DecoratedOperator(BaseOperator):
    # snapshot: airflow3-removal
    @apply_defaults
    def __init__(self, message, **kwargs):
        super().__init__(**kwargs)
        self.message = message

    def execute(self, context):
        print(self.message)
```

```snapshot
error[AIR301]: `apply_defaults` is removed in Airflow 3.0
 --> src/mdtest_snippet.py:6:5
  |
6 |     @apply_defaults
  |     ^^^^^^^^^^^^^^^
help: `apply_defaults` is now unconditionally done and can be safely removed.
  |
5 |     # snapshot: airflow3-removal
  -     @apply_defaults
6 |     def __init__(self, message, **kwargs):
  |
```

An operator without that decorator is accepted.

```py
class ExampleOperator(BaseOperator):
    def __init__(self, message, **kwargs):
        super().__init__(**kwargs)
        self.message = message

    def execute(self, context):
        print(self.message)

```

## Provider and asset replacements

Removed provider and asset names receive their specific safe replacements.

```py
from __future__ import annotations

from airflow.providers.amazon.aws.auth_manager.avp.entities import AvpEntities
from airflow.providers.openlineage.utils.utils import (
    DatasetInfo,
    translate_airflow_dataset,
)
from airflow.secrets.local_filesystem import load_connections
from airflow.security.permissions import RESOURCE_DATASET

# snapshot: airflow3-removal
AvpEntities.DATASET
```

```snapshot
error[AIR301]: `airflow.providers.amazon.aws.auth_manager.avp.entities.AvpEntities.DATASET` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:12:1
   |
12 | AvpEntities.DATASET
   | ^^^^^^^^^^^^^^^^^^^
help: Use `AvpEntities.ASSET` from `airflow.providers.amazon.aws.auth_manager.avp.entities` instead.
   |
11 | # snapshot: airflow3-removal
   - AvpEntities.DATASET
12 + AvpEntities
13 | # snapshot: airflow3-removal
   |
```

OpenLineage dataset helpers are renamed.

```py
# snapshot: airflow3-removal
DatasetInfo()
# snapshot: airflow3-removal
translate_airflow_dataset()
```

```snapshot
error[AIR301]: `airflow.providers.openlineage.utils.utils.DatasetInfo` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:14:1
   |
14 | DatasetInfo()
   | ^^^^^^^^^^^
help: Use `AssetInfo` from `airflow.providers.openlineage.utils.utils` instead.
   |
6  |     translate_airflow_dataset,
7  + AssetInfo,
8  | )
--------------------------------------------------------------------------------
14 | # snapshot: airflow3-removal
   - DatasetInfo()
15 + AssetInfo()
16 | # snapshot: airflow3-removal
   |

error[AIR301]: `airflow.providers.openlineage.utils.utils.translate_airflow_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:16:1
   |
16 | translate_airflow_dataset()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `translate_airflow_asset` from `airflow.providers.openlineage.utils.utils` instead.
   |
6  |     translate_airflow_dataset,
7  + translate_airflow_asset,
8  | )
--------------------------------------------------------------------------------
16 | # snapshot: airflow3-removal
   - translate_airflow_dataset()
17 + translate_airflow_asset()
18 | # snapshot: airflow3-removal
   |
```

The local-filesystem connection loader and dataset permission constant also have replacements.

```py
# snapshot: airflow3-removal
load_connections()

# snapshot: airflow3-removal
RESOURCE_DATASET
```

```snapshot
error[AIR301]: `airflow.secrets.local_filesystem.load_connections` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:18:1
   |
18 | load_connections()
   | ^^^^^^^^^^^^^^^^
help: Use `load_connections_dict` from `airflow.secrets.local_filesystem` instead.
   |
7  | )
   - from airflow.secrets.local_filesystem import load_connections
8  + from airflow.secrets.local_filesystem import load_connections, load_connections_dict
9  | from airflow.security.permissions import RESOURCE_DATASET
--------------------------------------------------------------------------------
17 | # snapshot: airflow3-removal
   - load_connections()
18 + load_connections_dict()
19 |
   |

error[AIR301]: `airflow.security.permissions.RESOURCE_DATASET` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:21:1
   |
21 | RESOURCE_DATASET
   | ^^^^^^^^^^^^^^^^
help: Use `RESOURCE_ASSET` from `airflow.security.permissions` instead.
   |
8  | from airflow.secrets.local_filesystem import load_connections
   - from airflow.security.permissions import RESOURCE_DATASET
9  + from airflow.security.permissions import RESOURCE_DATASET, RESOURCE_ASSET
10 |
--------------------------------------------------------------------------------
20 | # snapshot: airflow3-removal
   - RESOURCE_DATASET
21 + RESOURCE_ASSET
22 | from airflow.providers.amazon.aws.datasets.s3 import (
   |
```

Amazon S3 dataset helpers are updated, while the common-I/O helpers shown here are accepted.

```py
from airflow.providers.amazon.aws.datasets.s3 import (
    convert_dataset_to_openlineage as s3_convert_dataset_to_openlineage,
)
from airflow.providers.amazon.aws.datasets.s3 import create_dataset as s3_create_dataset

# snapshot: airflow3-removal
s3_create_dataset()
# snapshot: airflow3-removal
s3_convert_dataset_to_openlineage()

from airflow.providers.common.io.dataset.file import (
    convert_dataset_to_openlineage as io_convert_dataset_to_openlineage,
)
from airflow.providers.common.io.dataset.file import create_dataset as io_create_dataset

io_create_dataset()
io_convert_dataset_to_openlineage()
```

```snapshot
error[AIR301]: `airflow.providers.amazon.aws.datasets.s3.create_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:28:1
   |
28 | s3_create_dataset()
   | ^^^^^^^^^^^^^^^^^
help: Use `create_asset` from `airflow.providers.amazon.aws.assets.s3` instead.
   |
25 | from airflow.providers.amazon.aws.datasets.s3 import create_dataset as s3_create_dataset
26 + from airflow.providers.amazon.aws.assets.s3 import create_asset
27 |
28 | # snapshot: airflow3-removal
   - s3_create_dataset()
29 + create_asset()
30 | # snapshot: airflow3-removal
   |

error[AIR301]: `airflow.providers.amazon.aws.datasets.s3.convert_dataset_to_openlineage` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:30:1
   |
30 | s3_convert_dataset_to_openlineage()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `convert_asset_to_openlineage` from `airflow.providers.amazon.aws.assets.s3` instead.
   |
25 | from airflow.providers.amazon.aws.datasets.s3 import create_dataset as s3_create_dataset
26 + from airflow.providers.amazon.aws.assets.s3 import convert_asset_to_openlineage
27 |
28 | # snapshot: airflow3-removal
29 | s3_create_dataset()
30 | # snapshot: airflow3-removal
   - s3_convert_dataset_to_openlineage()
31 + convert_asset_to_openlineage()
32 |
   |
```

The corresponding BigQuery and GCS helpers have provider-specific replacements.

```py
from airflow.providers.google.datasets.bigquery import (
    create_dataset as bigquery_create_dataset,
)

# snapshot: airflow3-removal
bigquery_create_dataset()

from airflow.providers.google.datasets.gcs import (
    convert_dataset_to_openlineage as gcs_convert_dataset_to_openlineage,
)
from airflow.providers.google.datasets.gcs import create_dataset as gcs_create_dataset

# snapshot: airflow3-removal
gcs_create_dataset()
# snapshot: airflow3-removal
gcs_convert_dataset_to_openlineage()
```

```snapshot
error[AIR301]: `airflow.providers.google.datasets.bigquery.create_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:44:1
   |
44 | bigquery_create_dataset()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `create_asset` from `airflow.providers.google.assets.bigquery` instead.
   |
41 | )
42 + from airflow.providers.google.assets.bigquery import create_asset
43 |
44 | # snapshot: airflow3-removal
   - bigquery_create_dataset()
45 + create_asset()
46 |
   |

error[AIR301]: `airflow.providers.google.datasets.gcs.create_dataset` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:52:1
   |
52 | gcs_create_dataset()
   | ^^^^^^^^^^^^^^^^^^
help: Use `create_asset` from `airflow.providers.google.assets.gcs` instead.
   |
49 | from airflow.providers.google.datasets.gcs import create_dataset as gcs_create_dataset
50 + from airflow.providers.google.assets.gcs import create_asset
51 |
52 | # snapshot: airflow3-removal
   - gcs_create_dataset()
53 + create_asset()
54 | # snapshot: airflow3-removal
   |

error[AIR301]: `airflow.providers.google.datasets.gcs.convert_dataset_to_openlineage` is removed in Airflow 3.0
  --> src/mdtest_snippet.py:54:1
   |
54 | gcs_convert_dataset_to_openlineage()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `convert_asset_to_openlineage` from `airflow.providers.google.assets.gcs` instead.
   |
49 | from airflow.providers.google.datasets.gcs import create_dataset as gcs_create_dataset
50 + from airflow.providers.google.assets.gcs import convert_asset_to_openlineage
51 |
52 | # snapshot: airflow3-removal
53 | gcs_create_dataset()
54 | # snapshot: airflow3-removal
   - gcs_convert_dataset_to_openlineage()
55 + convert_asset_to_openlineage()
   |
```

## Import moved to SDK

Moving `get_current_context` to the SDK changes its import and is marked unsafe.

```py
from airflow.operators.python import get_current_context

# snapshot: airflow3-removal
get_current_context()

```

```snapshot
error[AIR301]: `airflow.operators.python.get_current_context` is removed in Airflow 3.0
 --> src/mdtest_snippet.py:4:1
  |
4 | get_current_context()
  | ^^^^^^^^^^^^^^^^^^^
help: `get_current_context` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
  |
  - from airflow.operators.python import get_current_context
1 + from airflow.sdk import get_current_context
2 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Compatibility import

A fallback import that supports both old and new Airflow versions is accepted.

```py
from __future__ import annotations

try:
    from airflow.assets.manager import AssetManager
except ModuleNotFoundError:
    from airflow.datasets.manager import DatasetManager as AssetManager

AssetManager()

```
