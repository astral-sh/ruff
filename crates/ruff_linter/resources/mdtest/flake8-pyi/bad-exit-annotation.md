# `bad-exit-annotation` (`PYI036`)

```toml
target-version = "py315"
lint.select = ["PYI036"]
```

## Context manager exit signatures

`__exit__` and `__aexit__` accept the exception type, exception instance, and traceback, or a
compatible `*args` parameter. Their annotations may use `object`, `Unused`, or the appropriate
optional exception and traceback types. Additional parameters need defaults.

```pyi
import builtins
import types
import typing
from collections.abc import Awaitable
from types import TracebackType
from typing import Any, Type, overload

import _typeshed
import typing_extensions
from _typeshed import Unused
```

```pyi
class GoodOne:
    def __exit__(self, *args: object) -> None: ...
    async def __aexit__(self, *args) -> str: ...

class GoodTwo:
    def __exit__(
        self, typ: type[builtins.BaseException] | None, *args: builtins.object
    ) -> bool | None: ...
    async def __aexit__(
        self, /, typ: Type[BaseException] | None, *args: object, **kwargs
    ) -> bool: ...

class GoodThree:
    def __exit__(
        self,
        __typ: typing.Type[BaseException] | None,
        exc: BaseException | None,
        *args: object,
    ) -> None: ...
    async def __aexit__(
        self,
        typ: typing_extensions.Type[BaseException] | None,
        __exc: BaseException | None,
        *args: object,
    ) -> None: ...
```

```pyi
class GoodFour:
    def __exit__(
        self,
        typ: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
    ) -> None: ...
    async def __aexit__(
        self,
        typ: type[BaseException] | None,
        exc: BaseException | None,
        tb: types.TracebackType | None,
        *args: list[None],
    ) -> None: ...

class GoodFive:
    def __exit__(
        self,
        typ: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
        weird_extra_arg: int = ...,
        *args: int,
        **kwargs: str,
    ) -> None: ...
    async def __aexit__(
        self,
        typ: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
    ) -> Awaitable[None]: ...

class GoodSix:
    def __exit__(self, typ: object, exc: builtins.object, tb: object) -> None: ...
    async def __aexit__(
        self, typ: object, exc: object, tb: builtins.object
    ) -> None: ...
```

```pyi
class GoodSeven:
    def __exit__(self, *args: Unused) -> bool: ...
    async def __aexit__(
        self, typ: Type[BaseException] | None, *args: _typeshed.Unused
    ) -> Awaitable[None]: ...

class GoodEight:
    def __exit__(
        self,
        __typ: typing.Type[BaseException] | None,
        exc: BaseException | None,
        *args: _typeshed.Unused,
    ) -> bool: ...
    async def __aexit__(
        self,
        typ: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
        weird_extra_arg: int = ...,
        *args: Unused,
        **kwargs: Unused,
    ) -> Awaitable[None]: ...

class GoodNine:
    def __exit__(
        self,
        __typ: typing.Union[typing.Type[BaseException], None],
        exc: typing.Union[BaseException, None],
        *args: _typeshed.Unused,
    ) -> bool: ...
    async def __aexit__(
        self,
        typ: typing.Union[typing.Type[BaseException], None],
        exc: typing.Union[BaseException, None],
        tb: typing.Union[TracebackType, None],
        weird_extra_arg: int = ...,
        *args: Unused,
        **kwargs: Unused,
    ) -> Awaitable[None]: ...

class GoodTen:
    def __exit__(
        self,
        __typ: typing.Optional[typing.Type[BaseException]],
        exc: typing.Optional[BaseException],
        *args: _typeshed.Unused,
    ) -> bool: ...
    async def __aexit__(
        self,
        typ: typing.Optional[typing.Type[BaseException]],
        exc: typing.Optional[BaseException],
        tb: typing.Optional[TracebackType],
        weird_extra_arg: int = ...,
        *args: Unused,
        **kwargs: Unused,
    ) -> Awaitable[None]: ...
```

Ruff reports incompatible annotations, missing arguments, and required extra parameters. An invalid
star-args annotation can be replaced safely with `object`.

<!-- fmt:off -->

```pyi
class BadOne:
    # snapshot: bad-exit-annotation
    def __exit__(self, *args: Any) -> None: ... # PYI036: Bad star-args annotation
    # snapshot: bad-exit-annotation
    async def __aexit__(self) -> None: ...
```

