# `airflow3-dag-dynamic-value` (`AIR304`)

```toml
preview = true
target-version = "py315"
lint.select = ["AIR304"]
```

## DAG arguments

Runtime-varying values in DAG arguments create new DAG versions each time the file is parsed.

```py
import random
import time
import uuid
from datetime import date, datetime, timedelta
import pendulum
from airflow import DAG, dag
from airflow.decorators import task
from airflow.operators.bash import BashOperator
from airflow.providers.standard.sensors.python import PythonSensor
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="a", start_date=datetime.now())
```

```snapshot
error[AIR304]: `datetime.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:11:28
   |
11 | DAG(dag_id="a", start_date=datetime.now())
   |                            ^^^^^^^^^^^^^^
```

```py
# error: 28 [airflow3-dag-dynamic-value]
DAG(dag_id="b", start_date=datetime.now() - timedelta(days=1))
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="c", default_args={"start_date": datetime.now()})
```

```snapshot
error[AIR304]: `datetime.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:15:45
   |
15 | DAG(dag_id="c", default_args={"start_date": datetime.now()})
   |                                             ^^^^^^^^^^^^^^
```

```py
# error: 28 [airflow3-dag-dynamic-value]
DAG(dag_id="d", start_date=datetime.utcnow())
# error: 28 [airflow3-dag-dynamic-value]
DAG(dag_id="e", start_date=datetime.today())
# error: 28 [airflow3-dag-dynamic-value] "`date.today()` produces a value that changes at runtime"
DAG(dag_id="f", start_date=date.today())
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="g", tags=[f"v{random.randint(1, 9)}"])
```

```snapshot
error[AIR304]: `random.randint()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:23:27
   |
23 | DAG(dag_id="g", tags=[f"v{random.randint(1, 9)}"])
   |                           ^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 28 [airflow3-dag-dynamic-value]
DAG(dag_id="h", start_date=pendulum.now())
# error: 28 [airflow3-dag-dynamic-value] "`pendulum.yesterday()` produces a value that changes at runtime"
DAG(dag_id="i", start_date=pendulum.yesterday())
# error: 28 [airflow3-dag-dynamic-value] "`pendulum.tomorrow()` produces a value that changes at runtime"
DAG(dag_id="j", start_date=pendulum.tomorrow())
# error: 28 [airflow3-dag-dynamic-value] "`pendulum.today()` produces a value that changes at runtime"
DAG(dag_id="k", start_date=pendulum.today())
# error: 31 [airflow3-dag-dynamic-value] "`uuid.uuid4()` produces a value that changes at runtime"
DAG(dag_id="l", owner=f"team-{uuid.uuid4()}")
# error: 41 [airflow3-dag-dynamic-value] "`time.time()` produces a value that changes at runtime"
DAG(dag_id="m", description=f"built at {time.time()}")
```

## Nested expressions

Ruff finds runtime-varying calls inside wrappers, method chains, conditionals, boolean operations, and assignment expressions.

```py
import time
from datetime import datetime
from airflow import DAG
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="n", start_date=str(datetime.now()))
```

```snapshot
error[AIR304]: `datetime.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
 --> src/mdtest_snippet.py:5:32
  |
5 | DAG(dag_id="n", start_date=str(datetime.now()))
  |                                ^^^^^^^^^^^^^^
```

```py
# error: 32 [airflow3-dag-dynamic-value]
DAG(dag_id="o", start_date=int(time.time()))
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="p", start_date=datetime.now().isoformat())
```

```snapshot
error[AIR304]: `datetime.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
 --> src/mdtest_snippet.py:9:28
  |
9 | DAG(dag_id="p", start_date=datetime.now().isoformat())
  |                            ^^^^^^^^^^^^^^
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="q", start_date=datetime.now() if True else None)
```

```snapshot
error[AIR304]: `datetime.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:11:28
   |
11 | DAG(dag_id="q", start_date=datetime.now() if True else None)
   |                            ^^^^^^^^^^^^^^
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="r", start_date=None or datetime.now())
```

```snapshot
error[AIR304]: `datetime.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:13:36
   |
13 | DAG(dag_id="r", start_date=None or datetime.now())
   |                                    ^^^^^^^^^^^^^^
```

```py
# snapshot: airflow3-dag-dynamic-value
DAG(dag_id="s", start_date=(x := datetime.now()))
```

```snapshot
error[AIR304]: `datetime.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:15:34
   |
15 | DAG(dag_id="s", start_date=(x := datetime.now()))
   |                                  ^^^^^^^^^^^^^^
```

## Decorators and operators

DAG and task decorators, operators, and sensors are checked as well.

```py
from datetime import datetime
import pendulum
from airflow import dag
from airflow.decorators import task
from airflow.operators.bash import BashOperator
from airflow.providers.standard.sensors.python import PythonSensor
```

```py
# snapshot: airflow3-dag-dynamic-value
@dag(start_date=pendulum.now())
def my_dag():
    pass
```

```snapshot
error[AIR304]: `pendulum.now()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
 --> src/mdtest_snippet.py:8:17
  |
8 | @dag(start_date=pendulum.now())
  |                 ^^^^^^^^^^^^^^
```

```py
# snapshot: airflow3-dag-dynamic-value
BashOperator(task_id="t", bash_command="echo hi", start_date=datetime.today())
```

```snapshot
error[AIR304]: `datetime.today()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:12:62
   |
12 | BashOperator(task_id="t", bash_command="echo hi", start_date=datetime.today())
   |                                                              ^^^^^^^^^^^^^^^^
```

```py
# error: 38 [airflow3-dag-dynamic-value]
PythonSensor(task_id="s", start_date=datetime.now())
```

```py
# snapshot: airflow3-dag-dynamic-value
@task(start_date=datetime.utcnow())
def my_task():
    pass
```

```snapshot
error[AIR304]: `datetime.utcnow()` produces a value that changes at runtime; using it in a Dag or task argument causes infinite Dag version creation
  --> src/mdtest_snippet.py:16:18
   |
16 | @task(start_date=datetime.utcnow())
   |                  ^^^^^^^^^^^^^^^^^
```

## Accepted values

Static values and callbacks that defer the runtime call are accepted.

```py
from datetime import datetime, timedelta
import pendulum
from airflow import DAG
from airflow.decorators import task
from airflow.operators.bash import BashOperator

DAG(dag_id="ok_a", start_date=datetime(2024, 1, 1))
DAG(dag_id="ok_b", start_date=pendulum.datetime(2024, 1, 1))
DAG(dag_id="ok_c", schedule=timedelta(hours=1))
DAG(dag_id="ok_d", default_args={"retries": 3})
BashOperator(task_id="t_ok", bash_command="echo hello")


@task(retries=3)
def my_static_task():
    pass
```

Calls to unrelated functions are outside this rule.

```py
def not_airflow(start_date):
    pass


not_airflow(start_date=datetime.now())
DAG(dag_id="ok_e", on_failure_callback=lambda ctx: datetime.now())
```
