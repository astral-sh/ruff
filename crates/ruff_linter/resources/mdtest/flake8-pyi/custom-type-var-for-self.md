# `custom-type-var-for-self` (`PYI019`)

```toml
target-version = "py315"
lint.select = ["PYI019"]
lint.pep8-naming.classmethod-decorators = ["foo_classmethod"]
```

## Method type parameter

An instance method that uses the same custom type parameter for `self` and its return type can use
`typing.Self` instead.

```pyi
import typing

class F:
    # snapshot: custom-type-var-for-self
    def m[S](self: S) -> S: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
 --> src/mdtest_snippet.pyi:5:10
  |
5 |     def m[S](self: S) -> S: ...
  |          ^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
  |
4 |     # snapshot: custom-type-var-for-self
  -     def m[S](self: S) -> S: ...
5 +     def m(self) -> typing.Self: ...
  |
```

## Shared type variables and method signatures

A method can use `Self` when a custom type variable annotates both its receiver and return value. The fix removes the receiver annotation and updates the return annotation. Other methods may continue to use the same type variable.

```pyi
from typing import TypeVar, Self, Type

_S = TypeVar("_S", bound=BadClass)
_S2 = TypeVar("_S2", BadClass, GoodClass)

class BadClass:
    # snapshot: custom-type-var-for-self
    def __new__(cls: type[_S], *args: str, **kwargs: int) -> _S: ...  # PYI019

    # snapshot: custom-type-var-for-self
    def bad_instance_method(self: _S, arg: bytes) -> _S: ...  # PYI019
    @classmethod
    # snapshot: custom-type-var-for-self
    def bad_class_method(cls: type[_S], arg: int) -> _S: ...  # PYI019
    @classmethod
    # snapshot: custom-type-var-for-self
    def bad_posonly_class_method(cls: type[_S], /) -> _S: ...  # PYI019
    @classmethod
    def excluded_edge_case(cls: Type[_S], arg: int) -> _S: ...  # Ok

class GoodClass:
    def __new__(cls: type[Self], *args: list[int], **kwargs: set[str]) -> Self: ...
    def good_instance_method_1(self: Self, arg: bytes) -> Self: ...
    def good_instance_method_2(self, arg1: _S2, arg2: _S2) -> _S2: ...
    @classmethod
    def good_cls_method_1(cls: type[Self], arg: int) -> Self: ...
    @classmethod
    def good_cls_method_2(cls, arg1: _S, arg2: _S) -> _S: ...
    @staticmethod
    def static_method(arg1: _S) -> _S: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `_S`
 --> src/mdtest_snippet.pyi:8:16
  |
8 |     def __new__(cls: type[_S], *args: str, **kwargs: int) -> _S: ...  # PYI019
  |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
  |
7 |     # snapshot: custom-type-var-for-self
  -     def __new__(cls: type[_S], *args: str, **kwargs: int) -> _S: ...  # PYI019
8 +     def __new__(cls, *args: str, **kwargs: int) -> Self: ...  # PYI019
9 |
  |


error[PYI019]: Use `Self` instead of custom TypeVar `_S`
  --> src/mdtest_snippet.pyi:11:28
   |
11 |     def bad_instance_method(self: _S, arg: bytes) -> _S: ...  # PYI019
   |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
   |
10 |     # snapshot: custom-type-var-for-self
   -     def bad_instance_method(self: _S, arg: bytes) -> _S: ...  # PYI019
11 +     def bad_instance_method(self, arg: bytes) -> Self: ...  # PYI019
12 |     @classmethod
   |


error[PYI019]: Use `Self` instead of custom TypeVar `_S`
  --> src/mdtest_snippet.pyi:14:25
   |
14 |     def bad_class_method(cls: type[_S], arg: int) -> _S: ...  # PYI019
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
   |
13 |     # snapshot: custom-type-var-for-self
   -     def bad_class_method(cls: type[_S], arg: int) -> _S: ...  # PYI019
14 +     def bad_class_method(cls, arg: int) -> Self: ...  # PYI019
15 |     @classmethod
   |


error[PYI019]: Use `Self` instead of custom TypeVar `_S`
  --> src/mdtest_snippet.pyi:17:33
   |
17 |     def bad_posonly_class_method(cls: type[_S], /) -> _S: ...  # PYI019
   |                                 ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
   |
16 |     # snapshot: custom-type-var-for-self
   -     def bad_posonly_class_method(cls: type[_S], /) -> _S: ...  # PYI019
17 +     def bad_posonly_class_method(cls, /) -> Self: ...  # PYI019
18 |     @classmethod
   |
```

