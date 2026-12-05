# `airflow-variable-name-task-id-mismatch` (`AIR001`)

```toml
target-version = "py315"
lint.select = ["AIR001"]
```

## Task assignments

An operator assignment is reported when the variable name differs from its `task_id`.

```py
from airflow.operators import PythonOperator
from airflow.providers.airbyte.operators.airbyte import AirbyteTriggerSyncOperator
from airflow.providers.amazon.aws.operators.appflow import AppflowFlowRunOperator

def my_callable():
    pass

my_task = PythonOperator(task_id="my_task", callable=my_callable)
# snapshot: airflow-variable-name-task-id-mismatch
incorrect_name = PythonOperator(task_id="my_task")
```

```snapshot
error[AIR001]: Task variable name should match the `task_id`: "my_task"
  --> src/mdtest_snippet.py:10:1
   |
10 | incorrect_name = PythonOperator(task_id="my_task")
   | ^^^^^^^^^^^^^^
```

The same check applies to provider operators.

```py
my_task = AirbyteTriggerSyncOperator(task_id="my_task", callable=my_callable)
# error: [airflow-variable-name-task-id-mismatch] "Task variable name should match the `task_id`"
incorrect_name = AirbyteTriggerSyncOperator(task_id="my_task")

my_task = AppflowFlowRunOperator(task_id="my_task", callable=my_callable)
# error: [airflow-variable-name-task-id-mismatch] "Task variable name should match the `task_id`"
incorrect_name = AppflowFlowRunOperator(task_id="my_task")
```

An unrelated object imported from the Airflow root is not treated as an operator.

```py
from airflow import MyOperator

incorrect_name = MyOperator(task_id="my_task")

```
