# `airflow3-suggested-to-move-to-provider` (`AIR312`)

```toml
target-version = "py315"
lint.select = ["AIR312"]
```

## Provider suggestions

Core hooks and operators have suggested standard-provider imports.

```py
from __future__ import annotations

from airflow.hooks.filesystem import FSHook
from airflow.hooks.package_index import PackageIndexHook
from airflow.hooks.subprocess import SubprocessHook
from airflow.operators.bash import BashOperator
from airflow.operators.datetime import BranchDateTimeOperator
from airflow.operators.empty import EmptyOperator
from airflow.operators.latest_only import LatestOnlyOperator
from airflow.operators.trigger_dagrun import TriggerDagRunOperator

# snapshot: airflow3-suggested-to-move-to-provider
FSHook()
# snapshot: airflow3-suggested-to-move-to-provider
PackageIndexHook()
# snapshot: airflow3-suggested-to-move-to-provider
SubprocessHook()

# snapshot: airflow3-suggested-to-move-to-provider
BashOperator()
# snapshot: airflow3-suggested-to-move-to-provider
BranchDateTimeOperator()
# snapshot: airflow3-suggested-to-move-to-provider
TriggerDagRunOperator()
# snapshot: airflow3-suggested-to-move-to-provider
EmptyOperator()

# snapshot: airflow3-suggested-to-move-to-provider
LatestOnlyOperator()

```

```snapshot
error[AIR312]: `airflow.hooks.filesystem.FSHook` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:13:1
   |
13 | FSHook()
   | ^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `FSHook` from `airflow.providers.standard.hooks.filesystem` instead.
   |
2  |
   - from airflow.hooks.filesystem import FSHook
3  | from airflow.hooks.package_index import PackageIndexHook
--------------------------------------------------------------------------------
9  | from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.hooks.filesystem import FSHook
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.hooks.package_index.PackageIndexHook` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:15:1
   |
15 | PackageIndexHook()
   | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `PackageIndexHook` from `airflow.providers.standard.hooks.package_index` instead.
   |
3  | from airflow.hooks.filesystem import FSHook
   - from airflow.hooks.package_index import PackageIndexHook
4  | from airflow.hooks.subprocess import SubprocessHook
--------------------------------------------------------------------------------
9  | from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.hooks.package_index import PackageIndexHook
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.hooks.subprocess.SubprocessHook` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:17:1
   |
17 | SubprocessHook()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `SubprocessHook` from `airflow.providers.standard.hooks.subprocess` instead.
   |
4  | from airflow.hooks.package_index import PackageIndexHook
   - from airflow.hooks.subprocess import SubprocessHook
5  | from airflow.operators.bash import BashOperator
--------------------------------------------------------------------------------
9  | from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.hooks.subprocess import SubprocessHook
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.bash.BashOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:20:1
   |
20 | BashOperator()
   | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `BashOperator` from `airflow.providers.standard.operators.bash` instead.
   |
5  | from airflow.hooks.subprocess import SubprocessHook
   - from airflow.operators.bash import BashOperator
6  | from airflow.operators.datetime import BranchDateTimeOperator
7  | from airflow.operators.empty import EmptyOperator
8  | from airflow.operators.latest_only import LatestOnlyOperator
9  | from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.operators.bash import BashOperator
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.datetime.BranchDateTimeOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:22:1
   |
22 | BranchDateTimeOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `BranchDateTimeOperator` from `airflow.providers.standard.operators.datetime` instead.
   |
6  | from airflow.operators.bash import BashOperator
   - from airflow.operators.datetime import BranchDateTimeOperator
7  | from airflow.operators.empty import EmptyOperator
8  | from airflow.operators.latest_only import LatestOnlyOperator
9  | from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.operators.datetime import BranchDateTimeOperator
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.trigger_dagrun.TriggerDagRunOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:24:1
   |
24 | TriggerDagRunOperator()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `TriggerDagRunOperator` from `airflow.providers.standard.operators.trigger_dagrun` instead.
   |
9  | from airflow.operators.latest_only import LatestOnlyOperator
   - from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.operators.trigger_dagrun import TriggerDagRunOperator
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.empty.EmptyOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:26:1
   |
26 | EmptyOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `EmptyOperator` from `airflow.providers.standard.operators.empty` instead.
   |
7  | from airflow.operators.datetime import BranchDateTimeOperator
   - from airflow.operators.empty import EmptyOperator
8  | from airflow.operators.latest_only import LatestOnlyOperator
9  | from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.operators.empty import EmptyOperator
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.latest_only.LatestOnlyOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:29:1
   |
29 | LatestOnlyOperator()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `LatestOnlyOperator` from `airflow.providers.standard.operators.latest_only` instead.
   |
8  | from airflow.operators.empty import EmptyOperator
   - from airflow.operators.latest_only import LatestOnlyOperator
9  | from airflow.operators.trigger_dagrun import TriggerDagRunOperator
10 + from airflow.providers.standard.operators.latest_only import LatestOnlyOperator
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Python operators and Bash/date-time sensors have provider replacements.

```py
from airflow.operators.python import (
    BranchPythonOperator,
    PythonOperator,
    PythonVirtualenvOperator,
    ShortCircuitOperator,
)
from airflow.sensors.bash import BashSensor
from airflow.sensors.date_time import DateTimeSensor