PEP 695 method type parameters are removed when replacing them with `Self`. Other type parameters and uses outside the method remain intact.

<!-- fmt:off -->

```pyi
_S695 = TypeVar("_S695", bound="PEP695Fix")

class PEP695Fix:
    # snapshot: custom-type-var-for-self
    def __new__[S: PEP695Fix](cls: type[S]) -> S: ...

    # snapshot: custom-type-var-for-self
    def __init_subclass__[S](cls: type[S]) -> S: ...

    # snapshot: custom-type-var-for-self
    def __neg__[S: PEP695Fix](self: S) -> S: ...

    # snapshot: custom-type-var-for-self
    def __pos__[S](self: S) -> S: ...

    # snapshot: custom-type-var-for-self
    def __add__[S: PEP695Fix](self: S, other: S) -> S: ...

    # snapshot: custom-type-var-for-self
    def __sub__[S](self: S, other: S) -> S: ...

    @classmethod
    # snapshot: custom-type-var-for-self
    def class_method_bound[S: PEP695Fix](cls: type[S]) -> S: ...

    @classmethod
    # error: 29 [custom-type-var-for-self] "Use `Self` instead of custom TypeVar `S`"
    def class_method_unbound[S](cls: type[S]) -> S: ...

    # error: 30 [custom-type-var-for-self] "Use `Self` instead of custom TypeVar `S`"
    def instance_method_bound[S: PEP695Fix](self: S) -> S: ...

    # error: 32 [custom-type-var-for-self] "Use `Self` instead of custom TypeVar `S`"
    def instance_method_unbound[S](self: S) -> S: ...

    # error: 53 [custom-type-var-for-self] "Use `Self` instead of custom TypeVar `S`"
    def instance_method_bound_with_another_parameter[S: PEP695Fix](self: S, other: S) -> S: ...

    # error: 55 [custom-type-var-for-self] "Use `Self` instead of custom TypeVar `S`"
    def instance_method_unbound_with_another_parameter[S](self: S, other: S) -> S: ...

    # snapshot: custom-type-var-for-self
    def multiple_type_vars[S, *Ts, T](self: S, other: S, /, *args: *Ts, a: T, b: list[T]) -> S: ...

    # snapshot: custom-type-var-for-self
    def mixing_old_and_new_style_type_vars[T](self: _S695, a: T, b: T) -> _S695: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:35:16
   |
35 |     def __new__[S: PEP695Fix](cls: type[S]) -> S: ...
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
34 |     # snapshot: custom-type-var-for-self
   -     def __new__[S: PEP695Fix](cls: type[S]) -> S: ...
35 +     def __new__(cls) -> Self: ...
36 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:38:26
   |
38 |     def __init_subclass__[S](cls: type[S]) -> S: ...
   |                          ^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
37 |     # snapshot: custom-type-var-for-self
   -     def __init_subclass__[S](cls: type[S]) -> S: ...
38 +     def __init_subclass__(cls) -> Self: ...
39 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:41:16
   |
41 |     def __neg__[S: PEP695Fix](self: S) -> S: ...
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
40 |     # snapshot: custom-type-var-for-self
   -     def __neg__[S: PEP695Fix](self: S) -> S: ...
41 +     def __neg__(self) -> Self: ...
42 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:44:16
   |
44 |     def __pos__[S](self: S) -> S: ...
   |                ^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
43 |     # snapshot: custom-type-var-for-self
   -     def __pos__[S](self: S) -> S: ...
44 +     def __pos__(self) -> Self: ...
45 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:47:16
   |
47 |     def __add__[S: PEP695Fix](self: S, other: S) -> S: ...
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
46 |     # snapshot: custom-type-var-for-self
   -     def __add__[S: PEP695Fix](self: S, other: S) -> S: ...
47 +     def __add__(self, other: Self) -> Self: ...
48 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:50:16
   |
50 |     def __sub__[S](self: S, other: S) -> S: ...
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
49 |     # snapshot: custom-type-var-for-self
   -     def __sub__[S](self: S, other: S) -> S: ...
50 +     def __sub__(self, other: Self) -> Self: ...
51 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:54:27
   |
54 |     def class_method_bound[S: PEP695Fix](cls: type[S]) -> S: ...
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
53 |     # snapshot: custom-type-var-for-self
   -     def class_method_bound[S: PEP695Fix](cls: type[S]) -> S: ...
54 +     def class_method_bound(cls) -> Self: ...
55 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:73:27
   |
73 |     def multiple_type_vars[S, *Ts, T](self: S, other: S, /, *args: *Ts, a: T, b: list[T]) -> S: ...
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
72 |     # snapshot: custom-type-var-for-self
   -     def multiple_type_vars[S, *Ts, T](self: S, other: S, /, *args: *Ts, a: T, b: list[T]) -> S: ...
73 +     def multiple_type_vars[*Ts, T](self, other: Self, /, *args: *Ts, a: T, b: list[T]) -> Self: ...
74 |
   |


error[PYI019]: Use `Self` instead of custom TypeVar `_S695`
  --> src/mdtest_snippet.pyi:76:43
   |
76 |     def mixing_old_and_new_style_type_vars[T](self: _S695, a: T, b: T) -> _S695: ...
   |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S695` with `Self`
   |
