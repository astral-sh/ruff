# `airflow3-suggested-update` (`AIR311`)

```toml
target-version = "py315"
lint.select = ["AIR311"]
```

## Arguments and imports

Airflow 3 recommends moving `DAG` to the SDK and reports its deprecated `sla_miss_callback`
argument.

```py
from __future__ import annotations

from datetime import timedelta

from airflow import DAG, dag
from airflow.operators.datetime import BranchDateTimeOperator

def sla_callback(*arg, **kwargs):
    pass

# snapshot: airflow3-suggested-update
# snapshot: airflow3-suggested-update
DAG(dag_id="class_sla_callback", sla_miss_callback=sla_callback)
```

```snapshot
error[AIR311]: `airflow.DAG` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:13:1
   |
13 | DAG(dag_id="class_sla_callback", sla_miss_callback=sla_callback)
   | ^^^
help: `DAG` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
  |
4 |
  - from airflow import DAG, dag
5 + from airflow import dag
6 | from airflow.operators.datetime import BranchDateTimeOperator
7 + from airflow.sdk import DAG
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `sla_miss_callback` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:13:34
   |
13 | DAG(dag_id="class_sla_callback", sla_miss_callback=sla_callback)
   |                                  ^^^^^^^^^^^^^^^^^
```

The equivalent decorator argument is reported too.

```py
# snapshot: airflow3-suggested-update
@dag(sla_miss_callback=sla_callback)
def decorator_sla_callback():
    pass
```

```snapshot
error[AIR311]: `sla_miss_callback` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:15:6
   |
15 | @dag(sla_miss_callback=sla_callback)
   |      ^^^^^^^^^^^^^^^^^
```

An operator’s deprecated `sla` argument is also reported.

```py
@dag()
def decorator_deprecated_operator_args():
    branch_dt_op2 = BranchDateTimeOperator(
        task_id="branch_dt_op2",
        # snapshot: airflow3-suggested-update
        sla=timedelta(seconds=10),
    )

    branch_dt_op2

```

```snapshot
error[AIR311]: `sla` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:23:9
   |
23 |         sla=timedelta(seconds=10),
   |         ^^^
```

## SDK names

A `Dataset` imported from the Airflow root has an SDK replacement.

```py
from __future__ import annotations

from airflow import Dataset as DatasetFromRoot
from airflow.datasets import (
    Dataset,
    DatasetAlias,
    DatasetAll,
    DatasetAny,
    expand_alias_to_datasets,
)
from airflow.datasets.metadata import Metadata
from airflow.decorators import (
    dag,
    setup,
    task,
    task_group,
)

# snapshot: airflow3-suggested-update
DatasetFromRoot()

```

```snapshot
error[AIR311]: `airflow.Dataset` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:20:1
   |
20 | DatasetFromRoot()
   | ^^^^^^^^^^^^^^^
help: `Asset` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
17 | )
18 + from airflow.sdk import Asset
19 |
20 | # snapshot: airflow3-suggested-update
   - DatasetFromRoot()
21 + Asset()
22 |
   |
```

Dataset classes, aliases, metadata, and expansion helpers are mapped from their old modules.

```py
# snapshot: airflow3-suggested-update
Dataset()
# snapshot: airflow3-suggested-update
DatasetAlias()
# snapshot: airflow3-suggested-update
DatasetAll()
# snapshot: airflow3-suggested-update
DatasetAny()
# snapshot: airflow3-suggested-update
Metadata()
# snapshot: airflow3-suggested-update
expand_alias_to_datasets()

```

