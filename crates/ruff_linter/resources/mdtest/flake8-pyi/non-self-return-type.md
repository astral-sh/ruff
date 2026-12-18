# `non-self-return-type` (`PYI034`)

```toml
target-version = "py315"
lint.select = ["PYI034"]
```

## Methods returning their class

Methods that conventionally return their receiver should use `Self` instead of the enclosing class.
The replacement is unsafe because `Self` changes the annotation’s meaning for subclasses.

```pyi
import abc
import builtins
import collections.abc
import enum
import typing
from abc import ABCMeta, abstractmethod
from collections.abc import AsyncIterable, AsyncIterator, Iterable, Iterator
from enum import EnumMeta
from typing import Any, Generic, ParamSpec, Type, TypeVar, TypeVarTuple, overload

import typing_extensions
from _typeshed import Self
from typing_extensions import final
```

<!-- fmt:off -->

```pyi
class Bad(
    object
):
    # snapshot: non-self-return-type
    def __new__(
        cls, *args: Any, **kwargs: Any
    ) -> Bad: ...  # trailing comment
    def __repr__(
        self,
    ) -> str: ...
    def __str__(
        self,
    ) -> builtins.str: ...
    def __eq__(
        self, other: Any
    ) -> bool: ...
    def __ne__(
        self, other: typing.Any
    ) -> typing.Any: ...
    # snapshot: non-self-return-type
    def __enter__(
        self,
    ) -> Bad: ...
    # snapshot: non-self-return-type
    async def __aenter__(
        self,
    ) -> Bad: ...
    # snapshot: non-self-return-type
    def __iadd__(
        self, other: Bad
    ) -> Bad: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `Bad` usually return `self` at runtime
  --> src/mdtest_snippet.pyi:18:9
   |
18 |     def __new__(
   |         ^^^^^^^
help: Use `Self` as return type
   |
19 |         cls, *args: Any, **kwargs: Any
   -     ) -> Bad: ...  # trailing comment
20 +     ) -> typing.Self: ...  # trailing comment
21 |     def __repr__(
   |
note: This is an unsafe fix and may change runtime behavior


error[PYI034]: `__enter__` methods in classes like `Bad` usually return `self` at runtime
  --> src/mdtest_snippet.pyi:34:9
   |
34 |     def __enter__(
   |         ^^^^^^^^^
help: Use `Self` as return type
   |
35 |         self,
   -     ) -> Bad: ...
36 +     ) -> typing.Self: ...
37 |     # snapshot: non-self-return-type
   |
note: This is an unsafe fix and may change runtime behavior


error[PYI034]: `__aenter__` methods in classes like `Bad` usually return `self` at runtime
  --> src/mdtest_snippet.pyi:38:15
   |
38 |     async def __aenter__(
   |               ^^^^^^^^^^
help: Use `Self` as return type
   |
39 |         self,
   -     ) -> Bad: ...
40 +     ) -> typing.Self: ...
41 |     # snapshot: non-self-return-type
   |
note: This is an unsafe fix and may change runtime behavior


error[PYI034]: `__iadd__` methods in classes like `Bad` usually return `self` at runtime
  --> src/mdtest_snippet.pyi:42:9
   |
42 |     def __iadd__(
   |         ^^^^^^^^
help: Use `Self` as return type
   |
43 |         self, other: Bad
   -     ) -> Bad: ...
44 +     ) -> typing.Self: ...
45 | class AlsoBad(int, builtins.object): ...
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Overloaded constructors, final classes, invalid signatures, and methods returning unrelated types are accepted.

```pyi
class AlsoBad(int, builtins.object): ...
```

```pyi
class Good:
    def __new__(cls: type[Self], *args: Any, **kwargs: Any) -> Self: ...
    @abstractmethod
    def __str__(self) -> str: ...
    @abc.abstractmethod
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __ne__(self, obj: object) -> int: ...
    def __enter__(self: Self) -> Self: ...
    async def __aenter__(self: Self) -> Self: ...
    def __ior__(self: Self, other: Self) -> Self: ...
```

```pyi
class Fine:
    @overload
    def __new__(cls, foo: int) -> FineSubclass: ...
    @overload
    def __new__(cls, *args: Any, **kwargs: Any) -> Fine: ...
    @abc.abstractmethod
    def __str__(self) -> str: ...
    @abc.abstractmethod
    def __repr__(self) -> str: ...
    def __eq__(self, other: Any, strange_extra_arg: list[str]) -> Any: ...
    def __ne__(self, *, kw_only_other: Any) -> bool: ...
    def __enter__(self) -> None: ...
    async def __aenter__(self) -> bool: ...