# snapshot: airflow3-suggested-to-move-to-provider
BranchPythonOperator()
# snapshot: airflow3-suggested-to-move-to-provider
PythonOperator()
# snapshot: airflow3-suggested-to-move-to-provider
PythonVirtualenvOperator()
# snapshot: airflow3-suggested-to-move-to-provider
ShortCircuitOperator()

# snapshot: airflow3-suggested-to-move-to-provider
BashSensor()
# snapshot: airflow3-suggested-to-move-to-provider
DateTimeSensor()
```

```snapshot
error[AIR312]: `airflow.operators.python.BranchPythonOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:41:1
   |
41 | BranchPythonOperator()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `BranchPythonOperator` from `airflow.providers.standard.operators.python` instead.
   |
31 | from airflow.operators.python import (
   -     BranchPythonOperator,
32 |     PythonOperator,
--------------------------------------------------------------------------------
37 | from airflow.sensors.date_time import DateTimeSensor
38 + from airflow.providers.standard.operators.python import BranchPythonOperator
39 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.python.PythonOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:43:1
   |
43 | PythonOperator()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `PythonOperator` from `airflow.providers.standard.operators.python` instead.
   |
32 |     BranchPythonOperator,
   -     PythonOperator,
33 |     PythonVirtualenvOperator,
--------------------------------------------------------------------------------
37 | from airflow.sensors.date_time import DateTimeSensor
38 + from airflow.providers.standard.operators.python import PythonOperator
39 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.python.PythonVirtualenvOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:45:1
   |
45 | PythonVirtualenvOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `PythonVirtualenvOperator` from `airflow.providers.standard.operators.python` instead.
   |
33 |     PythonOperator,
   -     PythonVirtualenvOperator,
34 |     ShortCircuitOperator,
35 | )
36 | from airflow.sensors.bash import BashSensor
37 | from airflow.sensors.date_time import DateTimeSensor
38 + from airflow.providers.standard.operators.python import PythonVirtualenvOperator
39 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.operators.python.ShortCircuitOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:47:1
   |
47 | ShortCircuitOperator()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `ShortCircuitOperator` from `airflow.providers.standard.operators.python` instead.
   |
34 |     PythonVirtualenvOperator,
   -     ShortCircuitOperator,
35 | )
36 | from airflow.sensors.bash import BashSensor
37 | from airflow.sensors.date_time import DateTimeSensor
38 + from airflow.providers.standard.operators.python import ShortCircuitOperator
39 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.bash.BashSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:50:1
   |
50 | BashSensor()
   | ^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `BashSensor` from `airflow.providers.standard.sensor.bash` instead.
   |
36 | )
   - from airflow.sensors.bash import BashSensor
37 | from airflow.sensors.date_time import DateTimeSensor
38 + from airflow.providers.standard.sensor.bash import BashSensor
39 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.date_time.DateTimeSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:52:1
   |
52 | DateTimeSensor()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `DateTimeSensor` from `airflow.providers.standard.sensors.date_time` instead.
   |
37 | from airflow.sensors.bash import BashSensor
   - from airflow.sensors.date_time import DateTimeSensor
38 + from airflow.providers.standard.sensors.date_time import DateTimeSensor
39 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Additional sensors are recognized, and the earlier Python operator bindings remain checked.

```py
from airflow.sensors.date_time import DateTimeSensorAsync
from airflow.sensors.external_task import (
    ExternalTaskMarker,
    ExternalTaskSensor,
)
from airflow.sensors.filesystem import FileSensor
from airflow.sensors.python import PythonSensor

