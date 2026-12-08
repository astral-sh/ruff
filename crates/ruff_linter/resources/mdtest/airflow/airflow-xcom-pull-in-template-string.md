# `airflow-xcom-pull-in-template-string` (`AIR201`)

```toml
preview = true
target-version = "py315"
lint.select = ["AIR201"]
```

## Template syntax

A template consisting only of `xcom_pull` can be replaced with the referenced task’s `.output` attribute.

```py
from airflow.decorators import task
from airflow.operators.bash import BashOperator
from airflow.operators.python import PythonOperator
from airflow.providers.http.operators.http import HttpOperator
from airflow.sensors.external_task import ExternalTaskSensor


def my_callable():
    pass


task_1 = PythonOperator(task_id="task_1", python_callable=my_callable)
```

```py
task_2 = BashOperator(
    task_id="task_2",
    bash_command="{{ ti.xcom_pull(task_ids='task_1') }}",  # snapshot: airflow-xcom-pull-in-template-string
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "task_1" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:15:18
   |
15 |     bash_command="{{ ti.xcom_pull(task_ids='task_1') }}",  # snapshot: airflow-xcom-pull-in-template-string
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `task_1.output`
   |
14 |     task_id="task_2",
   -     bash_command="{{ ti.xcom_pull(task_ids='task_1') }}",  # snapshot: airflow-xcom-pull-in-template-string
15 +     bash_command=task_1.output,  # snapshot: airflow-xcom-pull-in-template-string
16 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

Both `ti` and `task_instance` receivers are recognized, along with positional and keyword task IDs.

```py
task_3 = BashOperator(
    task_id="task_3",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ task_instance.xcom_pull(task_ids='task_1') }}",
)
task_4 = BashOperator(
    task_id="task_4",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ ti.xcom_pull('task_1') }}",
)
task_5 = BashOperator(
    task_id="task_5",
    # snapshot: airflow-xcom-pull-in-template-string
    bash_command='{{ ti.xcom_pull(task_ids="task_1") }}',
)
task_6 = BashOperator(
    task_id="task_6",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ti.xcom_pull(task_ids='task_1')}}",
)
task_7 = BashOperator(
    task_id="task_7",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ ti.xcom_pull(task_id='task_1') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "task_1" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:30:18
   |
30 |     bash_command='{{ ti.xcom_pull(task_ids="task_1") }}',
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `task_1.output`
   |
29 |     # snapshot: airflow-xcom-pull-in-template-string
   -     bash_command='{{ ti.xcom_pull(task_ids="task_1") }}',
30 +     bash_command=task_1.output,
31 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

Operator and sensor arguments use the same replacement.

```py
task_8 = ExternalTaskSensor(
    task_id="task_8",
    # snapshot: airflow-xcom-pull-in-template-string
    external_task_id="{{ ti.xcom_pull(task_ids='task_1') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "task_1" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:45:22
   |
45 |     external_task_id="{{ ti.xcom_pull(task_ids='task_1') }}",
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `task_1.output`
   |
44 |     # snapshot: airflow-xcom-pull-in-template-string
   -     external_task_id="{{ ti.xcom_pull(task_ids='task_1') }}",
45 +     external_task_id=task_1.output,
46 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
task_9 = HttpOperator(
    task_id="task_9",
    # snapshot: airflow-xcom-pull-in-template-string
    endpoint="{{ ti.xcom_pull(task_ids='task_1') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "task_1" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:50:14
   |
50 |     endpoint="{{ ti.xcom_pull(task_ids='task_1') }}",
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `task_1.output`
   |
49 |     # snapshot: airflow-xcom-pull-in-template-string
   -     endpoint="{{ ti.xcom_pull(task_ids='task_1') }}",
50 +     endpoint=task_1.output,
51 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

A single-element list or tuple and the default `return_value` key are supported.

```py
task_18 = BashOperator(
    task_id="task_18",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ ti.xcom_pull(task_ids=['task_1']) }}",
)
task_19 = BashOperator(
    task_id="task_19",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ ti.xcom_pull(task_ids=('task_1',)) }}",
)
task_20 = BashOperator(
    task_id="task_20",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ ti.xcom_pull(task_ids='task_1', key='return_value') }}",
)
task_21 = BashOperator(
    task_id="task_21",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ ti.xcom_pull(task_ids=['task_1'], key='return_value') }}",
)
task_22 = BashOperator(
    task_id="task_22",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command='{{ task_instance.xcom_pull(task_ids=["task_1"], key="return_value") }}',
)
task_25 = BashOperator(
    task_id="task_25",
    # error: 18 [airflow-xcom-pull-in-template-string]
    bash_command="{{ ti.xcom_pull(key='return_value', task_ids='task_1') }}",
)
```

A decorated task function can supply the referenced binding.

```py
@task
def extract_data():
    return {"key": "value"}