```snapshot
error[AIR311]: `airflow.datasets.Dataset` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:23:1
   |
23 | Dataset()
   | ^^^^^^^
help: `Asset` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
17 | )
18 + from airflow.sdk import Asset
19 |
--------------------------------------------------------------------------------
23 | # snapshot: airflow3-suggested-update
   - Dataset()
24 + Asset()
25 | # snapshot: airflow3-suggested-update
   |


error[AIR311]: `airflow.datasets.DatasetAlias` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:25:1
   |
25 | DatasetAlias()
   | ^^^^^^^^^^^^
help: `AssetAlias` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
17 | )
18 + from airflow.sdk import AssetAlias
19 |
--------------------------------------------------------------------------------
25 | # snapshot: airflow3-suggested-update
   - DatasetAlias()
26 + AssetAlias()
27 | # snapshot: airflow3-suggested-update
   |


error[AIR311]: `airflow.datasets.DatasetAll` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:27:1
   |
27 | DatasetAll()
   | ^^^^^^^^^^
help: `AssetAll` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
17 | )
18 + from airflow.sdk import AssetAll
19 |
--------------------------------------------------------------------------------
27 | # snapshot: airflow3-suggested-update
   - DatasetAll()
28 + AssetAll()
29 | # snapshot: airflow3-suggested-update
   |


error[AIR311]: `airflow.datasets.DatasetAny` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:29:1
   |
29 | DatasetAny()
   | ^^^^^^^^^^
help: `AssetAny` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
17 | )
18 + from airflow.sdk import AssetAny
19 |
--------------------------------------------------------------------------------
29 | # snapshot: airflow3-suggested-update
   - DatasetAny()
30 + AssetAny()
31 | # snapshot: airflow3-suggested-update
   |


error[AIR311]: `airflow.datasets.metadata.Metadata` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:31:1
   |
31 | Metadata()
   | ^^^^^^^^
help: `Metadata` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
10 | )
   - from airflow.datasets.metadata import Metadata
11 | from airflow.decorators import (
--------------------------------------------------------------------------------
16 | )
17 + from airflow.sdk import Metadata
18 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.datasets.expand_alias_to_datasets` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:33:1
   |
33 | expand_alias_to_datasets()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `expand_alias_to_assets` from `airflow.models.asset` instead.
   |
17 | )
18 + from airflow.models.asset import expand_alias_to_assets
19 |
--------------------------------------------------------------------------------
33 | # snapshot: airflow3-suggested-update
   - expand_alias_to_datasets()
34 + expand_alias_to_assets()
35 |
   |
```

DAG and task decorators have suggested replacements too.

```py
# snapshot: airflow3-suggested-update
dag()
# snapshot: airflow3-suggested-update
task()
# snapshot: airflow3-suggested-update
task_group()
# snapshot: airflow3-suggested-update
setup()
```

```snapshot
error[AIR311]: `airflow.decorators.dag` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:36:1
   |
36 | dag()
   | ^^^
help: `dag` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
12 | from airflow.decorators import (
   -     dag,
13 |     setup,
14 |     task,
15 |     task_group,
16 | )
17 + from airflow.sdk import dag
18 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.decorators.task` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:38:1
   |
38 | task()
   | ^^^^
help: `task` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
14 |     setup,
   -     task,
15 |     task_group,
16 | )
17 + from airflow.sdk import task
18 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.decorators.task_group` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:40:1
   |
40 | task_group()
   | ^^^^^^^^^^
help: `task_group` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
15 |     task,
   -     task_group,
16 | )
17 + from airflow.sdk import task_group
18 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.decorators.setup` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:42:1
   |
42 | setup()
   | ^^^^^
help: `setup` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
13 |     dag,
   -     setup,
14 |     task,
15 |     task_group,
16 | )
17 + from airflow.sdk import setup
18 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The teardown decorator is recognized through its own import.

```py
from airflow.decorators import teardown
from airflow.io.path import ObjectStoragePath
from airflow.io.store import attach
from airflow.models import DAG as DAGFromModel
from airflow.models import (
    Connection,
    Variable,
)
from airflow.models.baseoperator import chain, chain_linear, cross_downstream
from airflow.models.baseoperatorlink import BaseOperatorLink

# snapshot: airflow3-suggested-update
teardown()

```

```snapshot
error[AIR311]: `airflow.decorators.teardown` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:55:1
   |