# error: [airflow3-suggested-to-move-to-provider] "`airflow.operators.python.BranchPythonOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version."
BranchPythonOperator()
# error: [airflow3-suggested-to-move-to-provider] "`airflow.operators.python.PythonOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version."
PythonOperator()
# error: [airflow3-suggested-to-move-to-provider] "`airflow.operators.python.PythonVirtualenvOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version."
PythonVirtualenvOperator()
# error: [airflow3-suggested-to-move-to-provider] "`airflow.operators.python.ShortCircuitOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version."
ShortCircuitOperator()
# snapshot: airflow3-suggested-to-move-to-provider
DateTimeSensorAsync()
# snapshot: airflow3-suggested-to-move-to-provider
ExternalTaskMarker()
# snapshot: airflow3-suggested-to-move-to-provider
ExternalTaskSensor()
# snapshot: airflow3-suggested-to-move-to-provider
FileSensor()
# snapshot: airflow3-suggested-to-move-to-provider
PythonSensor()

```

```snapshot
error[AIR312]: `airflow.sensors.date_time.DateTimeSensorAsync` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:70:1
   |
70 | DateTimeSensorAsync()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `DateTimeSensorAsync` from `airflow.providers.standard.sensors.date_time` instead.
   |
52 | DateTimeSensor()
   - from airflow.sensors.date_time import DateTimeSensorAsync