75 |     # snapshot: custom-type-var-for-self
   -     def mixing_old_and_new_style_type_vars[T](self: _S695, a: T, b: T) -> _S695: ...
76 +     def mixing_old_and_new_style_type_vars[T](self, a: T, b: T) -> Self: ...
77 | class PEP695Again:
   |
```

<!-- fmt:on -->

Nested uses of the receiver type variable are updated too. A comment inside a removed annotation makes the fix unsafe; a comment outside the edit remains intact and the fix stays safe.

<!-- fmt:off -->

```pyi
class PEP695Again:
    # snapshot: custom-type-var-for-self
    def mixing_and_nested[T](self: _S695, a: list[_S695], b: dict[_S695, str | T | set[_S695]]) -> _S695: ...
    def also_uses_s695_but_should_not_be_edited(self, v: set[tuple[_S695]]) -> _S695: ...

    @classmethod
    # snapshot: custom-type-var-for-self
    def comment_in_fix_range[T, S](
        cls: type[  # Lorem ipsum
            S
        ],
        a: T,
        b: tuple[S, T]
    ) -> S: ...

    # snapshot: custom-type-var-for-self
    def comment_outside_fix_range[T, S](
        self: S,
        a: T,
        b: tuple[
            # Lorem ipsum
            S, T
        ]
    ) -> S: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `_S695`
  --> src/mdtest_snippet.pyi:79:26
   |
79 |     def mixing_and_nested[T](self: _S695, a: list[_S695], b: dict[_S695, str | T | set[_S695]]) -> _S695: ...
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S695` with `Self`
   |
78 |     # snapshot: custom-type-var-for-self
   -     def mixing_and_nested[T](self: _S695, a: list[_S695], b: dict[_S695, str | T | set[_S695]]) -> _S695: ...
79 +     def mixing_and_nested[T](self, a: list[Self], b: dict[Self, str | T | set[Self]]) -> Self: ...
80 |     def also_uses_s695_but_should_not_be_edited(self, v: set[tuple[_S695]]) -> _S695: ...
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:84:29
   |
84 |       def comment_in_fix_range[T, S](
   |  _____________________________^
85 | |         cls: type[  # Lorem ipsum
86 | |             S
87 | |         ],
88 | |         a: T,
89 | |         b: tuple[S, T]
90 | |     ) -> S: ...
   | |__________^
help: Replace TypeVar `S` with `Self`
   |
83 |     # snapshot: custom-type-var-for-self
   -     def comment_in_fix_range[T, S](
   -         cls: type[  # Lorem ipsum
   -             S
   -         ],
84 +     def comment_in_fix_range[T](
85 +         cls,
86 |         a: T,
   -         b: tuple[S, T]
   -     ) -> S: ...
87 +         b: tuple[Self, T]
88 +     ) -> Self: ...
89 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PYI019]: Use `Self` instead of custom TypeVar `S`
   --> src/mdtest_snippet.pyi:93:34
    |
 93 |       def comment_outside_fix_range[T, S](
    |  __________________________________^
 94 | |         self: S,
 95 | |         a: T,
 96 | |         b: tuple[
 97 | |             # Lorem ipsum
 98 | |             S, T
 99 | |         ]
100 | |     ) -> S: ...
    | |__________^
help: Replace TypeVar `S` with `Self`
    |
92  |     # snapshot: custom-type-var-for-self
    -     def comment_outside_fix_range[T, S](
    -         self: S,
93  +     def comment_outside_fix_range[T](
94  +         self,
95  |         a: T,
96  |         b: tuple[
97  |             # Lorem ipsum
    -             S, T
98  +             Self, T
99  |         ]
    -     ) -> S: ...
100 +     ) -> Self: ...
101 | class _NotATypeVar: ...
    |
```

