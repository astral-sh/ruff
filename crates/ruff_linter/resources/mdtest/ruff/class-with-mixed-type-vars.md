# `class-with-mixed-type-vars` (`RUF053`)

```toml
target-version = "py315"
lint.select = ["RUF053"]
```

## Mixed class type variables

The examples use ordinary `TypeVar` definitions with bounds, constraints, and defaults.

```py
from typing import Generic, ParamSpec, TypeVar, TypeVarTuple, Unpack


_A = TypeVar("_A")
_B = TypeVar("_B", bound=int)
_C = TypeVar("_C", str, bytes)
_D = TypeVar("_D", default=int)
_E = TypeVar("_E", bound=int, default=int)
_F = TypeVar("_F", str, bytes, default=str)
_G = TypeVar("_G", str, a := int)
```

Variadic type variables and parameter specifications exercise their corresponding legacy forms.

```py
_As = TypeVarTuple("_As")
_Bs = TypeVarTuple("_Bs", bound=tuple[int, str])
_Cs = TypeVarTuple("_Cs", default=tuple[int, str])

_P1 = ParamSpec("_P1")
_P2 = ParamSpec("_P2", bound=[bytes, bool])
_P3 = ParamSpec("_P3", default=[int, str])
```

A class with a type parameter list is reported when it also inherits from `Generic`. The unsafe
fix moves recognized legacy type variables into the list and removes the base.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[_A]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:19:12
   |
19 | class C[T](Generic[_A]): ...
   |            ^^^^^^^^^^^
help: Remove `Generic` base class
   |
18 | # snapshot: class-with-mixed-type-vars
   - class C[T](Generic[_A]): ...
19 + class C[T, _A]: ...
20 | # snapshot: class-with-mixed-type-vars
   |
note: This is an unsafe fix and may change runtime behavior
```

Other base classes stay in place when the `Generic` base is removed.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[_B], str): ...


# snapshot: class-with-mixed-type-vars
class C[T](int, Generic[_C]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:21:12
   |
21 | class C[T](Generic[_B], str): ...
   |            ^^^^^^^^^^^
help: Remove `Generic` base class
   |
20 | # snapshot: class-with-mixed-type-vars
   - class C[T](Generic[_B], str): ...
21 + class C[T, _B: int](str): ...
22 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:25:17
   |
25 | class C[T](int, Generic[_C]): ...
   |                 ^^^^^^^^^^^
help: Remove `Generic` base class
   |
24 | # snapshot: class-with-mixed-type-vars
   - class C[T](int, Generic[_C]): ...
25 + class C[T, _C: (str, bytes)](int): ...
26 | # snapshot: class-with-mixed-type-vars
   |
note: This is an unsafe fix and may change runtime behavior
```

No fix is offered for legacy type variables with defaults.

```py
# snapshot: class-with-mixed-type-vars
class C[T](bytes, Generic[_D], bool): ...  # TODO: Type parameter defaults


# snapshot: class-with-mixed-type-vars
class C[T](Generic[_E], list[_E]): ...  # TODO: Type parameter defaults


# snapshot: class-with-mixed-type-vars
class C[T](list[_F], Generic[_F]): ...  # TODO: Type parameter defaults
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:27:19
   |
27 | class C[T](bytes, Generic[_D], bool): ...  # TODO: Type parameter defaults
   |                   ^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:31:12
   |
31 | class C[T](Generic[_E], list[_E]): ...  # TODO: Type parameter defaults
   |            ^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:35:22
   |
35 | class C[T](list[_F], Generic[_F]): ...  # TODO: Type parameter defaults
   |                      ^^^^^^^^^^^
help: Remove `Generic` base class
```

A variadic type variable can be unpacked directly or through `Unpack`.

