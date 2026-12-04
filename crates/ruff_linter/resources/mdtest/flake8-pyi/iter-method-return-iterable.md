# `iter-method-return-iterable` (`PYI045`)

```toml
target-version = "py315"
lint.select = ["PYI045"]
```

## Iterator return types

An `__iter__` method returns an `Iterator`, rather than the broader `Iterable`. Other methods can
return `Iterable`, and `__iter__` without a return annotation is accepted.

```pyi
import collections.abc
import typing
from collections.abc import Iterator, Iterable

class NoReturn:
    def __iter__(self): ...

class TypingIterableTReturn:
    # snapshot: iter-method-return-iterable
    def __iter__(self) -> typing.Iterable[int]: ...
    def not_iter(self) -> typing.Iterable[int]: ...
```

```snapshot
error[PYI045]: `__iter__` methods should return an `Iterator`, not an `Iterable`
  --> src/mdtest_snippet.pyi:10:27
   |
10 |     def __iter__(self) -> typing.Iterable[int]: ...
   |                           ^^^^^^^^^^^^^^^^^^^^
```

```pyi
class TypingIterableReturn:
    # error: [iter-method-return-iterable]
    def __iter__(self) -> typing.Iterable: ...
    def not_iter(self) -> typing.Iterable: ...

class CollectionsIterableTReturn:
    # error: [iter-method-return-iterable]
    def __iter__(self) -> collections.abc.Iterable[int]: ...
    def not_iter(self) -> collections.abc.Iterable[int]: ...

class CollectionsIterableReturn:
    # error: [iter-method-return-iterable]
    def __iter__(self) -> collections.abc.Iterable: ...
    def not_iter(self) -> collections.abc.Iterable: ...

class IterableReturn:
    # error: [iter-method-return-iterable]
    def __iter__(self) -> Iterable: ...

class IteratorReturn:
    def __iter__(self) -> Iterator: ...

class IteratorTReturn:
    def __iter__(self) -> Iterator[int]: ...

class TypingIteratorReturn:
    def __iter__(self) -> typing.Iterator: ...

class TypingIteratorTReturn:
    def __iter__(self) -> typing.Iterator[int]: ...

class CollectionsIteratorReturn:
    def __iter__(self) -> collections.abc.Iterator: ...

class CollectionsIteratorTReturn:
    def __iter__(self) -> collections.abc.Iterator[int]: ...
```

The asynchronous equivalent returns an `AsyncIterator`, rather than `AsyncIterable`.

```pyi
class TypingAsyncIterableTReturn:
    # snapshot: iter-method-return-iterable
    def __aiter__(self) -> typing.AsyncIterable[int]: ...

class TypingAsyncIterableReturn:
    # error: [iter-method-return-iterable]
    def __aiter__(self) -> typing.AsyncIterable: ...
```

```snapshot
error[PYI045]: `__aiter__` methods should return an `AsyncIterator`, not an `AsyncIterable`
  --> src/mdtest_snippet.pyi:50:28
   |
50 |     def __aiter__(self) -> typing.AsyncIterable[int]: ...
   |                            ^^^^^^^^^^^^^^^^^^^^^^^^^
```
