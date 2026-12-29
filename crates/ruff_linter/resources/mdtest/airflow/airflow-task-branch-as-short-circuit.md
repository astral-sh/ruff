# `airflow-task-branch-as-short-circuit` (`AIR004`)

```toml
preview = true
target-version = "py315"
lint.select = ["AIR004"]
```

## Branch decorators

A branch function with multiple returns and exactly one nonempty destination can use `@task.short_circuit` instead.

```py
from airflow.decorators import task
from airflow.operators.python import BranchPythonOperator, ShortCircuitOperator
from airflow.providers.standard.operators.python import (
    BranchPythonOperator as ProviderBranchPythonOperator,
)

condition1 = True
condition2 = True
condition3 = True
```

```py
# snapshot: airflow-task-branch-as-short-circuit
@task.branch
def two_returns_one_non_empty():
    if condition1:
        return ["my_downstream_task"]
    return []
```

```snapshot
error[AIR004]: `@task.branch` can be replaced with `@task.short_circuit`
  --> src/mdtest_snippet.py:11:1
   |
11 | / @task.branch
12 | | def two_returns_one_non_empty():
13 | |     if condition1:
14 | |         return ["my_downstream_task"]
15 | |     return []
   | |_____________^
```

```py
# error: 1 [airflow-task-branch-as-short-circuit]
@task.branch
def three_returns_one_non_empty():
    if condition1:
        return []
    if condition2:
        return ["another_downstream_task"]
    return []


# error: 1 [airflow-task-branch-as-short-circuit]
@task.branch
def nested_returns_one_non_empty():
    if condition1:
        if condition2:
            return []
        return ["downstream_task"]
    return []
```

```py
# snapshot: airflow-task-branch-as-short-circuit
@task.branch()
def with_parens():
    if condition1:
        return ["downstream_task"]
    return []
```

```snapshot
error[AIR004]: `@task.branch` can be replaced with `@task.short_circuit`
  --> src/mdtest_snippet.py:35:1
   |
35 | / @task.branch()
36 | | def with_parens():
37 | |     if condition1:
38 | |         return ["downstream_task"]
39 | |     return []
   | |_____________^
```

```py
# error: 1 [airflow-task-branch-as-short-circuit]
@task.branch
def bare_return_and_list():
    if condition1:
        return ["downstream_task"]
    return


# error: 1 [airflow-task-branch-as-short-circuit]
@task.branch
def none_return_and_list():
    if condition1:
        return ["downstream_task"]
    return None
```

Multiple nonempty returns, entirely empty returns, and a single return are accepted.

```py
@task.branch
def two_non_empty_returns():
    if condition1:
        return ["task_a"]
    if condition2:
        return ["task_b"]
    return []


@task.branch
def all_empty_returns():
    if condition1:
        return []
    if condition2:
        return []
    return []


@task.branch
def single_return():
    return ["downstream_task"]
```

Undecorated functions and functions already using `short_circuit` are accepted.

```py
def not_decorated():
    if condition1:
        return ["downstream_task"]
    return []


@task.short_circuit
def already_short_circuit():
    if condition1:
        return True
    return False
```

## Branch operators

The same analysis applies to a callable passed to a branch operator.

```py
from airflow.operators.python import BranchPythonOperator, ShortCircuitOperator
from airflow.providers.standard.operators.python import (
    BranchPythonOperator as ProviderBranchPythonOperator,
)

condition1 = True
condition2 = True


def operator_short_circuit_candidate():
    if condition1:
        return ["downstream_task"]
    return []
```

```py
# snapshot: airflow-task-branch-as-short-circuit
BranchPythonOperator(task_id="task", python_callable=operator_short_circuit_candidate)
```

```snapshot
error[AIR004]: `BranchPythonOperator` can be replaced with `ShortCircuitOperator`
  --> src/mdtest_snippet.py:15:1
   |
15 | BranchPythonOperator(task_id="task", python_callable=operator_short_circuit_candidate)
   | ^^^^^^^^^^^^^^^^^^^^
```

```py
def provider_short_circuit_candidate():
    if condition1:
        return ["downstream_task"]
    return []
```

```py
# snapshot: airflow-task-branch-as-short-circuit
ProviderBranchPythonOperator(
    task_id="task", python_callable=provider_short_circuit_candidate
)
```

```snapshot
error[AIR004]: `BranchPythonOperator` can be replaced with `ShortCircuitOperator`
  --> src/mdtest_snippet.py:21:1
   |
21 | ProviderBranchPythonOperator(
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Callables with multiple destinations, a single return, or no inspectable function body are accepted.

```py
def operator_two_non_empty():
    if condition1:
        return ["task_a"]
    if condition2:
        return ["task_b"]
    return []


BranchPythonOperator(task_id="task", python_callable=operator_two_non_empty)


def operator_single_return():
    return ["downstream_task"]


BranchPythonOperator(task_id="task", python_callable=operator_single_return)
ShortCircuitOperator(task_id="task", python_callable=operator_short_circuit_candidate)
BranchPythonOperator(task_id="task", python_callable=lambda: ["downstream_task"])
BranchPythonOperator(task_id="task")
```

## SDK decorators

The SDK task decorator is recognized too.

```py
from airflow.sdk import task

condition1 = True
condition2 = True


# error: 1 [airflow-task-branch-as-short-circuit]
@task.branch
def sdk_two_returns_one_non_empty():
    if condition1:
        return ["my_downstream_task"]
    return []


@task.branch
def sdk_two_non_empty_returns():
    if condition1:
        return ["task_a"]
    if condition2:
        return ["task_b"]
    return []
```