```py
# snapshot: class-with-mixed-type-vars
class C[*Ts](Generic[*_As]): ...


# snapshot: class-with-mixed-type-vars
class C[*Ts](Generic[Unpack[_As]]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:37:14
   |
37 | class C[*Ts](Generic[*_As]): ...
   |              ^^^^^^^^^^^^^
help: Remove `Generic` base class
   |
36 | # snapshot: class-with-mixed-type-vars
   - class C[*Ts](Generic[*_As]): ...
37 + class C[*Ts, *_As]: ...
38 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:41:14
   |
41 | class C[*Ts](Generic[Unpack[_As]]): ...
   |              ^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class
   |
40 | # snapshot: class-with-mixed-type-vars
   - class C[*Ts](Generic[Unpack[_As]]): ...
41 + class C[*Ts, *_As]: ...
42 | # snapshot: class-with-mixed-type-vars
   |
note: This is an unsafe fix and may change runtime behavior
```

Bound or defaulted variadic type variables cannot be converted by this fix.

```py
# snapshot: class-with-mixed-type-vars
class C[*Ts](Generic[Unpack[_Bs]], tuple[*Bs]): ...


class C[*Ts](
    Callable[[*_Cs], tuple[*Ts]],
    # snapshot: class-with-mixed-type-vars
    Generic[_Cs],
): ...  # TODO: Type parameter defaults
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:43:14
   |
43 | class C[*Ts](Generic[Unpack[_Bs]], tuple[*Bs]): ...
   |              ^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:49:5
   |
49 |     Generic[_Cs],
   |     ^^^^^^^^^^^^
help: Remove `Generic` base class
```

A plain `ParamSpec` is converted to a double-starred type parameter.

```py
# snapshot: class-with-mixed-type-vars
class C[**P](Generic[_P1]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:52:14
   |
52 | class C[**P](Generic[_P1]): ...
   |              ^^^^^^^^^^^^
help: Remove `Generic` base class
   |
51 | # snapshot: class-with-mixed-type-vars
   - class C[**P](Generic[_P1]): ...
52 + class C[**P, **_P1]: ...
53 | # snapshot: class-with-mixed-type-vars
   |
note: This is an unsafe fix and may change runtime behavior
```

A bound or defaulted `ParamSpec` is reported without a fix.

```py
# snapshot: class-with-mixed-type-vars
class C[**P](Generic[_P2]): ...


# snapshot: class-with-mixed-type-vars
class C[**P](Generic[_P3]): ...  # TODO: Type parameter defaults
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:54:14
   |
54 | class C[**P](Generic[_P2]): ...
   |              ^^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:58:14
   |
58 | class C[**P](Generic[_P3]): ...  # TODO: Type parameter defaults
   |              ^^^^^^^^^^^^
help: Remove `Generic` base class
```

An existing type parameter is not added to the list a second time.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[T, _A]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:60:12
   |
60 | class C[T](Generic[T, _A]): ...
   |            ^^^^^^^^^^^^^^
help: Remove `Generic` base class
   |
59 | # snapshot: class-with-mixed-type-vars
   - class C[T](Generic[T, _A]): ...
60 + class C[T, _A]: ...
61 | # snapshot: class-with-mixed-type-vars
   |