53 | from airflow.sensors.external_task import (
--------------------------------------------------------------------------------
58 | from airflow.sensors.python import PythonSensor
59 + from airflow.providers.standard.sensors.date_time import DateTimeSensorAsync
60 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.external_task.ExternalTaskMarker` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:72:1
   |
72 | ExternalTaskMarker()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `ExternalTaskMarker` from `airflow.providers.standard.sensors.external_task` instead.
   |
54 | from airflow.sensors.external_task import (
   -     ExternalTaskMarker,
55 |     ExternalTaskSensor,
56 | )
57 | from airflow.sensors.filesystem import FileSensor
58 | from airflow.sensors.python import PythonSensor
59 + from airflow.providers.standard.sensors.external_task import ExternalTaskMarker
60 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.external_task.ExternalTaskSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:74:1
   |
74 | ExternalTaskSensor()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `ExternalTaskSensor` from `airflow.providers.standard.sensors.external_task` instead.
   |
55 |     ExternalTaskMarker,
   -     ExternalTaskSensor,
56 | )
57 | from airflow.sensors.filesystem import FileSensor
58 | from airflow.sensors.python import PythonSensor
59 + from airflow.providers.standard.sensors.external_task import ExternalTaskSensor
60 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.filesystem.FileSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:76:1
   |
76 | FileSensor()
   | ^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `FileSensor` from `airflow.providers.standard.sensors.filesystem` instead.
   |
57 | )
   - from airflow.sensors.filesystem import FileSensor
58 | from airflow.sensors.python import PythonSensor
59 + from airflow.providers.standard.sensors.filesystem import FileSensor
60 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.python.PythonSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:78:1
   |
78 | PythonSensor()
   | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `PythonSensor` from `airflow.providers.standard.sensors.python` instead.
   |
58 | from airflow.sensors.filesystem import FileSensor
   - from airflow.sensors.python import PythonSensor
59 + from airflow.providers.standard.sensors.python import PythonSensor
60 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Time sensors have individual replacements.

```py
from airflow.sensors.time_sensor import (
    TimeSensor,
    TimeSensorAsync,
)

# snapshot: airflow3-suggested-to-move-to-provider
TimeSensor()
# snapshot: airflow3-suggested-to-move-to-provider
TimeSensorAsync()

```

```snapshot
error[AIR312]: `airflow.sensors.time_sensor.TimeSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:86:1
   |
86 | TimeSensor()
   | ^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `TimeSensor` from `airflow.providers.standard.sensors.time` instead.
   |
80 | from airflow.sensors.time_sensor import (
   -     TimeSensor,
81 |     TimeSensorAsync,
82 | )
83 + from airflow.providers.standard.sensors.time import TimeSensor
84 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.time_sensor.TimeSensorAsync` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
  --> src/mdtest_snippet.py:88:1
   |
88 | TimeSensorAsync()
   | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `TimeSensorAsync` from `airflow.providers.standard.sensors.time` instead.
   |
81 |     TimeSensor,
   -     TimeSensorAsync,
82 | )
83 + from airflow.providers.standard.sensors.time import TimeSensorAsync
84 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Time-delta and weekday sensors, along with external-task, file, and temporal triggers, are mapped too.

```py
from airflow.sensors.time_delta import (
    TimeDeltaSensor,
    TimeDeltaSensorAsync,
)
from airflow.sensors.weekday import DayOfWeekSensor
from airflow.triggers.external_task import (
    DagStateTrigger,
    WorkflowTrigger,
)
from airflow.triggers.file import FileTrigger
from airflow.triggers.temporal import (
    DateTimeTrigger,
    TimeDeltaTrigger,
)

# snapshot: airflow3-suggested-to-move-to-provider
TimeDeltaSensor()
# snapshot: airflow3-suggested-to-move-to-provider
TimeDeltaSensorAsync()
# snapshot: airflow3-suggested-to-move-to-provider
DayOfWeekSensor()
# snapshot: airflow3-suggested-to-move-to-provider
DagStateTrigger()
# snapshot: airflow3-suggested-to-move-to-provider
WorkflowTrigger()
# snapshot: airflow3-suggested-to-move-to-provider
FileTrigger()
# snapshot: airflow3-suggested-to-move-to-provider
DateTimeTrigger()
# snapshot: airflow3-suggested-to-move-to-provider
TimeDeltaTrigger()

```

```snapshot
error[AIR312]: `airflow.sensors.time_delta.TimeDeltaSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:106:1
    |
106 | TimeDeltaSensor()
    | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `TimeDeltaSensor` from `airflow.providers.standard.sensors.time_delta` instead.
    |
90  | from airflow.sensors.time_delta import (
    -     TimeDeltaSensor,
91  |     TimeDeltaSensorAsync,
--------------------------------------------------------------------------------
102 | )
103 + from airflow.providers.standard.sensors.time_delta import TimeDeltaSensor
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.time_delta.TimeDeltaSensorAsync` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:108:1
    |
108 | TimeDeltaSensorAsync()
    | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `TimeDeltaSensorAsync` from `airflow.providers.standard.sensors.time_delta` instead.
    |
91  |     TimeDeltaSensor,
    -     TimeDeltaSensorAsync,
92  | )
--------------------------------------------------------------------------------
102 | )
103 + from airflow.providers.standard.sensors.time_delta import TimeDeltaSensorAsync
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.sensors.weekday.DayOfWeekSensor` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:110:1
    |