```snapshot
error[PYI036]: Star-args in `__exit__` should be annotated with `object`
   --> src/mdtest_snippet.pyi:131:31
    |
131 |     def __exit__(self, *args: Any) -> None: ... # PYI036: Bad star-args annotation
    |                               ^^^
help: Annotate star-args with `object`
    |
130 |     # snapshot: bad-exit-annotation
    -     def __exit__(self, *args: Any) -> None: ... # PYI036: Bad star-args annotation
131 +     def __exit__(self, *args: object) -> None: ... # PYI036: Bad star-args annotation
132 |     # snapshot: bad-exit-annotation
    |


error[PYI036]: If there are no star-args, `__aexit__` should have at least 3 non-keyword-only args (excluding `self`)
   --> src/mdtest_snippet.pyi:133:24
    |
133 |     async def __aexit__(self) -> None: ...
    |                        ^^^^^^
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadTwo:
    # snapshot: bad-exit-annotation
    def __exit__(self, typ, exc, tb, weird_extra_arg) -> None: ...
    # snapshot: bad-exit-annotation
    # error: 66 [bad-exit-annotation] "All keyword-only arguments in `__aexit__` must have a default value"
    async def __aexit__(self, typ, exc, tb, *, weird_extra_arg1, weird_extra_arg2) -> None: ...# PYI036: kwargs must have default
```

```snapshot
error[PYI036]: All arguments after the first four in `__exit__` must have a default value
   --> src/mdtest_snippet.pyi:136:38
    |
136 |     def __exit__(self, typ, exc, tb, weird_extra_arg) -> None: ...
    |                                      ^^^^^^^^^^^^^^^


error[PYI036]: All keyword-only arguments in `__aexit__` must have a default value
   --> src/mdtest_snippet.pyi:139:48
    |
139 |     async def __aexit__(self, typ, exc, tb, *, weird_extra_arg1, weird_extra_arg2) -> None: ...# PYI036: kwargs must have default
    |                                                ^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadThree:
    # snapshot: bad-exit-annotation
    def __exit__(self, typ: type[BaseException], exc: BaseException | None, tb: TracebackType | None) -> None: ...
    # snapshot: bad-exit-annotation
    # snapshot: bad-exit-annotation
    async def __aexit__(self, __typ: type[BaseException] | None, __exc: BaseException, __tb: TracebackType) -> bool | None: ...
```

```snapshot
error[PYI036]: The first argument in `__exit__` should be annotated with `object` or `type[BaseException] | None`
   --> src/mdtest_snippet.pyi:142:29
    |
142 |     def __exit__(self, typ: type[BaseException], exc: BaseException | None, tb: TracebackType | None) -> None: ...
    |                             ^^^^^^^^^^^^^^^^^^^


error[PYI036]: The second argument in `__aexit__` should be annotated with `object` or `BaseException | None`
   --> src/mdtest_snippet.pyi:145:73
    |
145 |     async def __aexit__(self, __typ: type[BaseException] | None, __exc: BaseException, __tb: TracebackType) -> bool | None: ...
    |                                                                         ^^^^^^^^^^^^^


error[PYI036]: The third argument in `__aexit__` should be annotated with `object` or `types.TracebackType | None`
   --> src/mdtest_snippet.pyi:145:94
    |
145 |     async def __aexit__(self, __typ: type[BaseException] | None, __exc: BaseException, __tb: TracebackType) -> bool | None: ...
    |                                                                                              ^^^^^^^^^^^^^
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadFour:
    # snapshot: bad-exit-annotation
    def __exit__(self, typ: typing.Optional[type[BaseException]], exc: typing.Union[BaseException, None], tb: TracebackType) -> None: ...
    # error: 101 [bad-exit-annotation] "The third argument in `__aexit__` should be annotated with `object` or `types.TracebackType | None`"
    async def __aexit__(self, __typ: type[BaseException] | None, __exc: BaseException | None, __tb: typing.Union[TracebackType, None, int]) -> bool | None: ...
```

