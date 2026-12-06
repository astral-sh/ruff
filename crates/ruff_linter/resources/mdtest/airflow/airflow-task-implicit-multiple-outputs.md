# `airflow-task-implicit-multiple-outputs` (`AIR202`)

```toml
preview = true
target-version = "py315"
lint.select = ["AIR202"]
```

## Mapping annotations

A mapping return annotation makes Airflow infer `multiple_outputs=True`; Ruff makes that choice explicit.

```py
from __future__ import annotations
import collections
import collections.abc
import typing
from typing import Dict, Mapping, MutableMapping, TypedDict
from airflow.decorators import task
from airflow.sdk import task as sdk_task
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task
def annotated_dict() -> dict:
    return {"x": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
 --> src/mdtest_snippet.py:9:1
  |
9 | @task
  | ^^^^^
help: Add `multiple_outputs=True`
   |
8  | # snapshot: airflow-task-implicit-multiple-outputs
   - @task
9  + @task(multiple_outputs=True)
10 | def annotated_dict() -> dict:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task()
def annotated_dict_subscript() -> dict[str, int]:
    return {"x": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
  --> src/mdtest_snippet.py:13:1
   |
13 | @task()
   | ^^^^^^^
help: Add `multiple_outputs=True`
   |
12 | # snapshot: airflow-task-implicit-multiple-outputs
   - @task()
13 + @task(multiple_outputs=True)
14 | def annotated_dict_subscript() -> dict[str, int]:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def annotated_typing_dict() -> Dict[str, int]:
    return {"x": 1}


# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def annotated_typing_mapping() -> Mapping[str, int]:
    return {"x": 1}


# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def annotated_collections_abc_mapping() -> collections.abc.Mapping:
    return {"x": 1}


# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def annotated_mutable_mapping() -> MutableMapping[str, int]:
    return {"x": 1}
```

A local `TypedDict` subclass is also a mapping annotation.

```py
class MyTD(TypedDict):
    x: int


# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def annotated_typed_dict() -> MyTD:
    return {"x": 1}
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@sdk_task
def annotated_dict_via_sdk() -> dict:
    return {"x": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
  --> src/mdtest_snippet.py:47:1
   |
47 | @sdk_task
   | ^^^^^^^^^
help: Add `multiple_outputs=True`
   |
46 | # snapshot: airflow-task-implicit-multiple-outputs
   - @sdk_task
47 + @sdk_task(multiple_outputs=True)
48 | def annotated_dict_via_sdk() -> dict:
   |
note: This is an unsafe fix and may change runtime behavior
```

## Dictionary returns

Without a mapping annotation, returning a dictionary makes the implicit choice `False`.

```py
from __future__ import annotations

from airflow.decorators import task
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task
def body_dict_literal():
    return {"x": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
 --> src/mdtest_snippet.py:5:1
  |
5 | @task
  | ^^^^^
help: Add `multiple_outputs=False`
  |
4 | # snapshot: airflow-task-implicit-multiple-outputs
  - @task
5 + @task(multiple_outputs=False)
6 | def body_dict_literal():
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def body_dict_comp():
    return {k: v for k, v in enumerate(range(3))}


# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def body_dict_call():
    return dict(a=1)


# error: 1 [airflow-task-implicit-multiple-outputs]
@task
def body_dict_literal_annotated_non_mapping() -> int:
    return {"x": 1}
```

## Decorator calls

The fix inserts the keyword into existing decorator arguments, preserving multiline layout.