55 | teardown()
   | ^^^^^^^^
help: `teardown` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
42 | setup()
   - from airflow.decorators import teardown
43 | from airflow.io.path import ObjectStoragePath
--------------------------------------------------------------------------------
51 | from airflow.models.baseoperatorlink import BaseOperatorLink
52 + from airflow.sdk import teardown
53 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Object-storage names moved into the SDK.

```py
# snapshot: airflow3-suggested-update
ObjectStoragePath()
# snapshot: airflow3-suggested-update
attach()

```

```snapshot
error[AIR311]: `airflow.io.path.ObjectStoragePath` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:58:1
   |
58 | ObjectStoragePath()
   | ^^^^^^^^^^^^^^^^^
help: `ObjectStoragePath` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
43 | from airflow.decorators import teardown
   - from airflow.io.path import ObjectStoragePath
44 | from airflow.io.store import attach
--------------------------------------------------------------------------------
51 | from airflow.models.baseoperatorlink import BaseOperatorLink
52 + from airflow.sdk import ObjectStoragePath
53 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.io.store.attach` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:60:1
   |
60 | attach()
   | ^^^^^^
help: `attach` has been moved to `airflow.sdk.io` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
44 | from airflow.io.path import ObjectStoragePath
   - from airflow.io.store import attach
45 | from airflow.models import DAG as DAGFromModel
--------------------------------------------------------------------------------
51 | from airflow.models.baseoperatorlink import BaseOperatorLink
52 + from airflow.sdk.io import attach
53 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The model imports for connections, DAGs, and variables have replacements.

```py
# snapshot: airflow3-suggested-update
Connection()
# snapshot: airflow3-suggested-update
DAGFromModel()
# snapshot: airflow3-suggested-update
Variable()

```

```snapshot
error[AIR311]: `airflow.models.Connection` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:63:1
   |
63 | Connection()
   | ^^^^^^^^^^
help: `Connection` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
47 | from airflow.models import (
   -     Connection,
48 |     Variable,
49 | )
50 | from airflow.models.baseoperator import chain, chain_linear, cross_downstream
51 | from airflow.models.baseoperatorlink import BaseOperatorLink
52 + from airflow.sdk import Connection
53 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.models.DAG` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:65:1
   |
65 | DAGFromModel()
   | ^^^^^^^^^^^^
help: `DAG` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
52 | from airflow.models.baseoperatorlink import BaseOperatorLink
53 + from airflow.sdk import DAG
54 |
--------------------------------------------------------------------------------
65 | # snapshot: airflow3-suggested-update
   - DAGFromModel()
66 + DAG()
67 | # snapshot: airflow3-suggested-update
   |


error[AIR311]: `airflow.models.Variable` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:67:1
   |
67 | Variable()
   | ^^^^^^^^
help: `Variable` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
48 |     Connection,
   -     Variable,
49 | )
50 | from airflow.models.baseoperator import chain, chain_linear, cross_downstream
51 | from airflow.models.baseoperatorlink import BaseOperatorLink
52 + from airflow.sdk import Variable
53 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Base-operator dependency helpers are mapped individually.

```py
# snapshot: airflow3-suggested-update
chain()
# snapshot: airflow3-suggested-update
chain_linear()
# snapshot: airflow3-suggested-update
cross_downstream()

```

```snapshot
error[AIR311]: `airflow.models.baseoperator.chain` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:70:1
   |
70 | chain()
   | ^^^^^
help: `chain` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
50 | )
   - from airflow.models.baseoperator import chain, chain_linear, cross_downstream
51 + from airflow.models.baseoperator import chain_linear, cross_downstream
52 | from airflow.models.baseoperatorlink import BaseOperatorLink
53 + from airflow.sdk import chain
54 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.models.baseoperator.chain_linear` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:72:1
   |
72 | chain_linear()
   | ^^^^^^^^^^^^
help: `chain_linear` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
50 | )
   - from airflow.models.baseoperator import chain, chain_linear, cross_downstream