```

```pyi
class FineSubclass(Fine): ...
```

```pyi
class StrangeButAcceptable(str):
    @typing_extensions.overload
    def __new__(cls, foo: int) -> StrangeButAcceptableSubclass: ...
    @typing_extensions.overload
    def __new__(cls, *args: Any, **kwargs: Any) -> StrangeButAcceptable: ...
    def __str__(self) -> StrangeButAcceptable: ...
    def __repr__(self) -> StrangeButAcceptable: ...
```

```pyi
class StrangeButAcceptableSubclass(StrangeButAcceptable): ...
```

```pyi
class FineAndDandy:
    def __str__(self, weird_extra_arg) -> str: ...
    def __repr__(self, weird_extra_arg_with_default=...) -> str: ...
```

```pyi
@final
class WillNotBeSubclassed:
    def __new__(cls, *args: Any, **kwargs: Any) -> WillNotBeSubclassed: ...
    def __enter__(self) -> WillNotBeSubclassed: ...
    async def __aenter__(self) -> WillNotBeSubclassed: ...
```

```pyi
# we don't emit an error for these; out of scope for a linter
class InvalidButPluginDoesNotCrash:
    def __new__() -> InvalidButPluginDoesNotCrash: ...
    def __enter__() -> InvalidButPluginDoesNotCrash: ...
    async def __aenter__() -> InvalidButPluginDoesNotCrash: ...
```

Iterator subclasses also use `Self` for their iterator methods, including when the declared return type is `Iterable`.

<!-- fmt:off -->

```pyi
class BadIterator1(Iterator[int]):
    # snapshot: non-self-return-type
    def __iter__(
        self,
    ) -> Iterator[
        int
    ]: ...
```

```snapshot
error[PYI034]: `__iter__` methods in classes like `BadIterator1` usually return `self` at runtime
  --> src/mdtest_snippet.pyi:94:9
   |
94 |     def __iter__(
   |         ^^^^^^^^
help: Use `Self` as return type
   |
95 |         self,
   -     ) -> Iterator[
   -         int
   -     ]: ...
96 +     ) -> typing.Self: ...
97 | class BadIterator2(
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadIterator2(
    typing.Iterator[int]
):
    # error: 9 [non-self-return-type] "`__iter__` methods in classes like `BadIterator2` usually return `self` at runtime"
    def __iter__(
        self,
    ) -> Iterator[
        int
    ]: ...
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadIterator3(
    typing.Iterator[int]
):
    # snapshot: non-self-return-type
    def __iter__(
        self,
    ) -> collections.abc.Iterator[
        int
    ]: ...
```

```snapshot
error[PYI034]: `__iter__` methods in classes like `BadIterator3` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:112:9
    |
112 |     def __iter__(
    |         ^^^^^^^^
help: Use `Self` as return type
    |
113 |         self,
    -     ) -> collections.abc.Iterator[
    -         int
    -     ]: ...
114 +     ) -> typing.Self: ...
115 | class BadIterator4(Iterator[int]):
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadIterator4(Iterator[int]):
    # Note: *Iterable*, not *Iterator*, returned!
    # snapshot: non-self-return-type
    def __iter__(
        self,
    ) -> Iterable[
        int
    ]: ...
```

```snapshot
error[PYI034]: `__iter__` methods in classes like `BadIterator4` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:120:9
    |
120 |     def __iter__(
    |         ^^^^^^^^
help: Use `Self` as return type
    |
121 |         self,
    -     ) -> Iterable[
    -         int
    -     ]: ...
122 +     ) -> typing.Self: ...
123 | class IteratorReturningIterable:
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```pyi
class IteratorReturningIterable:
    def __iter__(
        self,
    ) -> Iterable[str]: ...
```

<!-- fmt:off -->

```pyi
class BadAsyncIterator(collections.abc.AsyncIterator[str]):
    # snapshot: non-self-return-type
    def __aiter__(
        self,
    ) -> typing.AsyncIterator[
        str
    ]: ...
```

