# Blank lines inside stub suites

These examples are based on [typeshed](https://github.com/python/typeshed) and
[Black's rules for blank lines in stubs](https://github.com/psf/black/blob/c160e4b7ce30c661ac4f2dfa5038becf1b8c5c33/src/black/lines.py#L576-L744).

## Definitions inside an `if` statement

Inside an `if` statement, a class with an ellipsis body can immediately precede a
variable or a type alias. We keep the blank lines around classes that define methods.

In preview, we insert a blank line before a decorated class here, just as we do
[at module scope](top_level.md#decorators).

```pyi
import sys
from typing import Self, TypeAlias, final

if sys.version_info >= (3, 8):
    class InnerClass1: ...

    class InnerClass2:
        def a(self): ...

    class InnerClass3:
        def a(self): ...

    class InnerClass4: ...
    details: int
    def f1(self, hresult: int, text: str | None, detail: int) -> None: ...
    details: int
    def f2(self, hresult: int, text: str | None, detail: int) -> None: ...
    @final
    class DecoratorInsteadOfEmptyLine: ...

    def open(device: str) -> None: ...

    # oss_mixer_device return type
    def openmixer(device: str = ...) -> None: ...
    def open2(device: str) -> None: ...
    # oss_mixer_device2 return type
    def openmixer2(device: str = ...) -> None: ...

else:
    class Slice1: ...
    _Slice1: TypeAlias = Slice1

    class Slice2: ...
    _Slice2: TypeAlias = Slice2
```

```snapshot
--- preview
import sys
from typing import Self, TypeAlias, final

if sys.version_info >= (3, 8):
    class InnerClass1: ...

    class InnerClass2:
        def a(self): ...

    class InnerClass3:
        def a(self): ...

    class InnerClass4: ...
    details: int
    def f1(self, hresult: int, text: str | None, detail: int) -> None: ...
    details: int
    def f2(self, hresult: int, text: str | None, detail: int) -> None: ...

    @final
    class DecoratorInsteadOfEmptyLine: ...

    def open(device: str) -> None: ...

    # oss_mixer_device return type
    def openmixer(device: str = ...) -> None: ...
    def open2(device: str) -> None: ...
    # oss_mixer_device2 return type
    def openmixer2(device: str = ...) -> None: ...

else:
    class Slice1: ...
    _Slice1: TypeAlias = Slice1

    class Slice2: ...
    _Slice2: TypeAlias = Slice2
```

## Methods

A method with a multiline signature can immediately precede another method if its body
is an ellipsis. We keep blank lines after methods with implementations.

```pyi
class NoEmptyLinesBetweenFunctions:
    def multi_line_but_only_ellipsis(
        self,
        mandatory_release: float | None,
    ) -> None: ...
    def only_ellipsis1(self) -> float: ...
    def only_ellipsis2(self) -> float | None: ...
    def has_impl1(self):
        print(self)
        return 1

    def has_impl2(self):
        print(self)
        return 2

    def no_impl4(self): ...
```

## Fields

A field can span several lines without introducing blank lines around it.

```pyi
class NoEmptyLinesBetweenField:
    field1: int
    field2: (
        # type
        int
    )
    field3 = 3
    field4 = (
        1,
        2,
    )
    field5 = 5
```

Fields and methods can also alternate without blank lines between them.

```pyi
class FieldAndFunctionsWithOptionalEmptyLines:
    details1: int
    def f1(self, hresult: int, text: str | None, detail: int) -> None: ...
    details2: int
    def f2(self, hresult: int, text: str | None, detail: int) -> None: ...
    details3: int
```

## Nested classes with ellipsis bodies

We separate nested classes from a following method with a blank line. A field can
immediately follow the last class in a group, as `field` does here.

```pyi
class NewlinesBetweenStubInnerClasses:
    def f1(self): ...

    class InnerClass1: ...
    class InnerClass2: ...

    def f2(self): ...

    class InnerClass3: ...
    class InnerClass4: ...
    field = 1

    class InnerClass3: ...
    class InnerClass4: ...

    def f3(self): ...
    @final
    class DecoratorInsteadOfEmptyLine: ...

    @final
    class DecoratorStillEmptyLine: ...
```

```snapshot
--- preview
class NewlinesBetweenStubInnerClasses:
    def f1(self): ...

    class InnerClass1: ...
    class InnerClass2: ...

    def f2(self): ...

    class InnerClass3: ...
    class InnerClass4: ...
    field = 1

    class InnerClass3: ...
    class InnerClass4: ...

    def f3(self): ...

    @final
    class DecoratorInsteadOfEmptyLine: ...

    @final
    class DecoratorStillEmptyLine: ...
```

## Nested classes that define methods

We insert a blank line after a class that defines a method even when the next statement
is a field declaration or a call.

```pyi
class NewlinesBetweenInnerClasses:
    class InnerClass1: ...

    class InnerClass2:
        def a(self): ...

    class InnerClass3:
        def a(self): ...

    class InnerClass4: ...

    class InnerClass5:
        def a(self): ...
    field1 = 1

    class InnerClass6:
        def a(self): ...

    def f1(self): ...

    class InnerClass7:
        def a(self): ...
    print("hi")

    class InnerClass8:
        def a(self): ...
```

```snapshot
class NewlinesBetweenInnerClasses:
    class InnerClass1: ...

    class InnerClass2:
        def a(self): ...

    class InnerClass3:
        def a(self): ...

    class InnerClass4: ...

    class InnerClass5:
        def a(self): ...

    field1 = 1

    class InnerClass6:
        def a(self): ...

    def f1(self): ...

    class InnerClass7:
        def a(self): ...

    print("hi")

    class InnerClass8:
        def a(self): ...
```

## Conditional method definitions

In preview, we insert a blank line before `else` when the `if` branch ends with a method
definition. This applies to both `fromtimestamp` and `now`.

```pyi
class ComplexStatements:
    # didn't match the name in the C implementation,
    # meaning it is only *safe* to pass it as a keyword argument on 3.12+
    if sys.version_info >= (3, 12):
        @classmethod
        def fromtimestamp(cls, timestamp: float, tz: float | None = ...) -> Self: ...
    else:
        @classmethod
        def fromtimestamp(cls, __timestamp: float, tz: float | None = ...) -> Self: ...

    @classmethod
    def utcfromtimestamp(cls, __t: float) -> Self: ...
    if sys.version_info >= (3, 8):
        @classmethod
        def now(cls, tz: float | None = None) -> Self: ...
    else:
        @classmethod
        def now(cls, tz: None = None) -> Self: ...
        @classmethod
        def now2(cls, tz: float) -> Self: ...

    @classmethod
    def utcnow(cls) -> Self: ...
```

```snapshot
--- preview
class ComplexStatements:
    # didn't match the name in the C implementation,
    # meaning it is only *safe* to pass it as a keyword argument on 3.12+
    if sys.version_info >= (3, 12):
        @classmethod
        def fromtimestamp(cls, timestamp: float, tz: float | None = ...) -> Self: ...

    else:
        @classmethod
        def fromtimestamp(cls, __timestamp: float, tz: float | None = ...) -> Self: ...

    @classmethod
    def utcfromtimestamp(cls, __t: float) -> Self: ...
    if sys.version_info >= (3, 8):
        @classmethod
        def now(cls, tz: float | None = None) -> Self: ...

    else:
        @classmethod
        def now(cls, tz: None = None) -> Self: ...
        @classmethod
        def now2(cls, tz: float) -> Self: ...

    @classmethod
    def utcnow(cls) -> Self: ...
```

## Returning to an outer suite

The statement before each of `f1` and `f2` is a class definition. We keep the blank line
after that class regardless of whether the innermost class ends with a field or a method
([Black #3861](https://github.com/psf/black/issues/3861)).

```pyi
import sys


class OuterClassOrOtherSuite:
    class Nested11:
        class Nested12:
            assignment = 1
            def function_definition(self): ...

    def f1(self) -> str: ...

    class Nested21:
        class Nested22:
            def function_definition(self): ...
            assignment = 1

    def f2(self) -> str: ...
```

```snapshot
import sys

class OuterClassOrOtherSuite:
    class Nested11:
        class Nested12:
            assignment = 1
            def function_definition(self): ...

    def f1(self) -> str: ...

    class Nested21:
        class Nested22:
            def function_definition(self): ...
            assignment = 1

    def f2(self) -> str: ...
```

We also preserve the blank line before each function when it follows a nested `if` statement.

```pyi
if sys.version_info > (3, 7):
    if sys.platform == "win32":
        assignment = 1
        def function_definition(self): ...

    def f1(self) -> str: ...
    if sys.platform != "win32":
        def function_definition(self): ...
        assignment = 1

    def f2(self) -> str: ...
```