note: This is an unsafe fix and may change runtime behavior
```

A type variable created in a named expression is not recognized as a convertible assignment.

```py
# snapshot: class-with-mixed-type-vars
class C[T: (_Z := TypeVar("_Z"))](Generic[_Z]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:62:35
   |
62 | class C[T: (_Z := TypeVar("_Z"))](Generic[_Z]): ...
   |                                   ^^^^^^^^^^^
help: Remove `Generic` base class
```

A nested class can convert a legacy type variable from the surrounding scope.

```py
class C(Generic[_B]):
    # snapshot: class-with-mixed-type-vars
    class D[T](Generic[_B, T]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:65:16
   |
65 |     class D[T](Generic[_B, T]): ...
   |                ^^^^^^^^^^^^^^
help: Remove `Generic` base class
   |
64 |     # snapshot: class-with-mixed-type-vars
   -     class D[T](Generic[_B, T]): ...
65 +     class D[T, _B: int]: ...
66 | class C[T]:
   |
note: This is an unsafe fix and may change runtime behavior
```

A type parameter belonging to an outer class cannot be converted into a parameter of the nested
class.

```py
class C[T]:
    # snapshot: class-with-mixed-type-vars
    class D[U](Generic[T, U]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:68:16
   |
68 |     class D[U](Generic[T, U]): ...
   |                ^^^^^^^^^^^^^
help: Remove `Generic` base class
```

Only the first `Generic` base is reported in one pass. The next class shows the remaining base
after that conversion; its defaulted type variable has no fix.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[_C], Generic[_D]): ...


# snapshot: class-with-mixed-type-vars
class C[T, _C: (str, bytes)](Generic[_D]): ...  # TODO: Type parameter defaults
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:70:12
   |
70 | class C[T](Generic[_C], Generic[_D]): ...
   |            ^^^^^^^^^^^
help: Remove `Generic` base class
   |
69 | # snapshot: class-with-mixed-type-vars
   - class C[T](Generic[_C], Generic[_D]): ...
70 + class C[T, _C: (str, bytes)](Generic[_D]): ...
71 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:74:30
   |
74 | class C[T, _C: (str, bytes)](Generic[_D]): ...  # TODO: Type parameter defaults
   |                              ^^^^^^^^^^^
help: Remove `Generic` base class
```

The existing type parameter list can contain a comment. The defaulted legacy variable is reported
without a fix.

```py
class C[
    T  # Comment
](Generic[_E]): ...  # snapshot: class-with-mixed-type-vars
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:77:3
   |
77 | ](Generic[_E]): ...  # snapshot: class-with-mixed-type-vars
   |   ^^^^^^^^^^^
help: Remove `Generic` base class
```

Nested `Generic` and invalid `Unpack` arguments are reported without fixes.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[Generic[_F]]): ...


# snapshot: class-with-mixed-type-vars
class C[T](Generic[Unpack[_A]]): ...


# snapshot: class-with-mixed-type-vars
class C[T](Generic[Unpack[_P1]]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:79:12
   |
79 | class C[T](Generic[Generic[_F]]): ...
   |            ^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:83:12
   |
83 | class C[T](Generic[Unpack[_A]]): ...
   |            ^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:87:12
   |
87 | class C[T](Generic[Unpack[_P1]]): ...
   |            ^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class
```

Other malformed unpacking forms are reported too.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[Unpack[Unpack[_P2]]]): ...


# snapshot: class-with-mixed-type-vars
class C[T](Generic[Unpack[*_As]]): ...


# snapshot: class-with-mixed-type-vars
class C[T](Generic[Unpack[_As, _Bs]]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:89:12
   |
89 | class C[T](Generic[Unpack[Unpack[_P2]]]): ...
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:93:12
   |
93 | class C[T](Generic[Unpack[*_As]]): ...
   |            ^^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:97:12
   |
97 | class C[T](Generic[Unpack[_As, _Bs]]): ...
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class
```

Repeated variables are added once, while mixed variadic and ordinary variables retain their order.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[_A, _A]): ...


# snapshot: class-with-mixed-type-vars
class C[T](Generic[_A, Unpack[_As]]): ...


# snapshot: class-with-mixed-type-vars
class C[T](Generic[*_As, _A]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
  --> src/mdtest_snippet.py:99:12
   |
99 | class C[T](Generic[_A, _A]): ...
   |            ^^^^^^^^^^^^^^^
help: Remove `Generic` base class
    |
98  | # snapshot: class-with-mixed-type-vars
    - class C[T](Generic[_A, _A]): ...
99  + class C[T, _A]: ...
100 |
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:103:12
    |
103 | class C[T](Generic[_A, Unpack[_As]]): ...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class
    |
102 | # snapshot: class-with-mixed-type-vars
    - class C[T](Generic[_A, Unpack[_As]]): ...
103 + class C[T, _A, *_As]: ...
104 |
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:107:12
    |
107 | class C[T](Generic[*_As, _A]): ...
    |            ^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class
    |
106 | # snapshot: class-with-mixed-type-vars
    - class C[T](Generic[*_As, _A]): ...
107 + class C[T, *_As, _A]: ...
108 | from somewhere import APublicTypeVar
    |
note: This is an unsafe fix and may change runtime behavior
```

An imported public type variable is not converted, even when another argument is recognizable.

```py
from somewhere import APublicTypeVar


# snapshot: class-with-mixed-type-vars
class C[T](Generic[APublicTypeVar]): ...


# snapshot: class-with-mixed-type-vars
class C[T](Generic[APublicTypeVar, _A]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:112:12
    |
112 | class C[T](Generic[APublicTypeVar]): ...
    |            ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class


error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:116:12
    |
116 | class C[T](Generic[APublicTypeVar, _A]): ...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `Generic` base class
```

For a constraint containing a named expression, the offered unsafe fix carries the expression into
the new type parameter list, even though named expressions are not valid there.

```py
# snapshot: class-with-mixed-type-vars
class C[T](Generic[_G]): ...  # named expression in constraint
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:118:12
    |
118 | class C[T](Generic[_G]): ...  # named expression in constraint
    |            ^^^^^^^^^^^
help: Remove `Generic` base class
    |
117 | # snapshot: class-with-mixed-type-vars
    - class C[T](Generic[_G]): ...  # named expression in constraint
118 + class C[T, _G: (str, a := int)]: ...  # named expression in constraint
119 | # snapshot: class-with-mixed-type-vars
    |
note: This is an unsafe fix and may change runtime behavior
```

Existing single-element constraint tuples and list expressions retain their original spelling.

```py
# snapshot: class-with-mixed-type-vars
class C[T: (str,)](Generic[_A]): ...


# snapshot: class-with-mixed-type-vars
class C[T: [a]](Generic[_A]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:120:20
    |
120 | class C[T: (str,)](Generic[_A]): ...
    |                    ^^^^^^^^^^^
help: Remove `Generic` base class
    |
119 | # snapshot: class-with-mixed-type-vars
    - class C[T: (str,)](Generic[_A]): ...
120 + class C[T: (str,), _A]: ...
121 |
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:124:17
    |
124 | class C[T: [a]](Generic[_A]): ...
    |                 ^^^^^^^^^^^
help: Remove `Generic` base class
    |
123 | # snapshot: class-with-mixed-type-vars
    - class C[T: [a]](Generic[_A]): ...
124 + class C[T: [a], _A]: ...
125 | # class C[T: (_Y := int)](Generic[_A]): ...  # TODO: Uncomment this
    |
note: This is an unsafe fix and may change runtime behavior
```

The parenthesized named-expression bound remains a pending regression case:

```py
# class C[T: (_Y := int)](Generic[_A]): ...  # TODO: Uncomment this


```

A sole starred constraint gets the trailing comma needed for a constraint tuple.

```py
constraints = (str, bytes)
_H = TypeVar("_H", *constraints)


# snapshot: class-with-mixed-type-vars
class C[T](Generic[_H]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:133:12
    |
133 | class C[T](Generic[_H]): ...
    |            ^^^^^^^^^^^
help: Remove `Generic` base class
    |
132 | # snapshot: class-with-mixed-type-vars
    - class C[T](Generic[_H]): ...
133 + class C[T, _H: (*constraints,)]: ...
134 | # snapshot: class-with-mixed-type-vars
    |
note: This is an unsafe fix and may change runtime behavior
```

An existing starred constraint tuple keeps its trailing comma.

```py
# snapshot: class-with-mixed-type-vars
class C[T: (*constraints,)](Generic[_A]): ...
```

```snapshot
error[RUF053]: Class with type parameter list inherits from `Generic`
   --> src/mdtest_snippet.py:135:29
    |
135 | class C[T: (*constraints,)](Generic[_A]): ...
    |                             ^^^^^^^^^^^
help: Remove `Generic` base class
    |
134 | # snapshot: class-with-mixed-type-vars
    - class C[T: (*constraints,)](Generic[_A]): ...
135 + class C[T: (*constraints,), _A]: ...
136 | class C(Generic[_A]): ...
    |
note: This is an unsafe fix and may change runtime behavior
```

Using only legacy `Generic` syntax, or using type parameters without a `Generic` base, is
accepted.

```py
class C(Generic[_A]): ...


class C[_A]: ...


class C[_A](list[_A]): ...


class C[_A](list[Generic[_A]]): ...
```