```snapshot
error[PYI034]: `__aiter__` methods in classes like `BadAsyncIterator` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:131:9
    |
131 |     def __aiter__(
    |         ^^^^^^^^^
help: Use `Self` as return type
    |
132 |         self,
    -     ) -> typing.AsyncIterator[
    -         str
    -     ]: ...
133 +     ) -> typing.Self: ...
134 | class AsyncIteratorReturningAsyncIterable:
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```pyi
class AsyncIteratorReturningAsyncIterable:
    def __aiter__(
        self,
    ) -> AsyncIterable[str]: ...
```

`Self` is not valid in metaclasses. Abstract methods and methods already using `Self` are accepted.

```pyi
class MetaclassInWhichSelfCannotBeUsed(type):
    def __new__(cls) -> MetaclassInWhichSelfCannotBeUsed: ...
    def __enter__(self) -> MetaclassInWhichSelfCannotBeUsed: ...
    async def __aenter__(self) -> MetaclassInWhichSelfCannotBeUsed: ...
    def __isub__(
        self, other: MetaclassInWhichSelfCannotBeUsed
    ) -> MetaclassInWhichSelfCannotBeUsed: ...
```

```pyi
class MetaclassInWhichSelfCannotBeUsed2(EnumMeta):
    def __new__(cls) -> MetaclassInWhichSelfCannotBeUsed2: ...
    def __enter__(self) -> MetaclassInWhichSelfCannotBeUsed2: ...
    async def __aenter__(self) -> MetaclassInWhichSelfCannotBeUsed2: ...
    def __isub__(
        self, other: MetaclassInWhichSelfCannotBeUsed2
    ) -> MetaclassInWhichSelfCannotBeUsed2: ...
```

```pyi
class MetaclassInWhichSelfCannotBeUsed3(enum.EnumType):
    def __new__(cls) -> MetaclassInWhichSelfCannotBeUsed3: ...
    def __enter__(self) -> MetaclassInWhichSelfCannotBeUsed3: ...
    async def __aenter__(self) -> MetaclassInWhichSelfCannotBeUsed3: ...
    def __isub__(
        self, other: MetaclassInWhichSelfCannotBeUsed3
    ) -> MetaclassInWhichSelfCannotBeUsed3: ...
```

```pyi
class MetaclassInWhichSelfCannotBeUsed4(ABCMeta):
    def __new__(cls) -> MetaclassInWhichSelfCannotBeUsed4: ...
    def __enter__(self) -> MetaclassInWhichSelfCannotBeUsed4: ...
    async def __aenter__(self) -> MetaclassInWhichSelfCannotBeUsed4: ...
    def __isub__(
        self, other: MetaclassInWhichSelfCannotBeUsed4
    ) -> MetaclassInWhichSelfCannotBeUsed4: ...
```

```pyi
class Abstract(Iterator[str]):
    @abstractmethod
    def __iter__(self) -> Iterator[str]: ...
    @abstractmethod
    def __enter__(self) -> Abstract: ...
    @abstractmethod
    async def __aenter__(self) -> Abstract: ...
```

```pyi
class GoodIterator(Iterator[str]):
    def __iter__(self: Self) -> Self: ...
```

```pyi
class GoodAsyncIterator(AsyncIterator[int]):
    def __aiter__(self: Self) -> Self: ...
```

```pyi
class DoesNotInheritFromIterator:
    def __iter__(self) -> DoesNotInheritFromIterator: ...
```

```pyi
class Unannotated:
    def __new__(cls, *args, **kwargs): ...
    def __iter__(self): ...
    def __aiter__(self): ...
    async def __aenter__(self): ...
    def __repr__(self): ...
    def __str__(self): ...
    def __eq__(self): ...
    def __ne__(self): ...
    def __iadd__(self): ...
    def __ior__(self): ...
```

```pyi
def __repr__(self) -> str: ...
def __str__(self) -> str: ...
def __eq__(self, other: Any) -> bool: ...
def __ne__(self, other: Any) -> bool: ...
def __imul__(self, other: Any) -> list[str]: ...
```

```pyi
class UsesStringizedAnnotations:
    def __iadd__(self, other: "UsesStringizedAnnotations") -> "typing.Self": ...
```

A redundant annotation on the receiver is removed with the return annotation. For generic classes, the replacement is a display-only suggestion because it may discard type arguments.

```pyi
class NonGeneric1(tuple):
    # snapshot: non-self-return-type
    def __new__(cls: type[NonGeneric1], *args, **kwargs) -> NonGeneric1: ...  # x
    # snapshot: non-self-return-type
    def __enter__(self: NonGeneric1) -> NonGeneric1: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `NonGeneric1` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:201:9
    |