51 + from airflow.models.baseoperator import chain, cross_downstream
52 | from airflow.models.baseoperatorlink import BaseOperatorLink
53 + from airflow.sdk import chain_linear
54 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.models.baseoperator.cross_downstream` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:74:1
   |
74 | cross_downstream()
   | ^^^^^^^^^^^^^^^^
help: `cross_downstream` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
50 | )
   - from airflow.models.baseoperator import chain, chain_linear, cross_downstream
51 + from airflow.models.baseoperator import chain, chain_linear
52 | from airflow.models.baseoperatorlink import BaseOperatorLink
53 + from airflow.sdk import cross_downstream
54 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The base operator link also moved.

```py
# snapshot: airflow3-suggested-update
BaseOperatorLink()

```

```snapshot
error[AIR311]: `airflow.models.baseoperatorlink.BaseOperatorLink` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:77:1
   |
77 | BaseOperatorLink()
   | ^^^^^^^^^^^^^^^^
help: `BaseOperatorLink` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
51 | from airflow.models.baseoperator import chain, chain_linear, cross_downstream
   - from airflow.models.baseoperatorlink import BaseOperatorLink
52 + from airflow.sdk import BaseOperatorLink
53 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Dataset schedules and DAG parsing context have suggested updates; the schedule argument is checked separately.

```py
from airflow.timetables.datasets import DatasetOrTimeSchedule
from airflow.utils.dag_parsing_context import get_parsing_context

# snapshot: airflow3-suggested-update
# snapshot: airflow3-suggested-update
DatasetOrTimeSchedule(datasets=[])

# snapshot: airflow3-suggested-update
get_parsing_context()

```

```snapshot
error[AIR311]: `airflow.timetables.datasets.DatasetOrTimeSchedule` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:84:1
   |
84 | DatasetOrTimeSchedule(datasets=[])
   | ^^^^^^^^^^^^^^^^^^^^^
help: Use `AssetOrTimeSchedule` from `airflow.timetables.assets` instead.
   |
80 | from airflow.utils.dag_parsing_context import get_parsing_context
81 + from airflow.timetables.assets import AssetOrTimeSchedule
82 |
83 | # snapshot: airflow3-suggested-update
84 | # snapshot: airflow3-suggested-update
   - DatasetOrTimeSchedule(datasets=[])
85 + AssetOrTimeSchedule(datasets=[])
86 |
   |


error[AIR311]: `datasets` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:84:23
   |
84 | DatasetOrTimeSchedule(datasets=[])
   |                       ^^^^^^^^
help: Use `assets` instead
   |
83 | # snapshot: airflow3-suggested-update
   - DatasetOrTimeSchedule(datasets=[])
84 + DatasetOrTimeSchedule(assets=[])
85 |
   |


error[AIR311]: `airflow.utils.dag_parsing_context.get_parsing_context` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:87:1
   |
87 | get_parsing_context()
   | ^^^^^^^^^^^^^^^^^^^
help: `get_parsing_context` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
79 | from airflow.timetables.datasets import DatasetOrTimeSchedule
   - from airflow.utils.dag_parsing_context import get_parsing_context
80 + from airflow.sdk import get_parsing_context
81 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The base decorator helper classes and functions have SDK replacements.

```py
from airflow.decorators.base import (
    DecoratedMappedOperator,
    DecoratedOperator,
    TaskDecorator,
    get_unique_task_id,
    task_decorator_factory,
)

# snapshot: airflow3-suggested-update
DecoratedMappedOperator()
# snapshot: airflow3-suggested-update
DecoratedOperator()
# snapshot: airflow3-suggested-update
TaskDecorator()
# snapshot: airflow3-suggested-update
get_unique_task_id()
# snapshot: airflow3-suggested-update
task_decorator_factory()


```

```snapshot
error[AIR311]: `airflow.decorators.base.DecoratedMappedOperator` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:98:1
   |