110 | DayOfWeekSensor()
    | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `DayOfWeekSensor` from `airflow.providers.standard.sensors.weekday` instead.
    |
93  | )
    - from airflow.sensors.weekday import DayOfWeekSensor
94  | from airflow.triggers.external_task import (
--------------------------------------------------------------------------------
102 | )
103 + from airflow.providers.standard.sensors.weekday import DayOfWeekSensor
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.triggers.external_task.DagStateTrigger` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:112:1
    |
112 | DagStateTrigger()
    | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `DagStateTrigger` from `airflow.providers.standard.triggers.external_task` instead.
    |
95  | from airflow.triggers.external_task import (
    -     DagStateTrigger,
96  |     WorkflowTrigger,
--------------------------------------------------------------------------------
102 | )
103 + from airflow.providers.standard.triggers.external_task import DagStateTrigger
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.triggers.external_task.WorkflowTrigger` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:114:1
    |
114 | WorkflowTrigger()
    | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `WorkflowTrigger` from `airflow.providers.standard.triggers.external_task` instead.
    |
96  |     DagStateTrigger,
    -     WorkflowTrigger,
97  | )
--------------------------------------------------------------------------------
102 | )
103 + from airflow.providers.standard.triggers.external_task import WorkflowTrigger
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.triggers.file.FileTrigger` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:116:1
    |
116 | FileTrigger()
    | ^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `FileTrigger` from `airflow.providers.standard.triggers.file` instead.
    |
98  | )
    - from airflow.triggers.file import FileTrigger
99  | from airflow.triggers.temporal import (
100 |     DateTimeTrigger,
101 |     TimeDeltaTrigger,
102 | )
103 + from airflow.providers.standard.triggers.file import FileTrigger
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.triggers.temporal.DateTimeTrigger` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:118:1
    |
118 | DateTimeTrigger()
    | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `DateTimeTrigger` from `airflow.providers.standard.triggers.temporal` instead.
    |
100 | from airflow.triggers.temporal import (
    -     DateTimeTrigger,
101 |     TimeDeltaTrigger,
102 | )
103 + from airflow.providers.standard.triggers.temporal import DateTimeTrigger
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR312]: `airflow.triggers.temporal.TimeDeltaTrigger` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
   --> src/mdtest_snippet.py:120:1
    |
120 | TimeDeltaTrigger()
    | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `TimeDeltaTrigger` from `airflow.providers.standard.triggers.temporal` instead.
    |
101 |     DateTimeTrigger,
    -     TimeDeltaTrigger,
102 | )
103 + from airflow.providers.standard.triggers.temporal import TimeDeltaTrigger
104 |
    |
note: This is an unsafe fix and may change runtime behavior
```

## Weekday operator

The weekday operator is deprecated in favor of its Standard provider import; the suggested import
change is unsafe.

```py
from airflow.operators.weekday import BranchDayOfWeekOperator

# snapshot: airflow3-suggested-to-move-to-provider
BranchDayOfWeekOperator()

```

```snapshot
error[AIR312]: `airflow.operators.weekday.BranchDayOfWeekOperator` is deprecated and moved into `standard` provider in Airflow 3.0; It still works in Airflow 3.0 but is expected to be removed in a future version.
 --> src/mdtest_snippet.py:4:1
  |
4 | BranchDayOfWeekOperator()
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `BranchDayOfWeekOperator` from `airflow.providers.standard.operators.weekday` instead.
  |
  - from airflow.operators.weekday import BranchDayOfWeekOperator
1 + from airflow.providers.standard.operators.weekday import BranchDayOfWeekOperator
2 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Compatibility import

A fallback import that supports both the provider and the old location is accepted.

```py
from __future__ import annotations

try:
    from airflow.providers.standard.triggers.file import FileTrigger
except ModuleNotFoundError:
    from airflow.triggers.file import FileTrigger

FileTrigger()

```