```snapshot
error[PYI036]: The third argument in `__exit__` should be annotated with `object` or `types.TracebackType | None`
   --> src/mdtest_snippet.pyi:148:111
    |
148 |     def __exit__(self, typ: typing.Optional[type[BaseException]], exc: typing.Union[BaseException, None], tb: TracebackType) -> None:…
    |                                                                                                               ^^^^^^^^^^^^^
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadFive:
    # error: 29 [bad-exit-annotation] "The first argument in `__exit__` should be annotated with `object` or `type[BaseException] | None`"
    # snapshot: bad-exit-annotation
    def __exit__(self, typ: BaseException | None, *args: list[str]) -> bool: ... # PYI036: Bad star-args annotation
    # snapshot: bad-exit-annotation
    async def __aexit__(self, /, typ: type[BaseException] | None, *args: Any) -> Awaitable[None]: ... # PYI036: Bad star-args annotation
```

```snapshot
error[PYI036]: Star-args in `__exit__` should be annotated with `object`
   --> src/mdtest_snippet.pyi:154:58
    |
154 |     def __exit__(self, typ: BaseException | None, *args: list[str]) -> bool: ... # PYI036: Bad star-args annotation
    |                                                          ^^^^^^^^^
help: Annotate star-args with `object`
    |
153 |     # snapshot: bad-exit-annotation
    -     def __exit__(self, typ: BaseException | None, *args: list[str]) -> bool: ... # PYI036: Bad star-args annotation
154 +     def __exit__(self, typ: BaseException | None, *args: object) -> bool: ... # PYI036: Bad star-args annotation
155 |     # snapshot: bad-exit-annotation
    |


error[PYI036]: Star-args in `__aexit__` should be annotated with `object`
   --> src/mdtest_snippet.pyi:156:74
    |
156 |     async def __aexit__(self, /, typ: type[BaseException] | None, *args: Any) -> Awaitable[None]: ... # PYI036: Bad star-args annotat…
    |                                                                          ^^^
help: Annotate star-args with `object`
    |
155 |     # snapshot: bad-exit-annotation
    -     async def __aexit__(self, /, typ: type[BaseException] | None, *args: Any) -> Awaitable[None]: ... # PYI036: Bad star-args annotation
156 +     async def __aexit__(self, /, typ: type[BaseException] | None, *args: object) -> Awaitable[None]: ... # PYI036: Bad star-args annotation
157 | class BadSix:
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class BadSix:
    # error: 38 [bad-exit-annotation] "All arguments after the first four in `__exit__` must have a default value"
    def __exit__(self, typ, exc, tb, weird_extra_arg, extra_arg2 = None) -> None: ...
    # error: 48 [bad-exit-annotation] "All keyword-only arguments in `__aexit__` must have a default value"
    async def __aexit__(self, typ, exc, tb, *, weird_extra_arg) -> None: ...
```

<!-- fmt:on -->

An alias for the builtin `type` and positional-only exit signatures are accepted. Incorrect
exception or traceback annotations are still reported on positional-only parameters.

```pyi
def isolated_scope():
    from builtins import type as Type

    class ShouldNotError:
        def __exit__(
            self,
            typ: Type[BaseException] | None,
            exc: BaseException | None,
            tb: TracebackType | None,
        ) -> None: ...
```

```pyi
class AllPositionalOnlyArgs:
    def __exit__(
        self,
        typ: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
        /,
    ) -> None: ...
    async def __aexit__(
        self,
        typ: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
        /,
    ) -> None: ...
```

<!-- fmt:off -->

```pyi
class BadAllPositionalOnlyArgs:
    # error: 29 [bad-exit-annotation] "The first argument in `__exit__` should be annotated with `object` or `type[BaseException] | None`"
    def __exit__(self, typ: type[Exception] | None, exc: BaseException | None, tb: TracebackType | None, /) -> None: ...
    # error: 95 [bad-exit-annotation] "The third argument in `__aexit__` should be annotated with `object` or `types.TracebackType | None`"
    async def __aexit__(self, typ: type[BaseException] | None, exc: BaseException | None, tb: TracebackType, /) -> None: ...
```

<!-- fmt:on -->

Free functions named `__exit__` or `__aexit__` are not checked.

```pyi
def __exit__(self, *args: bool) -> None: ...
async def __aexit__(self, *, go_crazy: bytes) -> list[str]: ...
```

Overloads describing the exception and no-exception cases are accepted. Unusual overload sets are
left to type checkers when Ruff cannot compare their signatures reliably.

