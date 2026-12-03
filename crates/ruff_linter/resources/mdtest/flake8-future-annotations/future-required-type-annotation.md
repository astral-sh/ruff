# `future-required-type-annotation` (`FA102`)

```toml
target-version = "py37"
lint.select = ["FA102"]
```

## Generic annotations without postponed evaluation

Ruff reports PEP 585 generic annotations that Python 3.7 cannot evaluate at runtime. The unsafe
fix inserts `from __future__ import annotations` at the start of the module. A qualified
annotation is highlighted in full.

<!-- fmt:off -->

```py
import asyncio
import collections
import contextlib
import dataclasses
import functools
import os
import queue
import re
import shelve
import types
import weakref
from collections.abc import (
    AsyncGenerator,
    AsyncIterable,
    AsyncIterator,
    Awaitable,
    ByteString,
    Callable,
    Collection,
    Container,
    Coroutine,
    Generator,
    Iterable,
    Iterator,
    ItemsView,
    KeysView,
    Mapping,
    MappingView,
    MutableMapping,
    MutableSequence,
    MutableSet,
    Reversible,
    Sequence,
    Set,
    ValuesView,
)


def takes_preview_generics(
    future: asyncio.Future[int],  # snapshot: future-required-type-annotation
```

```snapshot
error[FA102]: Missing `from __future__ import annotations`, but uses PEP 585 collection
  --> src/mdtest_snippet.py:40:13
   |
40 |     future: asyncio.Future[int],  # snapshot: future-required-type-annotation
   |             ^^^^^^^^^^^^^^^^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | import asyncio
  |
note: This is an unsafe fix and may change runtime behavior
```

Other qualified generic classes in the standard library are checked in the same signature.

```py
    task: asyncio.Task[str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    deque_object: collections.deque[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    defaultdict_object: collections.defaultdict[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    ordered_dict: collections.OrderedDict[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    counter_obj: collections.Counter[str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    chain_map: collections.ChainMap[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    context_manager: contextlib.AbstractContextManager[str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    async_context_manager: contextlib.AbstractAsyncContextManager[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    dataclass_field: dataclasses.Field[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    cached_prop: functools.cached_property[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    partial_method: functools.partialmethod[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    path_like: os.PathLike[str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    lifo_queue: queue.LifoQueue[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    regular_queue: queue.Queue[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    priority_queue: queue.PriorityQueue[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    simple_queue: queue.SimpleQueue[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    regex_pattern: re.Pattern[str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    regex_match: re.Match[str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    bsd_db_shelf: shelve.BsdDbShelf[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    db_filename_shelf: shelve.DbfilenameShelf[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    shelf_obj: shelve.Shelf[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    mapping_proxy: types.MappingProxyType[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    weak_key_dict: weakref.WeakKeyDictionary[object, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    weak_method: weakref.WeakMethod[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    weak_set: weakref.WeakSet[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    weak_value_dict: weakref.WeakValueDictionary[object, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
```

Directly imported generic classes from `collections.abc` are checked too.

```py
    awaitable: Awaitable[int],  # snapshot: future-required-type-annotation
```

```snapshot
error[FA102]: Missing `from __future__ import annotations`, but uses PEP 585 collection
  --> src/mdtest_snippet.py:67:16
   |
67 |     awaitable: Awaitable[int],  # snapshot: future-required-type-annotation
   |                ^^^^^^^^^^^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | import asyncio
  |
note: This is an unsafe fix and may change runtime behavior
```

The remaining imported generic classes are reported in the same way.

```py
    coroutine: Coroutine[int, None, str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    async_iterable: AsyncIterable[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    async_iterator: AsyncIterator[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    async_generator: AsyncGenerator[int, None],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    iterable: Iterable[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    iterator: Iterator[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    generator: Generator[int, None, None],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    reversible: Reversible[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    container: Container[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    collection: Collection[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    callable_obj: Callable[[int], str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    set_obj: Set[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    mutable_set: MutableSet[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    mapping: Mapping[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    mutable_mapping: MutableMapping[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    sequence: Sequence[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    mutable_sequence: MutableSequence[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    byte_string: ByteString[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    mapping_view: MappingView[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    keys_view: KeysView[str],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    items_view: ItemsView[str, int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
    values_view: ValuesView[int],  # error: [future-required-type-annotation] "Missing `from __future__ import annotations`, but uses PEP 585 collection"
) -> None:
    ...

```

<!-- fmt:on -->

## Annotations that are not evaluated

Function-local variable annotations and annotations written as strings do not evaluate their type
expressions, so neither requires the future import.

```py
def main() -> None:
    a_list: list[str] | None = []
    a_list.append("hello")


def hello(y: "dict[str, int] | None") -> None:
    del y

```
