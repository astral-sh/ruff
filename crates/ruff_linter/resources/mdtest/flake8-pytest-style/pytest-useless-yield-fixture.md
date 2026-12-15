# `pytest-useless-yield-fixture` (`PT022`)

```toml
target-version = "py315"
lint.select = ["PT022"]
```

## Yield without teardown

A fixture that only yields a resource without teardown can return it instead. Ruff offers an
unsafe fix; branching fixtures with cleanup are left unchanged.

```py
import pytest


@pytest.fixture()
def ok_complex_logic():
    if some_condition:
        resource = acquire_resource()
        yield resource
        resource.release()
        return
    yield None


@pytest.fixture()
def error():
    resource = acquire_resource()
    # snapshot: pytest-useless-yield-fixture
    yield resource
```

```snapshot
error[PT022]: No teardown in fixture `error`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:18:5
   |
18 |     yield resource
   |     ^^^^^^^^^^^^^^
help: Replace `yield` with `return`
   |
17 |     # snapshot: pytest-useless-yield-fixture
   -     yield resource
18 +     return resource
19 | import typing
   |
note: This is an unsafe fix and may change runtime behavior
```

When the fixture has a `Generator` return annotation, the fix also changes its return type to the
yielded type, for qualified and directly imported annotations.

```py
import typing
from typing import Generator


@pytest.fixture()
def ok_complex_logic() -> typing.Generator[Resource, None, None]:
    if some_condition:
        resource = acquire_resource()
        yield resource
        resource.release()
        return
    yield None


@pytest.fixture()
def error() -> typing.Generator[typing.Any, None, None]:
    resource = acquire_resource()
    # snapshot: pytest-useless-yield-fixture
    yield resource


@pytest.fixture()
def error() -> Generator[Resource, None, None]:
    resource = acquire_resource()
    # snapshot: pytest-useless-yield-fixture
    yield resource
```

```snapshot
error[PT022]: No teardown in fixture `error`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:37:5
   |
37 |     yield resource
   |     ^^^^^^^^^^^^^^
help: Replace `yield` with `return`
   |
33 | @pytest.fixture()
   - def error() -> typing.Generator[typing.Any, None, None]:
34 + def error() -> typing.Any:
35 |     resource = acquire_resource()
36 |     # snapshot: pytest-useless-yield-fixture
   -     yield resource
37 +     return resource
38 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT022]: No teardown in fixture `error`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:44:5
   |
44 |     yield resource
   |     ^^^^^^^^^^^^^^
help: Replace `yield` with `return`
   |
40 | @pytest.fixture()
   - def error() -> Generator[Resource, None, None]:
41 + def error() -> Resource:
42 |     resource = acquire_resource()
43 |     # snapshot: pytest-useless-yield-fixture
   -     yield resource
44 +     return resource
   |
note: This is an unsafe fix and may change runtime behavior
```