98 | DecoratedMappedOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: `DecoratedMappedOperator` has been moved to `airflow.sdk.bases.decorator` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
89 | from airflow.decorators.base import (
   -     DecoratedMappedOperator,
90 |     DecoratedOperator,
--------------------------------------------------------------------------------
94 | )
95 + from airflow.sdk.bases.decorator import DecoratedMappedOperator
96 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.decorators.base.DecoratedOperator` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:100:1
    |
100 | DecoratedOperator()
    | ^^^^^^^^^^^^^^^^^
help: `DecoratedOperator` has been moved to `airflow.sdk.bases.decorator` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
90 |     DecoratedMappedOperator,
   -     DecoratedOperator,
91 |     TaskDecorator,
92 |     get_unique_task_id,
93 |     task_decorator_factory,
94 | )
95 + from airflow.sdk.bases.decorator import DecoratedOperator
96 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.decorators.base.TaskDecorator` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:102:1
    |
102 | TaskDecorator()
    | ^^^^^^^^^^^^^
help: `TaskDecorator` has been moved to `airflow.sdk.bases.decorator` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
91 |     DecoratedOperator,
   -     TaskDecorator,
92 |     get_unique_task_id,
93 |     task_decorator_factory,
94 | )
95 + from airflow.sdk.bases.decorator import TaskDecorator
96 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.decorators.base.get_unique_task_id` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:104:1
    |
104 | get_unique_task_id()
    | ^^^^^^^^^^^^^^^^^^
help: `get_unique_task_id` has been moved to `airflow.sdk.bases.decorator` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
92 |     TaskDecorator,
   -     get_unique_task_id,
93 |     task_decorator_factory,
94 | )
95 + from airflow.sdk.bases.decorator import get_unique_task_id
96 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.decorators.base.task_decorator_factory` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:106:1
    |
106 | task_decorator_factory()
    | ^^^^^^^^^^^^^^^^^^^^^^
help: `task_decorator_factory` has been moved to `airflow.sdk.bases.decorator` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
   |
93 |     get_unique_task_id,
   -     task_decorator_factory,
94 | )
95 + from airflow.sdk.bases.decorator import task_decorator_factory
96 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Parameter classes are recognized from the models package.

```py
from airflow.models import DagParam, Param, ParamsDict

# snapshot: airflow3-suggested-update
Param()
# snapshot: airflow3-suggested-update
DagParam()
# snapshot: airflow3-suggested-update
ParamsDict()


```

```snapshot
error[AIR311]: `airflow.models.Param` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:112:1
    |
112 | Param()
    | ^^^^^
help: `Param` has been moved to `airflow.sdk.definitions.param` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
108 |
    - from airflow.models import DagParam, Param, ParamsDict
109 + from airflow.models import DagParam, ParamsDict
110 + from airflow.sdk.definitions.param import Param
111 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.models.DagParam` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:114:1
    |
114 | DagParam()
    | ^^^^^^^^
help: `DagParam` has been moved to `airflow.sdk.definitions.param` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
108 |
    - from airflow.models import DagParam, Param, ParamsDict
109 + from airflow.models import Param, ParamsDict
110 + from airflow.sdk.definitions.param import DagParam
111 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.models.ParamsDict` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:116:1
    |
116 | ParamsDict()
    | ^^^^^^^^^^
help: `ParamsDict` has been moved to `airflow.sdk.definitions.param` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
108 |
    - from airflow.models import DagParam, Param, ParamsDict
109 + from airflow.models import DagParam, Param
110 + from airflow.sdk.definitions.param import ParamsDict
111 |
    |
note: This is an unsafe fix and may change runtime behavior
```

The original parameter module paths are mapped independently.

```py
from airflow.models.param import DagParam, Param, ParamsDict

# snapshot: airflow3-suggested-update
Param()
# snapshot: airflow3-suggested-update
DagParam()
# snapshot: airflow3-suggested-update
ParamsDict()


```