```pyi
class AcceptableOverload1:
    @overload
    def __exit__(self, exc_typ: None, exc: None, exc_tb: None) -> None: ...
    @overload
    def __exit__(
        self, exc_typ: type[BaseException], exc: BaseException, exc_tb: TracebackType
    ) -> None: ...
```

```pyi
# Using `object` or `Unused` in an overload definition is kinda strange,
# but let's allow it to be on the safe side
class AcceptableOverload2:
    @overload
    def __exit__(self, exc_typ: None, exc: None, exc_tb: object) -> None: ...
    @overload
    def __exit__(self, exc_typ: Unused, exc: BaseException, exc_tb: object) -> None: ...
```

```pyi
class AcceptableOverload3:
    # Just ignore any overloads that don't have exactly 3 annotated non-self parameters.
    # We don't have the ability (yet) to do arbitrary checking
    # of whether one function definition is a subtype of another...
    @overload
    def __exit__(
        self, exc_typ: bool, exc: bool, exc_tb: bool, weird_extra_arg: bool
    ) -> None: ...
    @overload
    def __exit__(self, *args: object) -> None: ...
    @overload
    async def __aexit__(
        self, exc_typ: bool, /, exc: bool, exc_tb: bool, *, keyword_only: str
    ) -> None: ...
    @overload
    async def __aexit__(self, *args: object) -> None: ...
```

```pyi
class AcceptableOverload4:
    # Same as above
    @overload
    def __exit__(
        self,
        exc_typ: type[Exception],
        exc: type[Exception],
        exc_tb: types.TracebackType,
    ) -> None: ...
    @overload
    def __exit__(self, *args: object) -> None: ...
    @overload
    async def __aexit__(
        self,
        exc_typ: type[Exception],
        exc: type[Exception],
        exc_tb: types.TracebackType,
        *,
        extra: str = "foo",
    ) -> None: ...
    @overload
    async def __aexit__(self, exc_typ: None, exc: None, tb: None) -> None: ...
```

```pyi
class StrangeNumberOfOverloads:
    # Only one overload? Type checkers will emit an error, but we should just ignore it
    @overload
    def __exit__(self, exc_typ: bool, exc: bool, tb: bool) -> None: ...
    # More than two overloads? Anything could be going on; again, just ignore all the overloads
    @overload
    async def __aexit__(self, arg: bool) -> None: ...
    @overload
    async def __aexit__(self, arg: None, arg2: None, arg3: None) -> None: ...
    @overload
    async def __aexit__(self, arg: bool, arg2: bool, arg3: bool) -> None: ...
```

```pyi
# TODO: maybe we should emit an error on this one as well?
class BizarreAsyncSyncOverloadMismatch:
    @overload
    def __exit__(self, exc_typ: bool, exc: bool, tb: bool) -> None: ...
    @overload
    async def __exit__(self, exc_typ: bool, exc: bool, tb: bool) -> None: ...
```

When two overloads have comparable signatures, Ruff reports incompatible exception annotations.

<!-- fmt:off -->

```pyi
class UnacceptableOverload1:
    @overload
    def __exit__(self, exc_typ: None, exc: None, tb: None) -> None: ...  # Okay
    @overload
    # snapshot: bad-exit-annotation
    def __exit__(self, exc_typ: Exception, exc: Exception, tb: TracebackType) -> None: ...
```

```snapshot
error[PYI036]: Annotations for a three-argument `__exit__` overload (excluding `self`) should either be `None, None, None` or `type[BaseException], BaseException, types.TracebackType`
   --> src/mdtest_snippet.pyi:268:17
    |
268 |     def __exit__(self, exc_typ: Exception, exc: Exception, tb: TracebackType) -> None: ...
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

<!-- fmt:off -->

```pyi
class UnacceptableOverload2:
    @overload
    # error: 17 [bad-exit-annotation] "Annotations for a three-argument `__exit__` overload (excluding `self`) should either be `None, None, None` or `type[BaseException], BaseException, types.TracebackType`"
    def __exit__(self, exc_typ: type[BaseException] | None, exc: None, tb: None) -> None: ...
    @overload
    # error: 17 [bad-exit-annotation] "Annotations for a three-argument `__exit__` overload (excluding `self`) should either be `None, None, None` or `type[BaseException], BaseException, types.TracebackType`"
    def __exit__(self, exc_typ: object, exc: Exception, tb: builtins.TracebackType) -> None: ...
```

<!-- fmt:on -->
