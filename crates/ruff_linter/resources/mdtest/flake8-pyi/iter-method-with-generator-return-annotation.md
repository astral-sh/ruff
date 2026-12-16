# `iter-method-with-generator-return-annotation` (`PYI058`)

```toml
target-version = "py315"
lint.select = ["PYI058"]
```

## Generator return annotations

An `__iter__` method returning a simple `Generator` can use `Iterator` instead. The fix follows the
import spelling already in scope.

```pyi
def scope():
    from collections.abc import Generator

    class IteratorReturningSimpleGenerator1:
        # snapshot: iter-method-with-generator-return-annotation
        def __iter__(self) -> Generator: ...  # PYI058 (use `Iterator`)
```

```snapshot
error[PYI058]: Use `Iterator` as the return value for simple `__iter__` methods
 --> src/mdtest_snippet.pyi:6:13
  |
6 |         def __iter__(self) -> Generator: ...  # PYI058 (use `Iterator`)
  |             ^^^^^^^^
help: Convert the return annotation of your `__iter__` method to `Iterator`
  |
1 + from collections.abc import Iterator
2 | def scope():
--------------------------------------------------------------------------------
6 |         # snapshot: iter-method-with-generator-return-annotation
  -         def __iter__(self) -> Generator: ...  # PYI058 (use `Iterator`)
7 +         def __iter__(self) -> Iterator: ...  # PYI058 (use `Iterator`)
8 | def scope():
  |
```

```pyi
def scope():
    import typing

    class IteratorReturningSimpleGenerator2:
        # snapshot: iter-method-with-generator-return-annotation
        def __iter__(self) -> typing.Generator: ...  # PYI058 (use `Iterator`)
```

```snapshot
error[PYI058]: Use `Iterator` as the return value for simple `__iter__` methods
  --> src/mdtest_snippet.pyi:12:13
   |
12 |         def __iter__(self) -> typing.Generator: ...  # PYI058 (use `Iterator`)
   |             ^^^^^^^^
help: Convert the return annotation of your `__iter__` method to `Iterator`
   |
11 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __iter__(self) -> typing.Generator: ...  # PYI058 (use `Iterator`)
12 +         def __iter__(self) -> typing.Iterator: ...  # PYI058 (use `Iterator`)
13 | def scope():
   |
```

```pyi
def scope():
    import collections.abc

    class IteratorReturningSimpleGenerator3:
        # snapshot: iter-method-with-generator-return-annotation
        def __iter__(self) -> collections.abc.Generator: ...  # PYI058 (use `Iterator`)
```

```snapshot
error[PYI058]: Use `Iterator` as the return value for simple `__iter__` methods
  --> src/mdtest_snippet.pyi:18:13
   |
18 |         def __iter__(self) -> collections.abc.Generator: ...  # PYI058 (use `Iterator`)
   |             ^^^^^^^^
help: Convert the return annotation of your `__iter__` method to `Iterator`
   |
17 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __iter__(self) -> collections.abc.Generator: ...  # PYI058 (use `Iterator`)
18 +         def __iter__(self) -> collections.abc.Iterator: ...  # PYI058 (use `Iterator`)
19 | def scope():
   |
```

Generator type arguments are preserved when the send and return types do not require the full
`Generator` interface.

```pyi
def scope():
    import collections.abc
    from typing import Any

    class IteratorReturningSimpleGenerator4:
        # snapshot: iter-method-with-generator-return-annotation
        def __iter__(self, /) -> collections.abc.Generator[str, Any, None]: ...
```

```snapshot
error[PYI058]: Use `Iterator` as the return value for simple `__iter__` methods
  --> src/mdtest_snippet.pyi:25:13
   |
25 |         def __iter__(self, /) -> collections.abc.Generator[str, Any, None]: ...
   |             ^^^^^^^^
help: Convert the return annotation of your `__iter__` method to `Iterator`
   |
24 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __iter__(self, /) -> collections.abc.Generator[str, Any, None]: ...
25 +         def __iter__(self, /) -> collections.abc.Iterator[str]: ...
26 | def scope():
   |
```

```pyi
def scope():
    import collections.abc
    import typing

    class IteratorReturningSimpleGenerator5:
        # snapshot: iter-method-with-generator-return-annotation
        def __iter__(self, /) -> collections.abc.Generator[str, None, typing.Any]: ...
```

```snapshot
error[PYI058]: Use `Iterator` as the return value for simple `__iter__` methods
  --> src/mdtest_snippet.pyi:32:13
   |
32 |         def __iter__(self, /) -> collections.abc.Generator[str, None, typing.Any]: ...
   |             ^^^^^^^^
help: Convert the return annotation of your `__iter__` method to `Iterator`
   |
31 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __iter__(self, /) -> collections.abc.Generator[str, None, typing.Any]: ...
32 +         def __iter__(self, /) -> collections.abc.Iterator[str]: ...
33 | def scope():
   |
```

```pyi
def scope():
    from collections.abc import Generator

    class IteratorReturningSimpleGenerator6:
        # snapshot: iter-method-with-generator-return-annotation
        def __iter__(self, /) -> Generator[str, None, None]: ...  # trailing comment
```

```snapshot
error[PYI058]: Use `Iterator` as the return value for simple `__iter__` methods
  --> src/mdtest_snippet.pyi:38:13
   |
38 |         def __iter__(self, /) -> Generator[str, None, None]: ...  # trailing comment
   |             ^^^^^^^^
help: Convert the return annotation of your `__iter__` method to `Iterator`
   |
1  + from collections.abc import Iterator
2  | def scope():
--------------------------------------------------------------------------------
38 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __iter__(self, /) -> Generator[str, None, None]: ...  # trailing comment
39 +         def __iter__(self, /) -> Iterator[str]: ...  # trailing comment
40 | def scope():
   |
```