<!-- fmt:on -->

A name that is not a `TypeVar` is accepted here.

```pyi
class _NotATypeVar: ...

class Foo:
    def x(self: _NotATypeVar) -> _NotATypeVar: ...
    @classmethod
    def y(self: type[_NotATypeVar]) -> _NotATypeVar: ...
```

The same replacement applies to string annotations, including signatures that mix quoted and unquoted annotations.

<!-- fmt:off -->

```pyi
from __future__ import annotations

class BadClassWithStringTypeHints:
    # snapshot: custom-type-var-for-self
    def bad_instance_method_with_string_annotations(self: "_S", arg: str) -> "_S": ... # PYI019

    @classmethod
    # snapshot: custom-type-var-for-self
    def bad_class_method_with_string_annotations(cls: "type[_S]") -> "_S": ... # PYI019

    @classmethod
    # snapshot: custom-type-var-for-self
    def bad_class_method_with_mixed_annotations_1(cls: "type[_S]") -> _S: ... # PYI019

    @classmethod
    # snapshot: custom-type-var-for-self
    def bad_class_method_with_mixed_annotations_1(cls: type[_S]) -> "_S": ... # PYI019

class GoodClassWithStringTypeHints:
    @classmethod
    def good_cls_method_with_mixed_annotations(cls: "type[Self]", arg: str) -> Self: ...
    @staticmethod
    def good_static_method_with_string_annotations(arg: "_S") -> "_S": ...
    @classmethod
    def good_class_method_with_args_string_annotations(cls, arg1: "_S", arg2: "_S") -> "_S": ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `_S`
   --> src/mdtest_snippet.pyi:111:52
    |
111 |     def bad_instance_method_with_string_annotations(self: "_S", arg: str) -> "_S": ... # PYI019
    |                                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
    |
110 |     # snapshot: custom-type-var-for-self
    -     def bad_instance_method_with_string_annotations(self: "_S", arg: str) -> "_S": ... # PYI019
111 +     def bad_instance_method_with_string_annotations(self, arg: str) -> "Self": ... # PYI019
112 |
    |


error[PYI019]: Use `Self` instead of custom TypeVar `_S`
   --> src/mdtest_snippet.pyi:115:49
    |
115 |     def bad_class_method_with_string_annotations(cls: "type[_S]") -> "_S": ... # PYI019
    |                                                 ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
    |
114 |     # snapshot: custom-type-var-for-self
    -     def bad_class_method_with_string_annotations(cls: "type[_S]") -> "_S": ... # PYI019
115 +     def bad_class_method_with_string_annotations(cls) -> "Self": ... # PYI019
116 |
    |


error[PYI019]: Use `Self` instead of custom TypeVar `_S`
   --> src/mdtest_snippet.pyi:119:50
    |
119 |     def bad_class_method_with_mixed_annotations_1(cls: "type[_S]") -> _S: ... # PYI019
    |                                                  ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
    |
118 |     # snapshot: custom-type-var-for-self
    -     def bad_class_method_with_mixed_annotations_1(cls: "type[_S]") -> _S: ... # PYI019
119 +     def bad_class_method_with_mixed_annotations_1(cls) -> Self: ... # PYI019
120 |
    |


error[PYI019]: Use `Self` instead of custom TypeVar `_S`
   --> src/mdtest_snippet.pyi:123:50
    |
123 |     def bad_class_method_with_mixed_annotations_1(cls: type[_S]) -> "_S": ... # PYI019
    |                                                  ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_S` with `Self`
    |
122 |     # snapshot: custom-type-var-for-self
    -     def bad_class_method_with_mixed_annotations_1(cls: type[_S]) -> "_S": ... # PYI019
123 +     def bad_class_method_with_mixed_annotations_1(cls) -> "Self": ... # PYI019
124 |
    |