```

```py
task_16 = BashOperator(
    task_id="task_16",
    # snapshot: airflow-xcom-pull-in-template-string
    bash_command="{{ ti.xcom_pull(task_ids='extract_data') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "extract_data" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:88:18
   |
88 |     bash_command="{{ ti.xcom_pull(task_ids='extract_data') }}",
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `extract_data.output`
   |
87 |     # snapshot: airflow-xcom-pull-in-template-string
   -     bash_command="{{ ti.xcom_pull(task_ids='extract_data') }}",
88 +     bash_command=extract_data.output,
89 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Visible task bindings

The fix is offered only when the extracted task ID resolves to a visible non-builtin binding.

```py
from airflow.operators.bash import BashOperator
from airflow.operators.python import PythonOperator


def my_callable():
    pass
```

```py
task_17 = BashOperator(
    task_id="task_17",
    # snapshot: airflow-xcom-pull-in-template-string
    bash_command="{{ ti.xcom_pull(task_ids='unknown_task') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "unknown_task" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:10:18
   |
10 |     bash_command="{{ ti.xcom_pull(task_ids='unknown_task') }}",
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `unknown_task.output`
```

```py
task_26 = PythonOperator(
    task_id="task_26",
    # snapshot: airflow-xcom-pull-in-template-string
    op_args="{{ ti.xcom_pull(task_ids='len') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "len" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:15:13
   |
15 |     op_args="{{ ti.xcom_pull(task_ids='len') }}",
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `len.output`
```

An earlier builtin load does not turn that builtin into a task binding ([#26510](https://github.com/astral-sh/ruff/pull/26510)).

```py
print(max)
```

```py
task_27 = PythonOperator(
    task_id="task_27",
    # snapshot: airflow-xcom-pull-in-template-string
    op_args="{{ ti.xcom_pull(task_ids='max') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "max" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:21:13
   |
21 |     op_args="{{ ti.xcom_pull(task_ids='max') }}",
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `max.output`
```

A variable that shadows a builtin can be fixed.

```py
len = PythonOperator(task_id="len", python_callable=my_callable)
```

```py
task_28 = PythonOperator(
    task_id="task_28",
    # snapshot: airflow-xcom-pull-in-template-string
    op_args="{{ ti.xcom_pull(task_ids='len') }}",
)
```

```snapshot
error[AIR201]: Use the `.output` attribute on the task object for "len" instead of `xcom_pull` in a template string
  --> src/mdtest_snippet.py:27:13
   |
27 |     op_args="{{ ti.xcom_pull(task_ids='len') }}",
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `len.output`
   |
26 |     # snapshot: airflow-xcom-pull-in-template-string
   -     op_args="{{ ti.xcom_pull(task_ids='len') }}",
27 +     op_args=len.output,
28 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Accepted templates

Templates with surrounding content or a non-default key are accepted.

```py
from airflow.operators.bash import BashOperator
from airflow.operators.python import PythonOperator


def my_callable():
    pass


task_1 = PythonOperator(task_id="task_1", python_callable=my_callable)
task_10 = BashOperator(
    task_id="task_10",
    bash_command="echo {{ ti.xcom_pull(task_ids='task_1') }}",
)
task_11 = BashOperator(
    task_id="task_11",
    bash_command="{{ ti.xcom_pull(task_ids='task_1', key='my_key') }}",
)
```

An existing `.output` expression, a regular string, and a non-string argument need no change.

```py
task_12 = BashOperator(
    task_id="task_12",
    bash_command=task_1.output,
)
task_13 = BashOperator(
    task_id="task_13",
    bash_command="echo hello",
)
task_14 = BashOperator(
    task_id="task_14",
    bash_command=42,
)
```

Multiple task IDs and non-default keys are also accepted.

```py
task_15 = BashOperator(
    task_id="task_15",
    bash_command="{{ ti.xcom_pull(task_ids=['task_1', 'task_2']) }}",
)
task_23 = BashOperator(
    task_id="task_23",
    bash_command="{{ ti.xcom_pull(task_ids=['task_1'], key='custom_key') }}",
)
task_24 = BashOperator(
    task_id="task_24",
    bash_command="{{ ti.xcom_pull(task_ids='task_1', key='custom_key') }}",
)
```

A DAG constructor is not an operator or sensor.

```py
from airflow import DAG

dag = DAG(
    dag_id="my_dag",
    schedule=None,
    description="{{ ti.xcom_pull(task_ids='task_1') }}",
)
```
