# `airflow-dag-no-schedule-argument` (`AIR002`)

```toml
target-version = "py315"
lint.select = ["AIR002"]
```

## Schedules

A `DAG` construction without an explicit schedule is reported. `schedule`, `schedule_interval`, and
`timetable` are accepted.

```py
from airflow import DAG, dag
from airflow.timetables.simple import NullTimetable

# snapshot: airflow-dag-no-schedule-argument
DAG(dag_id="class_default_schedule")

DAG(dag_id="class_schedule", schedule="@hourly")

DAG(dag_id="class_schedule_interval", schedule_interval="@hourly")

DAG(dag_id="class_timetable", timetable=NullTimetable())
```

```snapshot
error[AIR002]: `DAG` or `@dag` should have an explicit `schedule` argument
 --> src/mdtest_snippet.py:5:1
  |
5 | DAG(dag_id="class_default_schedule")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The `@dag` decorator follows the same rule.

```py
# snapshot: airflow-dag-no-schedule-argument
@dag()
def decorator_default_schedule():
    pass

@dag(schedule="0 * * * *")
def decorator_schedule():
    pass

@dag(schedule_interval="0 * * * *")
def decorator_schedule_interval():
    pass

@dag(timetable=NullTimetable())
def decorator_timetable():
    pass

```

```snapshot
error[AIR002]: `DAG` or `@dag` should have an explicit `schedule` argument
  --> src/mdtest_snippet.py:13:2
   |
13 | @dag()
   |  ^^^^^
```