```py
from __future__ import annotations

from airflow.decorators import task
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task(retries=3)
def call_form_with_kwarg() -> dict:
    return {"x": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
 --> src/mdtest_snippet.py:5:1
  |
5 | @task(retries=3)
  | ^^^^^^^^^^^^^^^^
help: Add `multiple_outputs=True`
  |
4 | # snapshot: airflow-task-implicit-multiple-outputs
  - @task(retries=3)
5 + @task(multiple_outputs=True, retries=3)
6 | def call_form_with_kwarg() -> dict:
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task(
    retries=3,
)
def call_form_multiline() -> dict:
    return {"x": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
  --> src/mdtest_snippet.py:9:1
   |
 9 | / @task(
10 | |     retries=3,
11 | | )
   | |_^
help: Add `multiple_outputs=True`
   |
9  | @task(
   -     retries=3,
10 +     multiple_outputs=True, retries=3,
11 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Task variants

Supported task variants use the same inference rules.

```py
from __future__ import annotations

from typing import Mapping
from airflow.decorators import task
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task.branch
def variant_branch():
    return {"a": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
 --> src/mdtest_snippet.py:6:1
  |
6 | @task.branch
  | ^^^^^^^^^^^^
help: Add `multiple_outputs=False`
  |
5 | # snapshot: airflow-task-implicit-multiple-outputs
  - @task.branch
6 + @task.branch(multiple_outputs=False)
7 | def variant_branch():
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 1 [airflow-task-implicit-multiple-outputs]
@task.short_circuit
def variant_short_circuit():
    return {"a": 1}


# error: 1 [airflow-task-implicit-multiple-outputs]
@task.virtualenv
def variant_virtualenv() -> dict:
    return {"a": 1}
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task.docker(image="python:3.11")
def variant_docker() -> Mapping[str, int]:
    return {"a": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
  --> src/mdtest_snippet.py:20:1
   |
20 | @task.docker(image="python:3.11")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `multiple_outputs=True`
   |
19 | # snapshot: airflow-task-implicit-multiple-outputs
   - @task.docker(image="python:3.11")
20 + @task.docker(multiple_outputs=True, image="python:3.11")
21 | def variant_docker() -> Mapping[str, int]:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 1 [airflow-task-implicit-multiple-outputs]
@task.kubernetes
def variant_kubernetes():
    return {"a": 1}
```

```py
# snapshot: airflow-task-implicit-multiple-outputs
@task.short_circuit(trigger_rule="all_done")
def variant_short_circuit_call() -> dict:
    return {"a": 1}
```

```snapshot
error[AIR202]: `@task`-decorated function relies on `multiple_outputs` inference
  --> src/mdtest_snippet.py:28:1
   |
28 | @task.short_circuit(trigger_rule="all_done")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `multiple_outputs=True`
   |
27 | # snapshot: airflow-task-implicit-multiple-outputs
   - @task.short_circuit(trigger_rule="all_done")
28 + @task.short_circuit(multiple_outputs=True, trigger_rule="all_done")
29 | def variant_short_circuit_call() -> dict:
   |
note: This is an unsafe fix and may change runtime behavior
```

## Accepted functions

Explicit `multiple_outputs` settings, non-dictionary returns, sensors, and ordinary functions are accepted.

```py
from __future__ import annotations

from airflow.decorators import task


@task(multiple_outputs=True)
def explicit_true() -> dict:
    return {"x": 1}


@task(multiple_outputs=False)
def explicit_false() -> dict:
    return {"x": 1}


@task
def no_return_no_annotation():
    print("hi")


@task
def returns_scalar():
    return 1


@task
def returns_list() -> list[int]:
    return [1, 2]


@task
def returns_tuple() -> tuple[int, int]:
    return (1, 2)


@task
def returns_none() -> None:
    return None


@task.sensor
def sensor_returning_dict():
    return {"a": 1}


def plain_function_returning_dict() -> dict:
    return {"x": 1}
```

## Nested returns

A dictionary returned only by a nested function or class method does not affect the outer task.

```py
from __future__ import annotations

from airflow.decorators import task


@task
def nested_function_returning_dict():  # should NOT flag: dict returned by inner fn, not outer
    def inner():
        return {"x": 1}

    return inner()


@task
def nested_class_method_returning_dict():  # should NOT flag: dict returned by inner class method
    class Inner:
        def make(self):
            return {"x": 1}

    return Inner().make()
```