```

<!-- fmt:on -->

## Independent method scopes

The same replacement applies to `__new__`, generic instance methods, and methods recognized through a
configured classmethod decorator. `Self` is already available from `typing` in this module.

```pyi
import builtins
from typing import Self, TypeVar
```

<!-- fmt:off -->

```pyi
class PEP695BadDunderNew[T]:
  # snapshot: custom-type-var-for-self
  def __new__[S](cls: type[S], *args: Any, ** kwargs: Any) -> S: ...  # PYI019


  # snapshot: custom-type-var-for-self
  def generic_instance_method[S](self: S) -> S: ...  # PYI019
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
 --> src/mdtest_snippet.pyi:5:14
  |
5 |   def __new__[S](cls: type[S], *args: Any, ** kwargs: Any) -> S: ...  # PYI019
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
  |
4 |   # snapshot: custom-type-var-for-self
  -   def __new__[S](cls: type[S], *args: Any, ** kwargs: Any) -> S: ...  # PYI019
5 +   def __new__(cls, *args: Any, ** kwargs: Any) -> Self: ...  # PYI019
6 |
  |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
 --> src/mdtest_snippet.pyi:9:30
  |
9 |   def generic_instance_method[S](self: S) -> S: ...  # PYI019
  |                              ^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
8  |   # snapshot: custom-type-var-for-self
   -   def generic_instance_method[S](self: S) -> S: ...  # PYI019
9  +   def generic_instance_method(self) -> Self: ...  # PYI019
10 | class PEP695GoodDunderNew[T]:
   |
```

<!-- fmt:on -->

```pyi
class PEP695GoodDunderNew[T]:
    def __new__(cls, *args: Any, **kwargs: Any) -> Self: ...
```

<!-- fmt:off -->

```pyi
class CustomClassMethod:
   @foo_classmethod
   # snapshot: custom-type-var-for-self
   def foo[S](cls: type[S]) -> S: ...  # PYI019
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:15:11
   |
15 |    def foo[S](cls: type[S]) -> S: ...  # PYI019
   |           ^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
14 |    # snapshot: custom-type-var-for-self
   -    def foo[S](cls: type[S]) -> S: ...  # PYI019
15 +    def foo(cls) -> Self: ...  # PYI019
16 | class InvalidButWeDoNotPanic:
   |
```

<!-- fmt:on -->

```pyi
class InvalidButWeDoNotPanic:
    @classmethod
    # snapshot: custom-type-var-for-self
    def m[S](cls: type[S], /) -> S[int]: ...
    def n(self: S) -> S[int]: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:19:10
   |
19 |     def m[S](cls: type[S], /) -> S[int]: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
18 |     # snapshot: custom-type-var-for-self
   -     def m[S](cls: type[S], /) -> S[int]: ...
19 +     def m(cls, /) -> Self[int]: ...
20 |     def n(self: S) -> S[int]: ...
   |
```

```pyi
class UsesFullyQualifiedType:
    @classmethod
    def m[S](cls: builtins.type[S]) -> S: ...  # False negative (#15821)
```

```pyi
def shadowed_type():
    type = 1
    class A:
        @classmethod
        def m[S](cls: type[S]) -> S: ...  # no error here
```

```pyi
class SubscriptReturnType:
    @classmethod
    # snapshot: custom-type-var-for-self
    def m[S](cls: type[S]) -> type[S]: ...  # PYI019
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:32:10
   |
32 |     def m[S](cls: type[S]) -> type[S]: ...  # PYI019
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
31 |     # snapshot: custom-type-var-for-self
   -     def m[S](cls: type[S]) -> type[S]: ...  # PYI019
32 +     def m(cls) -> type[Self]: ...  # PYI019
33 | class PEP695TypeParameterAtTheVeryEndOfTheList:
   |
```

```pyi
class PEP695TypeParameterAtTheVeryEndOfTheList:
    # snapshot: custom-type-var-for-self
    def f[T, S](self: S) -> S: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:35:10
   |
35 |     def f[T, S](self: S) -> S: ...
   |          ^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
34 |     # snapshot: custom-type-var-for-self
   -     def f[T, S](self: S) -> S: ...
35 +     def f[T](self) -> Self: ...
36 | class SelfNotUsedInReturnAnnotation:
   |