201 |     def __new__(cls: type[NonGeneric1], *args, **kwargs) -> NonGeneric1: ...  # x
    |         ^^^^^^^
help: Use `Self` as return type
    |
200 |     # snapshot: non-self-return-type
    -     def __new__(cls: type[NonGeneric1], *args, **kwargs) -> NonGeneric1: ...  # x
201 +     def __new__(cls, *args, **kwargs) -> typing.Self: ...  # x
202 |     # snapshot: non-self-return-type
    |
note: This is an unsafe fix and may change runtime behavior


error[PYI034]: `__enter__` methods in classes like `NonGeneric1` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:203:9
    |
203 |     def __enter__(self: NonGeneric1) -> NonGeneric1: ...
    |         ^^^^^^^^^
help: Use `Self` as return type
    |
202 |     # snapshot: non-self-return-type
    -     def __enter__(self: NonGeneric1) -> NonGeneric1: ...
203 +     def __enter__(self) -> typing.Self: ...
204 | class NonGeneric2(tuple):
    |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
class NonGeneric2(tuple):
    # snapshot: non-self-return-type
    def __new__(cls: Type[NonGeneric2]) -> NonGeneric2: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `NonGeneric2` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:206:9
    |
206 |     def __new__(cls: Type[NonGeneric2]) -> NonGeneric2: ...
    |         ^^^^^^^
help: Use `Self` as return type
    |
205 |     # snapshot: non-self-return-type
    -     def __new__(cls: Type[NonGeneric2]) -> NonGeneric2: ...
206 +     def __new__(cls) -> typing.Self: ...
207 | class Generic1[T](list):
    |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
class Generic1[T](list):
    # snapshot: non-self-return-type
    def __new__(cls: type[Generic1]) -> Generic1: ...
    # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic1` usually return `self` at runtime"
    def __enter__(self: Generic1) -> Generic1: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `Generic1` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:209:9
    |
209 |     def __new__(cls: type[Generic1]) -> Generic1: ...
    |         ^^^^^^^
help: Use `Self` as return type
    |
208 |     # snapshot: non-self-return-type
    -     def __new__(cls: type[Generic1]) -> Generic1: ...
209 +     def __new__(cls) -> typing.Self: ...
210 |     # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic1` usually return `self` at runtime"
    |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

The rule recognizes generic bases without validating the type-variable declarations.

```pyi
T = TypeVar("T")
P = ParamSpec()
Ts = TypeVarTuple("foo")
```

```pyi
class Generic2(Generic[T]):
    # snapshot: non-self-return-type
    def __new__(cls: type[Generic2]) -> Generic2: ...
    # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic2` usually return `self` at runtime"
    def __enter__(self: Generic2) -> Generic2: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `Generic2` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:217:9
    |
217 |     def __new__(cls: type[Generic2]) -> Generic2: ...
    |         ^^^^^^^
help: Use `Self` as return type
    |
216 |     # snapshot: non-self-return-type
    -     def __new__(cls: type[Generic2]) -> Generic2: ...
217 +     def __new__(cls) -> typing.Self: ...
218 |     # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic2` usually return `self` at runtime"
    |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

```pyi
class Generic3(tuple[*Ts]):
    # snapshot: non-self-return-type
    def __new__(cls: type[Generic3]) -> Generic3: ...
    # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic3` usually return `self` at runtime"
    def __enter__(self: Generic3) -> Generic3: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `Generic3` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:222:9
    |
222 |     def __new__(cls: type[Generic3]) -> Generic3: ...
    |         ^^^^^^^
help: Use `Self` as return type
    |
221 |     # snapshot: non-self-return-type
    -     def __new__(cls: type[Generic3]) -> Generic3: ...
222 +     def __new__(cls) -> typing.Self: ...
223 |     # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic3` usually return `self` at runtime"
    |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

```pyi
class Generic4(collections.abc.Callable[P, ...]):
    # snapshot: non-self-return-type
    def __new__(cls: type[Generic4]) -> Generic4: ...
    # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic4` usually return `self` at runtime"
    def __enter__(self: Generic4) -> Generic4: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `Generic4` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:227:9
    |
227 |     def __new__(cls: type[Generic4]) -> Generic4: ...
    |         ^^^^^^^
help: Use `Self` as return type
    |
226 |     # snapshot: non-self-return-type
    -     def __new__(cls: type[Generic4]) -> Generic4: ...