The equivalent `__aiter__` forms use `AsyncIterator`.

<!-- fmt:off -->

```pyi
def scope():
    import typing_extensions

    class AsyncIteratorReturningSimpleAsyncGenerator1:
        # snapshot: iter-method-with-generator-return-annotation
        def __aiter__(self,) -> typing_extensions.AsyncGenerator: ...  # PYI058 (Use `AsyncIterator`)
```

```snapshot
error[PYI058]: Use `AsyncIterator` as the return value for simple `__aiter__` methods
  --> src/mdtest_snippet.pyi:44:13
   |
44 |         def __aiter__(self,) -> typing_extensions.AsyncGenerator: ...  # PYI058 (Use `AsyncIterator`)
   |             ^^^^^^^^^
help: Convert the return annotation of your `__aiter__` method to `AsyncIterator`
   |
43 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __aiter__(self,) -> typing_extensions.AsyncGenerator: ...  # PYI058 (Use `AsyncIterator`)
44 +         def __aiter__(self,) -> typing_extensions.AsyncIterator: ...  # PYI058 (Use `AsyncIterator`)
45 | def scope():
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
def scope():
    import collections.abc

    class AsyncIteratorReturningSimpleAsyncGenerator3:
        # snapshot: iter-method-with-generator-return-annotation
        def __aiter__(self, /) -> collections.abc.AsyncGenerator[str, None]:
            ...  # PYI058 (Use `AsyncIterator`)
```

```snapshot
error[PYI058]: Use `AsyncIterator` as the return value for simple `__aiter__` methods
  --> src/mdtest_snippet.pyi:50:13
   |
50 |         def __aiter__(self, /) -> collections.abc.AsyncGenerator[str, None]:
   |             ^^^^^^^^^
help: Convert the return annotation of your `__aiter__` method to `AsyncIterator`
   |
49 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __aiter__(self, /) -> collections.abc.AsyncGenerator[str, None]:
50 +         def __aiter__(self, /) -> collections.abc.AsyncIterator[str]:
51 |             ...  # PYI058 (Use `AsyncIterator`)
   |
```

<!-- fmt:on -->

```pyi
def scope():
    import collections.abc

    class AsyncIteratorReturningSimpleAsyncGenerator3:
        # snapshot: iter-method-with-generator-return-annotation
        def __aiter__(self, /) -> collections.abc.AsyncGenerator[str, None]: ...  # x
```

```snapshot
error[PYI058]: Use `AsyncIterator` as the return value for simple `__aiter__` methods
  --> src/mdtest_snippet.pyi:57:13
   |
57 |         def __aiter__(self, /) -> collections.abc.AsyncGenerator[str, None]: ...  # x
   |             ^^^^^^^^^
help: Convert the return annotation of your `__aiter__` method to `AsyncIterator`
   |
56 |         # snapshot: iter-method-with-generator-return-annotation
   -         def __aiter__(self, /) -> collections.abc.AsyncGenerator[str, None]: ...  # x
57 +         def __aiter__(self, /) -> collections.abc.AsyncIterator[str]: ...  # x
58 | def scope():
   |
```

Iterator annotations, `Self`, unrelated return types, and free functions are accepted.

```pyi
def scope():
    from typing import Iterator

    class CorrectIterator:
        def __iter__(self) -> Iterator[str]: ...  # OK

def scope():
    import collections.abc

    class CorrectAsyncIterator:
        def __aiter__(self) -> collections.abc.AsyncIterator[int]: ...  # OK

def scope():
    import typing

    class Fine:
        def __iter__(self) -> typing.Self: ...  # OK

def scope():
    class StrangeButWeWontComplainHere:
        def __aiter__(self) -> list[bytes]: ...  # OK

def scope():
    from collections.abc import Generator
    def __iter__(self) -> Generator: ...  # OK (not in class scope)

def scope():
    from collections.abc import AsyncGenerator
    def __aiter__(self) -> AsyncGenerator: ...  # OK (not in class scope)
```

A generator with meaningful send or return types still needs the full generator annotation.

```pyi
def scope():
    from collections.abc import Generator

    class IteratorReturningComplexGenerator:
        def __iter__(self) -> Generator[str, int, bytes]: ...  # OK

def scope():
    from collections.abc import AsyncGenerator

    class AsyncIteratorReturningComplexAsyncGenerator:
        def __aiter__(self) -> AsyncGenerator[str, int]: ...  # OK
```

An asynchronous `__aiter__` implementation or a method with additional parameters is left alone.

```pyi
def scope():
    from collections.abc import AsyncGenerator

    class ClassWithInvalidAsyncAiterMethod:
        async def __aiter__(self) -> AsyncGenerator: ...  # OK

def scope():
    from collections.abc import Generator

    class IteratorWithUnusualParameters1:
        def __iter__(self, foo) -> Generator: ...  # OK

def scope():
    from collections.abc import Generator

    class IteratorWithUnusualParameters2:
        def __iter__(self, *, bar) -> Generator: ...  # OK

def scope():
    from collections.abc import Generator

    class IteratorWithUnusualParameters3:
        def __iter__(self, *args) -> Generator: ...  # OK

def scope():
    from collections.abc import Generator

    class IteratorWithUnusualParameters4:
        def __iter__(self, **kwargs) -> Generator: ...  # OK
```