```

```pyi
class SelfNotUsedInReturnAnnotation:
    # snapshot: custom-type-var-for-self
    def m[S](self: S, other: S) -> int: ...
    @classmethod
    # snapshot: custom-type-var-for-self
    def n[S](cls: type[S], other: S) -> int: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:38:10
   |
38 |     def m[S](self: S, other: S) -> int: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
37 |     # snapshot: custom-type-var-for-self
   -     def m[S](self: S, other: S) -> int: ...
38 +     def m(self, other: Self) -> int: ...
39 |     @classmethod
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:41:10
   |
41 |     def n[S](cls: type[S], other: S) -> int: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
40 |     # snapshot: custom-type-var-for-self
   -     def n[S](cls: type[S], other: S) -> int: ...
41 +     def n(cls, other: Self) -> int: ...
42 | class NoReturnAnnotations:
   |
```

```pyi
class NoReturnAnnotations:
    # snapshot: custom-type-var-for-self
    def m[S](self: S, other: S): ...
    @classmethod
    # snapshot: custom-type-var-for-self
    def n[S](cls: type[S], other: S): ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:44:10
   |
44 |     def m[S](self: S, other: S): ...
   |          ^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
43 |     # snapshot: custom-type-var-for-self
   -     def m[S](self: S, other: S): ...
44 +     def m(self, other: Self): ...
45 |     @classmethod
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:47:10
   |
47 |     def n[S](cls: type[S], other: S): ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
46 |     # snapshot: custom-type-var-for-self
   -     def n[S](cls: type[S], other: S): ...
47 +     def n(cls, other: Self): ...
48 | class MultipleBoundParameters:
   |
```

```pyi
class MultipleBoundParameters:
    # snapshot: custom-type-var-for-self
    def m[S: int, T: int](self: S, other: T) -> S: ...
    # snapshot: custom-type-var-for-self
    def n[T: (int, str), S: (int, str)](self: S, other: T) -> S: ...
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:50:10
   |
50 |     def m[S: int, T: int](self: S, other: T) -> S: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
49 |     # snapshot: custom-type-var-for-self
   -     def m[S: int, T: int](self: S, other: T) -> S: ...
50 +     def m[T: int](self, other: T) -> Self: ...
51 |     # snapshot: custom-type-var-for-self
   |


error[PYI019]: Use `Self` instead of custom TypeVar `S`
  --> src/mdtest_snippet.pyi:52:10
   |
52 |     def n[T: (int, str), S: (int, str)](self: S, other: T) -> S: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
   |
51 |     # snapshot: custom-type-var-for-self
   -     def n[T: (int, str), S: (int, str)](self: S, other: T) -> S: ...
52 +     def n[T: (int, str)](self, other: T) -> Self: ...
53 | MetaType = TypeVar("MetaType")
   |
```

```pyi
MetaType = TypeVar("MetaType")

class MetaTestClass(type):
    def m(cls: MetaType) -> MetaType:
        return cls
```

## Quoted subscript annotations

Quoted annotations are rewritten too, including a return annotation that applies `type` to the
method type parameter.

```pyi
from __future__ import annotations

from typing import Self
```

```pyi
class BadSubscriptReturnTypeWithStringTypeHints:
    @classmethod
    # snapshot: custom-type-var-for-self
    def m[S](cls: "type[S]") -> "type[S]": ...  # PYI019
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `S`
 --> src/mdtest_snippet.pyi:7:10
  |
7 |     def m[S](cls: "type[S]") -> "type[S]": ...  # PYI019
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `S` with `Self`
  |
6 |     # snapshot: custom-type-var-for-self
  -     def m[S](cls: "type[S]") -> "type[S]": ...  # PYI019
7 +     def m(cls) -> "type[Self]": ...  # PYI019
  |
```

## Escaped type-variable references

An escaped spelling of the type variable in a quoted type expression is reported, but Ruff does not offer a fix because it cannot safely replace the reference.

```py
from typing import Self, cast
```

```py
class ButStrangeStringizedReferencesCannotBeFixed:
    # snapshot: custom-type-var-for-self
    def m[_T](self: _T) -> _T:
        x = cast("list[_\x54]", self)
        return x
```

```snapshot
error[PYI019]: Use `Self` instead of custom TypeVar `_T`
 --> src/mdtest_snippet.py:4:10
  |
4 |     def m[_T](self: _T) -> _T:
  |          ^^^^^^^^^^^^^^^^^^^^
help: Replace TypeVar `_T` with `Self`
```