```snapshot
error[AIR311]: `airflow.models.param.Param` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:122:1
    |
122 | Param()
    | ^^^^^
help: `Param` has been moved to `airflow.sdk.definitions.param` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
118 |
    - from airflow.models.param import DagParam, Param, ParamsDict
119 + from airflow.models.param import DagParam, ParamsDict
120 + from airflow.sdk.definitions.param import Param
121 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.models.param.DagParam` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:124:1
    |
124 | DagParam()
    | ^^^^^^^^
help: `DagParam` has been moved to `airflow.sdk.definitions.param` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
118 |
    - from airflow.models.param import DagParam, Param, ParamsDict
119 + from airflow.models.param import Param, ParamsDict
120 + from airflow.sdk.definitions.param import DagParam
121 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.models.param.ParamsDict` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:126:1
    |
126 | ParamsDict()
    | ^^^^^^^^^^
help: `ParamsDict` has been moved to `airflow.sdk.definitions.param` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
118 |
    - from airflow.models.param import DagParam, Param, ParamsDict
119 + from airflow.models.param import DagParam, Param
120 + from airflow.sdk.definitions.param import ParamsDict
121 |
    |
note: This is an unsafe fix and may change runtime behavior
```

Base sensor classes, return values, and decorators have suggested updates.

```py
from airflow.sensors.base import (
    BaseSensorOperator,
    PokeReturnValue,
    poke_mode_only,
)

# snapshot: airflow3-suggested-update
BaseSensorOperator()
# snapshot: airflow3-suggested-update
PokeReturnValue()
# snapshot: airflow3-suggested-update
poke_mode_only()

```

```snapshot
error[AIR311]: `airflow.sensors.base.BaseSensorOperator` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:136:1
    |
136 | BaseSensorOperator()
    | ^^^^^^^^^^^^^^^^^^
help: `BaseSensorOperator` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
129 | from airflow.sensors.base import (
    -     BaseSensorOperator,
130 |     PokeReturnValue,
131 |     poke_mode_only,
132 | )
133 + from airflow.sdk import BaseSensorOperator
134 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.sensors.base.PokeReturnValue` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:138:1
    |
138 | PokeReturnValue()
    | ^^^^^^^^^^^^^^^
help: `PokeReturnValue` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
130 |     BaseSensorOperator,
    -     PokeReturnValue,
131 |     poke_mode_only,
132 | )
133 + from airflow.sdk import PokeReturnValue
134 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR311]: `airflow.sensors.base.poke_mode_only` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:140:1
    |
140 | poke_mode_only()
    | ^^^^^^^^^^^^^^
help: `poke_mode_only` has been moved to `airflow.sdk.bases.sensor` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
    |
131 |     PokeReturnValue,
    -     poke_mode_only,
132 | )
133 + from airflow.sdk.bases.sensor import poke_mode_only
134 |
    |
note: This is an unsafe fix and may change runtime behavior
```

## SDK DAG alias

A `DAG` imported from its old module under an alias has a safe import-and-reference replacement.

```py
from airflow.models.dag import DAG as DAGFromDag

# snapshot: airflow3-suggested-update
DAGFromDag()

```

```snapshot
error[AIR311]: `airflow.models.dag.DAG` is removed in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
 --> src/mdtest_snippet.py:4:1
  |
4 | DAGFromDag()
  | ^^^^^^^^^^
help: `DAG` has been moved to `airflow.sdk` since Airflow 3.0 (with apache-airflow-task-sdk>=1.0.0).
  |
1 | from airflow.models.dag import DAG as DAGFromDag
2 + from airflow.sdk import DAG
3 |
4 | # snapshot: airflow3-suggested-update
  - DAGFromDag()
5 + DAG()
  |
```

## Compatibility import

A fallback import for old and new Airflow versions is accepted.

```py
from __future__ import annotations

try:
    from airflow.sdk import Asset
except ModuleNotFoundError:
    from airflow.datasets import Dataset as Asset

Asset()

```