227 +     def __new__(cls) -> typing.Self: ...
228 |     # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic4` usually return `self` at runtime"
    |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

```pyi
from some_module import PotentialTypeVar
```

```pyi
class Generic5(list[PotentialTypeVar]):
    # snapshot: non-self-return-type
    def __new__(cls: type[Generic5]) -> Generic5: ...
    # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic5` usually return `self` at runtime"
    def __enter__(self: Generic5) -> Generic5: ...
```

```snapshot
error[PYI034]: `__new__` methods in classes like `Generic5` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:233:9
    |
233 |     def __new__(cls: type[Generic5]) -> Generic5: ...
    |         ^^^^^^^
help: Use `Self` as return type
    |
232 |     # snapshot: non-self-return-type
    -     def __new__(cls: type[Generic5]) -> Generic5: ...
233 +     def __new__(cls) -> typing.Self: ...
234 |     # error: 9 [non-self-return-type] "`__enter__` methods in classes like `Generic5` usually return `self` at runtime"
    |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

Metaclasses with uncertain or third-party bases are also left unchanged
([#20781](https://github.com/astral-sh/ruff/issues/20781)).

```pyi
class MetaclassInWhichSelfCannotBeUsed5(type(Protocol)):
    def __new__(
        cls,
        name: str,
        bases: tuple[type[Any], ...],
        attrs: dict[str, Any],
        **kwargs: Any,
    ) -> MetaclassInWhichSelfCannotBeUsed5: ...
```

```pyi
import django.db.models.base
```

```pyi
class MetaclassInWhichSelfCannotBeUsed6(django.db.models.base.ModelBase):
    def __new__(
        cls, name: str, bases: tuple[Any, ...], attrs: dict[str, Any], **kwargs: Any
    ) -> MetaclassInWhichSelfCannotBeUsed6: ...
```

```pyi
class MetaclassInWhichSelfCannotBeUsed7(django.db.models.base.ModelBase):
    def __new__(
        cls,
        /,
        name: str,
        bases: tuple[object, ...],
        attrs: dict[str, object],
        **kwds: object,
    ) -> MetaclassInWhichSelfCannotBeUsed7: ...
```

```pyi
class MetaclassInWhichSelfCannotBeUsed8(django.db.models.base.ModelBase):
    def __new__(
        cls, name: builtins.str, bases: tuple, attributes: dict, /, **kw
    ) -> MetaclassInWhichSelfCannotBeUsed8: ...
```

```pyi
class StubInPlaceOperationReturningOtherType:
    def __iadd__(self, other: int) -> int: ...
```

The fix removes the receiver annotation and its parentheses, preserving any default value.

<!-- fmt:off -->

```pyi
class ParenthesizedSelfAnnotation:
    # snapshot: non-self-return-type
    def __enter__(self: (ParenthesizedSelfAnnotation) = ...) -> ParenthesizedSelfAnnotation: ...
    # snapshot: non-self-return-type
    def __iadd__(self: ((ParenthesizedSelfAnnotation)), other: int) -> ParenthesizedSelfAnnotation: ...
```

```snapshot
error[PYI034]: `__enter__` methods in classes like `ParenthesizedSelfAnnotation` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:266:9
    |
266 |     def __enter__(self: (ParenthesizedSelfAnnotation) = ...) -> ParenthesizedSelfAnnotation: ...
    |         ^^^^^^^^^
help: Use `Self` as return type
    |
265 |     # snapshot: non-self-return-type
    -     def __enter__(self: (ParenthesizedSelfAnnotation) = ...) -> ParenthesizedSelfAnnotation: ...
266 +     def __enter__(self = ...) -> typing.Self: ...
267 |     # snapshot: non-self-return-type
    |
note: This is an unsafe fix and may change runtime behavior


error[PYI034]: `__iadd__` methods in classes like `ParenthesizedSelfAnnotation` usually return `self` at runtime
   --> src/mdtest_snippet.pyi:268:9
    |
268 |     def __iadd__(self: ((ParenthesizedSelfAnnotation)), other: int) -> ParenthesizedSelfAnnotation: ...
    |         ^^^^^^^^
help: Use `Self` as return type
    |
267 |     # snapshot: non-self-return-type
    -     def __iadd__(self: ((ParenthesizedSelfAnnotation)), other: int) -> ParenthesizedSelfAnnotation: ...
268 +     def __iadd__(self, other: int) -> typing.Self: ...
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
