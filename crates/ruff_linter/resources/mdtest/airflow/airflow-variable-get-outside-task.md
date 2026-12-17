# `airflow-variable-get-outside-task` (`AIR003`)

```toml
preview = true
target-version = "py315"
lint.select = ["AIR003"]
```

## DAG files

Ruff reports `Variable.get` outside task execution contexts in a DAG file, including operator arguments and ordinary helper functions.

```py
from airflow import DAG
from airflow.models import Variable
from airflow.sdk import Variable as SdkVariable
from airflow.decorators import task
from airflow.operators.bash import BashOperator
from airflow.models.baseoperator import BaseOperator
```

```py
# snapshot: airflow-variable-get-outside-task
foo = Variable.get("foo")
```

```snapshot
error[AIR003]: `Variable.get()` outside of a task
 --> src/mdtest_snippet.py:8:7
  |
8 | foo = Variable.get("foo")
  |       ^^^^^^^^^^^^^^^^^^^
help: Use Jinja templates instead
```

```py
# snapshot: airflow-variable-get-outside-task
bar = SdkVariable.get("bar")
```

```snapshot
error[AIR003]: `Variable.get()` outside of a task
  --> src/mdtest_snippet.py:10:7
   |
10 | bar = SdkVariable.get("bar")
   |       ^^^^^^^^^^^^^^^^^^^^^^
help: Use Jinja templates instead
```

An operator argument is evaluated while the DAG is parsed.

```py
BashOperator(
    task_id="bad_inline",
    # snapshot: airflow-variable-get-outside-task
    bash_command=f"echo {Variable.get('foo')}",
)
```

```snapshot
error[AIR003]: `Variable.get()` outside of a task
  --> src/mdtest_snippet.py:14:26
   |
14 |     bash_command=f"echo {Variable.get('foo')}",
   |                          ^^^^^^^^^^^^^^^^^^^
help: Use Jinja templates instead
```

```py
BashOperator(
    task_id="bad_env",
    bash_command="echo $FOO",
    # error: 17 [airflow-variable-get-outside-task]
    env={"FOO": Variable.get("foo")},
)
```

A regular helper receives a different suggestion because it can be moved into a task.

```py
def helper():
    # snapshot: airflow-variable-get-outside-task
    return Variable.get("foo")
```

```snapshot
error[AIR003]: `Variable.get()` outside of a task
  --> src/mdtest_snippet.py:24:12
   |
24 |     return Variable.get("foo")
   |            ^^^^^^^^^^^^^^^^^^^
help: Move into a `@task`-decorated function
```

Task decorators defer execution, including call and branch forms.

```py
@task
def my_task():
    var = Variable.get("foo")
    print(var)


@task()
def my_task_with_parens():
    var = Variable.get("foo")
    print(var)


@task.branch
def my_branch_task():
    if Variable.get("flag") == "true":
        return ["downstream"]
    return []
```

Operator execution hooks also run in a task context.

```py
class MyOperator(BaseOperator):
    def execute(self, context):
        var = Variable.get("foo")
        print(var)


class AnotherOperator(BaseOperator):
    def pre_execute(self, context):
        var = Variable.get("foo")
        print(var)

    def post_execute(self, context, result):
        var = Variable.get("foo")
        print(var)
```

A Jinja template defers the variable lookup without calling `Variable.get` during parsing.

```py
BashOperator(
    task_id="good",
    bash_command="echo $FOO",
    env={"FOO": "{{ var.value.foo }}"},
)
```

## Files without a DAG

Without a DAG import, the file is not treated as a DAG file.

```py
from airflow.models import Variable

foo = Variable.get("foo")


def helper():
    return Variable.get("bar")
```

## DAG decorators

A DAG decorator also identifies a DAG file; a nested task still runs in a task context.

```py
from airflow.decorators import dag, task
from airflow.models import Variable

# error: 7 [airflow-variable-get-outside-task]
var = Variable.get("foo")


@dag
def my_dag():
    @task
    def my_task():
        Variable.get("bar")  # OK - inside task

    my_task()


my_dag()
```
