# `pytest-unnecessary-asyncio-mark-on-fixture` (`PT024`)

```toml
target-version = "py315"
lint.select = ["PT024"]
```

## asyncio marks on fixtures

An asyncio mark is valid on an async test but unnecessary on an async fixture. Ruff safely removes
it whether the mark is bare or called and whether it appears before or after the fixture
decorator.

```py
import pytest


@pytest.mark.asyncio()
async def test_something():  # Ok not fixture
    pass


@pytest.mark.asyncio
async def test_something():  # Ok not fixture no parens
    pass
```

```py
# snapshot: pytest-unnecessary-asyncio-mark-on-fixture
@pytest.mark.asyncio()
@pytest.fixture()
async def my_fixture():  # Error before
    return 0


# snapshot: pytest-unnecessary-asyncio-mark-on-fixture
@pytest.mark.asyncio
@pytest.fixture()
async def my_fixture():  # Error before no parens
    return 0


@pytest.fixture()
# snapshot: pytest-unnecessary-asyncio-mark-on-fixture
@pytest.mark.asyncio()
async def my_fixture():  # Error after
    return 0


@pytest.fixture()
# snapshot: pytest-unnecessary-asyncio-mark-on-fixture
@pytest.mark.asyncio
async def my_fixture():  # Error after no parens
    return 0
```

```snapshot
error[PT024]: `pytest.mark.asyncio` is unnecessary for fixtures
  --> src/mdtest_snippet.py:13:1
   |
13 | @pytest.mark.asyncio()
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove `pytest.mark.asyncio`
   |
12 | # snapshot: pytest-unnecessary-asyncio-mark-on-fixture
   - @pytest.mark.asyncio()
13 | @pytest.fixture()
   |


error[PT024]: `pytest.mark.asyncio` is unnecessary for fixtures
  --> src/mdtest_snippet.py:20:1
   |
20 | @pytest.mark.asyncio
   | ^^^^^^^^^^^^^^^^^^^^
help: Remove `pytest.mark.asyncio`
   |
19 | # snapshot: pytest-unnecessary-asyncio-mark-on-fixture
   - @pytest.mark.asyncio
20 | @pytest.fixture()
   |


error[PT024]: `pytest.mark.asyncio` is unnecessary for fixtures
  --> src/mdtest_snippet.py:28:1
   |
28 | @pytest.mark.asyncio()
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove `pytest.mark.asyncio`
   |
27 | # snapshot: pytest-unnecessary-asyncio-mark-on-fixture
   - @pytest.mark.asyncio()
28 | async def my_fixture():  # Error after
   |


error[PT024]: `pytest.mark.asyncio` is unnecessary for fixtures
  --> src/mdtest_snippet.py:35:1
   |
35 | @pytest.mark.asyncio
   | ^^^^^^^^^^^^^^^^^^^^
help: Remove `pytest.mark.asyncio`
   |
34 | # snapshot: pytest-unnecessary-asyncio-mark-on-fixture
   - @pytest.mark.asyncio
35 | async def my_fixture():  # Error after no parens
   |
```
