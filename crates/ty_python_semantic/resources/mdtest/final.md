# Tests for the `@typing(_extensions).final` decorator

## Cannot subclass a class decorated with `@final`

Don't do this:

```py
import typing_extensions
from typing import final

@final
class A: ...

class B(A): ...  # error: 9 [subclass-of-final-class] "Class `B` cannot inherit from final class `A`"

@typing_extensions.final
class C: ...

class D(C): ...  # error: [subclass-of-final-class]
class E: ...
class F: ...
class G: ...

# fmt: off
class H(
    E,
    F,
    A,  # error: [subclass-of-final-class]
    G,
): ...
```

## Cannot override a method decorated with `@final`

```pyi
from typing_extensions import Any, Callable, TypeVar, final

# Decorator intentionally erases the wrapped signature.
def lossy_decorator(fn: Callable[..., Any]) -> Callable[..., Any]: ...

class Parent:
    @final
    def foo(self): ...
    @final
    @property
    def my_property1(self) -> int: ...
    @property
    @final
    def my_property2(self) -> int: ...
    @property
    @final
    def my_property3(self) -> int: ...
    @final
    @classmethod
    def class_method1(cls) -> int: ...
    @classmethod
    @final
    def class_method2(cls) -> int: ...
    @final
    @staticmethod
    def static_method1() -> int: ...
    @staticmethod
    @final
    def static_method2() -> int: ...
    @lossy_decorator
    @final
    def decorated_1(self): ...
    @final
    @lossy_decorator
    def decorated_2(self): ...

class Child(Parent):
    # snapshot: override-of-final-method
    def foo(self): ...
    @property
    def my_property1(self) -> int: ...  # snapshot: override-of-final-method
    @property
    def my_property2(self) -> int: ...  # snapshot: override-of-final-method
    @my_property2.setter
    def my_property2(self, x: int) -> None: ...
    @property
    def my_property3(self) -> int: ...  # snapshot: override-of-final-method
    @my_property3.deleter
    def my_property3(self) -> None: ...
    @classmethod
    def class_method1(cls) -> int: ...  # snapshot: override-of-final-method
    @staticmethod
    def static_method1() -> int: ...  # snapshot: override-of-final-method
    @classmethod
    def class_method2(cls) -> int: ...  # snapshot: override-of-final-method
    @staticmethod
    def static_method2() -> int: ...  # snapshot: override-of-final-method
    def decorated_1(self): ...  # TODO: should emit [override-of-final-method]
    @lossy_decorator
    def decorated_2(self): ...  # TODO: should emit [override-of-final-method]
```

```snapshot
error[override-of-final-method]: Cannot override `Parent.foo`
  --> src/mdtest_snippet.pyi:39:9
   |
39 |     def foo(self): ...
   |         ^^^ Overrides a definition from superclass `Parent`
info: `Parent.foo` is decorated with `@final`, forbidding overrides
 --> src/mdtest_snippet.pyi:7:5
  |
7 |     @final
  |     ------
8 |     def foo(self): ...
  |         --- `Parent.foo` defined here
help: Remove the override of `foo`
   |
38 |     # snapshot: override-of-final-method
   -     def foo(self): ...
39 +     
40 |     @property
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `Parent.my_property1`
  --> src/mdtest_snippet.pyi:41:9
   |
41 |     def my_property1(self) -> int: ...  # snapshot: override-of-final-method
   |         ^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.my_property1` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:9:5
   |
 9 |     @final
   |     ------
10 |     @property
11 |     def my_property1(self) -> int: ...
   |         ------------ `Parent.my_property1` defined here
help: Remove the override of `my_property1`


error[override-of-final-method]: Cannot override `Parent.my_property2`
  --> src/mdtest_snippet.pyi:43:9
   |
43 |     def my_property2(self) -> int: ...  # snapshot: override-of-final-method
   |         ^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.my_property2` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:13:5
   |
13 |     @final
   |     ------
14 |     def my_property2(self) -> int: ...
   |         ------------ `Parent.my_property2` defined here
help: Remove the getter and setter for `my_property2`


error[override-of-final-method]: Cannot override `Parent.my_property3`
  --> src/mdtest_snippet.pyi:47:9
   |
47 |     def my_property3(self) -> int: ...  # snapshot: override-of-final-method
   |         ^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.my_property3` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:16:5
   |
16 |     @final
   |     ------
17 |     def my_property3(self) -> int: ...
   |         ------------ `Parent.my_property3` defined here
help: Remove the override of `my_property3`


error[override-of-final-method]: Cannot override `Parent.class_method1`
  --> src/mdtest_snippet.pyi:51:9
   |
51 |     def class_method1(cls) -> int: ...  # snapshot: override-of-final-method
   |         ^^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.class_method1` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:18:5
   |
18 |     @final
   |     ------
19 |     @classmethod
20 |     def class_method1(cls) -> int: ...
   |         ------------- `Parent.class_method1` defined here
help: Remove the override of `class_method1`
   |
49 |     def my_property3(self) -> None: ...
   -     @classmethod
   -     def class_method1(cls) -> int: ...  # snapshot: override-of-final-method
50 +       # snapshot: override-of-final-method
51 |     @staticmethod
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `Parent.static_method1`
  --> src/mdtest_snippet.pyi:53:9
   |
53 |     def static_method1() -> int: ...  # snapshot: override-of-final-method
   |         ^^^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.static_method1` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:24:5
   |
24 |     @final
   |     ------
25 |     @staticmethod
26 |     def static_method1() -> int: ...
   |         -------------- `Parent.static_method1` defined here
help: Remove the override of `static_method1`
   |
51 |     def class_method1(cls) -> int: ...  # snapshot: override-of-final-method
   -     @staticmethod
   -     def static_method1() -> int: ...  # snapshot: override-of-final-method
52 +       # snapshot: override-of-final-method
53 |     @classmethod
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `Parent.class_method2`
  --> src/mdtest_snippet.pyi:55:9
   |
55 |     def class_method2(cls) -> int: ...  # snapshot: override-of-final-method
   |         ^^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.class_method2` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:22:5
   |
22 |     @final
   |     ------
23 |     def class_method2(cls) -> int: ...
   |         ------------- `Parent.class_method2` defined here
help: Remove the override of `class_method2`
   |
53 |     def static_method1() -> int: ...  # snapshot: override-of-final-method
   -     @classmethod
   -     def class_method2(cls) -> int: ...  # snapshot: override-of-final-method
54 +       # snapshot: override-of-final-method
55 |     @staticmethod
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `Parent.static_method2`
  --> src/mdtest_snippet.pyi:57:9
   |
57 |     def static_method2() -> int: ...  # snapshot: override-of-final-method
   |         ^^^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.static_method2` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:28:5
   |
28 |     @final
   |     ------
29 |     def static_method2() -> int: ...
   |         -------------- `Parent.static_method2` defined here
help: Remove the override of `static_method2`
   |
55 |     def class_method2(cls) -> int: ...  # snapshot: override-of-final-method
   -     @staticmethod
   -     def static_method2() -> int: ...  # snapshot: override-of-final-method
56 +       # snapshot: override-of-final-method
57 |     def decorated_1(self): ...  # TODO: should emit [override-of-final-method]
   |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
class OtherChild(Parent): ...

class Grandchild(OtherChild):
    # The static method accepts the same instance calls as the inherited method, but
    # overriding a final method is still prohibited.
    @staticmethod
    # snapshot: override-of-final-method
    def foo(): ...
    @property
    # snapshot: incompatible-property-override
    # snapshot: override-of-final-method
    def my_property1(self) -> str: ...
    # TODO: we should emit a Liskov violation here too
    # snapshot: override-of-final-method
    class_method1 = None
```

```snapshot
error[override-of-final-method]: Cannot override `Parent.foo`
  --> src/mdtest_snippet.pyi:68:9
   |
68 |     def foo(): ...
   |         ^^^ Overrides a definition from superclass `Parent`
info: `Parent.foo` is decorated with `@final`, forbidding overrides
 --> src/mdtest_snippet.pyi:7:5
  |
7 |     @final
  |     ------
8 |     def foo(self): ...
  |         --- `Parent.foo` defined here
help: Remove the override of `foo`
   |
65 |     # overriding a final method is still prohibited.
   -     @staticmethod
   -     # snapshot: override-of-final-method
   -     def foo(): ...
66 +     
67 |     @property
   |
note: This is an unsafe fix and may change runtime behavior


error[incompatible-property-override]: Invalid override of attribute `my_property1`
  --> src/mdtest_snippet.pyi:72:9
   |
72 |     def my_property1(self) -> str: ...
   |         ^^^^^^^^^^^^ Read type `str` is not assignable to inherited read type `int`
   |
  ::: src/mdtest_snippet.pyi:11:9
   |
11 |     def my_property1(self) -> int: ...
   |         ------------ `Parent.my_property1` declared here


error[override-of-final-method]: Cannot override `Parent.my_property1`
  --> src/mdtest_snippet.pyi:72:9
   |
72 |     def my_property1(self) -> str: ...
   |         ^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.my_property1` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:9:5
   |
 9 |     @final
   |     ------
10 |     @property
11 |     def my_property1(self) -> int: ...
   |         ------------ `Parent.my_property1` defined here
help: Remove the override of `my_property1`


error[override-of-final-method]: Cannot override `Parent.class_method1`
  --> src/mdtest_snippet.pyi:75:5
   |
75 |     class_method1 = None
   |     ^^^^^^^^^^^^^ Overrides a definition from superclass `Parent`
info: `Parent.class_method1` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.pyi:18:5
   |
18 |     @final
   |     ------
19 |     @classmethod
20 |     def class_method1(cls) -> int: ...
   |         ------------- `Parent.class_method1` defined here
help: Remove the override of `class_method1`
```

```pyi
# Diagnostic edge case: `final` is very far away from the method definition in the source code:

T = TypeVar("T")

def identity(x: T) -> T: ...

class Foo:
    @final
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    def bar(self): ...

class Baz(Foo):
    def bar(self): ...  # snapshot: override-of-final-method
```

```snapshot
error[override-of-final-method]: Cannot override `Foo.bar`
   --> src/mdtest_snippet.pyi:105:9
    |
105 |     def bar(self): ...  # snapshot: override-of-final-method
    |         ^^^ Overrides a definition from superclass `Foo`
info: `Foo.bar` is decorated with `@final`, forbidding overrides
   --> src/mdtest_snippet.pyi:83:5
    |
 83 |     @final
    |     ------
    |
   ::: src/mdtest_snippet.pyi:102:9
    |
102 |     def bar(self): ...
    |         --- `Foo.bar` defined here
help: Remove the override of `bar`
    |
104 | class Baz(Foo):
    -     def bar(self): ...  # snapshot: override-of-final-method
105 +     pass  # snapshot: override-of-final-method
    |
note: This is an unsafe fix and may change runtime behavior
```

## Concise diagnostic for overriding a final method

The concise message names the superclass and the final member:

```pyi
from typing_extensions import final

class Parent:
    @final
    def foo(self): ...

class Child(Parent):
    # error: [override-of-final-method] "Cannot override final member `foo` from superclass `Parent`"
    def foo(self): ...
```

## Diagnostic edge case: superclass with `@final` method has the same name as the subclass

`module1.py`:

```py
from typing import final

class Foo:
    @final
    def f(self): ...
```

`module2.py`:

```py
import module1

class Foo(module1.Foo):
    def f(self): ...  # snapshot: override-of-final-method
```

```snapshot
error[override-of-final-method]: Cannot override `module1.Foo.f`
 --> src/module2.py:4:9
  |
4 |     def f(self): ...  # snapshot: override-of-final-method
  |         ^ Overrides a definition from superclass `module1.Foo`
info: `module1.Foo.f` is decorated with `@final`, forbidding overrides
 --> src/module1.py:4:5
  |
4 |     @final
  |     ------
5 |     def f(self): ...
  |         - `module1.Foo.f` defined here
help: Remove the override of `f`
  |
3 | class Foo(module1.Foo):
  -     def f(self): ...  # snapshot: override-of-final-method
4 +     pass  # snapshot: override-of-final-method
  |
note: This is an unsafe fix and may change runtime behavior
```

## Overloaded methods decorated with `@final`

In a stub file, `@final` should be applied to the first overload. In a runtime file, `@final` should
only be applied to the implementation function.

`stub.pyi`:

```pyi
from typing import final, overload

class Good:
    @overload
    @final
    def bar(self, x: str) -> str: ...
    @overload
    def bar(self, x: int) -> int: ...
    @final
    @overload
    def baz(self, x: str) -> str: ...
    @overload
    def baz(self, x: int) -> int: ...

class ChildOfGood(Good):
    @overload
    def bar(self, x: str) -> str: ...
    @overload
    def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
    @overload
    def baz(self, x: str) -> str: ...
    @overload
    def baz(self, x: int) -> int: ...  # snapshot: override-of-final-method

class Bad:
    @overload
    def bar(self, x: str) -> str: ...
    @overload
    @final
    # snapshot: misplaced-overload-decorator
    def bar(self, x: int) -> int: ...
    @overload
    def baz(self, x: str) -> str: ...
    @final
    @overload
    # snapshot: misplaced-overload-decorator
    def baz(self, x: int) -> int: ...

class ChildOfBad(Bad):
    @overload
    def bar(self, x: str) -> str: ...
    @overload
    def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
    @overload
    def baz(self, x: str) -> str: ...
    @overload
    def baz(self, x: int) -> int: ...  # snapshot: override-of-final-method
```

```snapshot
error[override-of-final-method]: Cannot override `Good.bar`
  --> src/stub.pyi:19:9
   |
19 |     def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
   |         ^^^ Overrides a definition from superclass `Good`
info: `Good.bar` is decorated with `@final`, forbidding overrides
 --> src/stub.pyi:5:5
  |
5 |     @final
  |     ------
6 |     def bar(self, x: str) -> str: ...
  |         --- `Good.bar` defined here
help: Remove all overloads for `bar`
   |
15 | class ChildOfGood(Good):
   -     @overload
   -     def bar(self, x: str) -> str: ...
   -     @overload
   -     def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
16 +     
17 +       # snapshot: override-of-final-method
18 |     @overload
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `Good.baz`
  --> src/stub.pyi:23:9
   |
23 |     def baz(self, x: int) -> int: ...  # snapshot: override-of-final-method
   |         ^^^ Overrides a definition from superclass `Good`
info: `Good.baz` is decorated with `@final`, forbidding overrides
  --> src/stub.pyi:9:5
   |
 9 |     @final
   |     ------
10 |     @overload
11 |     def baz(self, x: str) -> str: ...
   |         --- `Good.baz` defined here
help: Remove all overloads for `baz`
   |
19 |     def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
   -     @overload
   -     def baz(self, x: str) -> str: ...
   -     @overload
   -     def baz(self, x: int) -> int: ...  # snapshot: override-of-final-method
20 +     
21 +       # snapshot: override-of-final-method
22 |
   |
note: This is an unsafe fix and may change runtime behavior


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the first overload
  --> src/stub.pyi:31:9
   |
26 | /     @overload
27 | |     def bar(self, x: str) -> str: ...
   | |_____________________________________- First overload defined here
28 |       @overload
29 |       @final
   |       ------
30 |       # snapshot: misplaced-overload-decorator
31 |       def bar(self, x: int) -> int: ...
   |           ^^^


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the first overload
  --> src/stub.pyi:37:9
   |
32 | /     @overload
33 | |     def baz(self, x: str) -> str: ...
   | |_____________________________________- First overload defined here
34 |       @final
   |       ------
35 |       @overload
36 |       # snapshot: misplaced-overload-decorator
37 |       def baz(self, x: int) -> int: ...
   |           ^^^


error[override-of-final-method]: Cannot override `Bad.bar`
  --> src/stub.pyi:43:9
   |
43 |     def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
   |         ^^^ Overrides a definition from superclass `Bad`
info: `Bad.bar` is decorated with `@final`, forbidding overrides
  --> src/stub.pyi:27:9
   |
27 |     def bar(self, x: str) -> str: ...
   |         --- `Bad.bar` defined here
help: Remove all overloads for `bar`
   |
39 | class ChildOfBad(Bad):
   -     @overload
   -     def bar(self, x: str) -> str: ...
   -     @overload
   -     def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
40 +     
41 +       # snapshot: override-of-final-method
42 |     @overload
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `Bad.baz`
  --> src/stub.pyi:47:9
   |
47 |     def baz(self, x: int) -> int: ...  # snapshot: override-of-final-method
   |         ^^^ Overrides a definition from superclass `Bad`
info: `Bad.baz` is decorated with `@final`, forbidding overrides
  --> src/stub.pyi:33:9
   |
33 |     def baz(self, x: str) -> str: ...
   |         --- `Bad.baz` defined here
help: Remove all overloads for `baz`
   |
43 |     def bar(self, x: int) -> int: ...  # snapshot: override-of-final-method
   -     @overload
   -     def baz(self, x: str) -> str: ...
   -     @overload
   -     def baz(self, x: int) -> int: ...  # snapshot: override-of-final-method
44 +     
45 +       # snapshot: override-of-final-method
   |
note: This is an unsafe fix and may change runtime behavior
```

`main.py`:

```py
from typing import overload, final

class Good:
    @overload
    def f(self, x: str) -> str: ...
    @overload
    def f(self, x: int) -> int: ...
    @final
    def f(self, x: int | str) -> int | str:
        return x

class ChildOfGood(Good):
    @overload
    def f(self, x: str) -> str: ...
    @overload
    def f(self, x: int) -> int: ...

    # snapshot: override-of-final-method
    def f(self, x: int | str) -> int | str:
        return x

class Bad:
    @overload
    @final
    def f(self, x: str) -> str: ...  # snapshot: misplaced-overload-decorator
    @overload
    def f(self, x: int) -> int: ...
    def f(self, x: int | str) -> int | str:
        return x

    @final
    @overload
    def g(self, x: str) -> str: ...  # snapshot: misplaced-overload-decorator
    @overload
    def g(self, x: int) -> int: ...
    def g(self, x: int | str) -> int | str:
        return x

    @overload
    def h(self, x: str) -> str: ...
    @overload
    @final
    def h(self, x: int) -> int: ...  # snapshot: misplaced-overload-decorator
    def h(self, x: int | str) -> int | str:
        return x

    @overload
    def i(self, x: str) -> str: ...
    @final
    @overload
    def i(self, x: int) -> int: ...  # snapshot: misplaced-overload-decorator
    def i(self, x: int | str) -> int | str:
        return x

class ChildOfBad(Bad):
    # TODO: these should all cause us to emit Liskov violations as well
    f = None  # snapshot: override-of-final-method
    g = None  # snapshot: override-of-final-method
    h = None  # snapshot: override-of-final-method
    i = None  # snapshot: override-of-final-method
```

```snapshot
error[override-of-final-method]: Cannot override `Good.f`
  --> src/main.py:19:9
   |
19 |     def f(self, x: int | str) -> int | str:
   |         ^ Overrides a definition from superclass `Good`
info: `Good.f` is decorated with `@final`, forbidding overrides
 --> src/main.py:8:5
  |
8 |     @final
  |     ------
9 |     def f(self, x: int | str) -> int | str:
  |         - `Good.f` defined here
help: Remove all overloads and the implementation for `f`
   |
12 | class ChildOfGood(Good):
   -     @overload
   -     def f(self, x: str) -> str: ...
   -     @overload
   -     def f(self, x: int) -> int: ...
13 +     pass
14 +     pass
15 |
16 |     # snapshot: override-of-final-method
   -     def f(self, x: int | str) -> int | str:
   -         return x
17 +     pass
18 |
   |
note: This is an unsafe fix and may change runtime behavior


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the overload implementation
  --> src/main.py:25:9
   |
23 |     @overload
   |     ---------
24 |     @final
   |     ------
25 |     def f(self, x: str) -> str: ...  # snapshot: misplaced-overload-decorator
   |         ^
26 |     @overload
27 |     def f(self, x: int) -> int: ...
28 |     def f(self, x: int | str) -> int | str:
   |         - Implementation defined here


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the overload implementation
  --> src/main.py:33:9
   |
31 |     @final
   |     ------
32 |     @overload
   |     ---------
33 |     def g(self, x: str) -> str: ...  # snapshot: misplaced-overload-decorator
   |         ^
34 |     @overload
35 |     def g(self, x: int) -> int: ...
36 |     def g(self, x: int | str) -> int | str:
   |         - Implementation defined here


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the overload implementation
  --> src/main.py:43:9
   |
41 |     @overload
   |     ---------
42 |     @final
   |     ------
43 |     def h(self, x: int) -> int: ...  # snapshot: misplaced-overload-decorator
   |         ^
44 |     def h(self, x: int | str) -> int | str:
   |         - Implementation defined here


error[misplaced-overload-decorator]: `@final` decorator should be applied only to the overload implementation
  --> src/main.py:51:9
   |
49 |     @final
   |     ------
50 |     @overload
   |     ---------
51 |     def i(self, x: int) -> int: ...  # snapshot: misplaced-overload-decorator
   |         ^
52 |     def i(self, x: int | str) -> int | str:
   |         - Implementation defined here


error[override-of-final-method]: Cannot override `Bad.f`
  --> src/main.py:57:5
   |
57 |     f = None  # snapshot: override-of-final-method
   |     ^ Overrides a definition from superclass `Bad`
info: `Bad.f` is decorated with `@final`, forbidding overrides
  --> src/main.py:28:9
   |
28 |     def f(self, x: int | str) -> int | str:
   |         - `Bad.f` defined here
help: Remove the override of `f`


error[override-of-final-method]: Cannot override `Bad.g`
  --> src/main.py:58:5
   |
58 |     g = None  # snapshot: override-of-final-method
   |     ^ Overrides a definition from superclass `Bad`
info: `Bad.g` is decorated with `@final`, forbidding overrides
  --> src/main.py:36:9
   |
36 |     def g(self, x: int | str) -> int | str:
   |         - `Bad.g` defined here
help: Remove the override of `g`


error[override-of-final-method]: Cannot override `Bad.h`
  --> src/main.py:59:5
   |
59 |     h = None  # snapshot: override-of-final-method
   |     ^ Overrides a definition from superclass `Bad`
info: `Bad.h` is decorated with `@final`, forbidding overrides
  --> src/main.py:44:9
   |
44 |     def h(self, x: int | str) -> int | str:
   |         - `Bad.h` defined here
help: Remove the override of `h`


error[override-of-final-method]: Cannot override `Bad.i`
  --> src/main.py:60:5
   |
60 |     i = None  # snapshot: override-of-final-method
   |     ^ Overrides a definition from superclass `Bad`
info: `Bad.i` is decorated with `@final`, forbidding overrides
  --> src/main.py:52:9
   |
52 |     def i(self, x: int | str) -> int | str:
   |         - `Bad.i` defined here
help: Remove the override of `i`
```

## Edge case: the function is decorated with `@final` but originally defined elsewhere

As of 2025-11-26, pyrefly emits a diagnostic on this, but mypy and pyright do not. For mypy and
pyright to emit a diagnostic, the superclass definition decorated with `@final` must be a literal
function definition: an assignment definition where the right-hand side of the assignment is a
`@final-decorated` function is not sufficient for them to consider the superclass definition as
being `@final`.

For now, we choose to follow mypy's and pyright's behaviour here, in order to maximise compatibility
with other type checkers. We may decide to change this in the future, however, as it would simplify
our implementation. Mypy's and pyright's behaviour here is also arguably inconsistent with their
treatment of other type qualifiers such as `Final`. As discussed in
<https://discuss.python.org/t/imported-final-variable/82429>, both type checkers view the `Final`
type qualifier as travelling *across* scopes.

```py
from typing import final

class A:
    @final
    def method(self) -> None: ...

class B:
    method = A.method

class C(B):
    def method(self) -> None: ...  # ok here (see prose discussion above)
```

## Overriding a `@final` method by assigning a function to a class variable

When a subclass overrides a `@final` method by assigning a function to a class variable, we emit a
diagnostic but do not provide an autofix (since the function may be defined in a different file).

`base.py`:

```py
from typing import final

class Base:
    @final
    def method(self) -> None: ...
```

`other.py`:

```py
def replacement_method(self) -> None: ...
```

`derived.py`:

```py
from base import Base
from other import replacement_method

class Derived(Base):
    method = replacement_method  # snapshot: override-of-final-method
```

```snapshot
error[override-of-final-method]: Cannot override `Base.method`
 --> src/derived.py:5:5
  |
5 |     method = replacement_method  # snapshot: override-of-final-method
  |     ^^^^^^ Overrides a definition from superclass `Base`
info: `Base.method` is decorated with `@final`, forbidding overrides
 --> src/base.py:4:5
  |
4 |     @final
  |     ------
5 |     def method(self) -> None: ...
  |         ------ `Base.method` defined here
help: Remove the override of `method`
```

## A decorator can replace an overriding method with another function

`handlers.py`:

```py
from collections.abc import Callable
from typing import TypeVar

F = TypeVar("F")

def use_handler(handler: F) -> Callable[[object], F]:
    return lambda original: handler

def shared_handler(self: object) -> None: ...
```

`main.py`:

```py
from typing import final
from handlers import shared_handler, use_handler

class Base:
    @final
    def run(self) -> None: ...

class Plugin(Base):
    @use_handler(shared_handler)
    def run(self) -> None: ...  # error: [override-of-final-method]

class LocalPlugin(Base):
    def local_handler(self) -> None: ...
    @use_handler(local_handler)
    # snapshot: override-of-final-method
    def run(self) -> None: ...
```

```snapshot
error[override-of-final-method]: Cannot override `Base.run`
  --> src/main.py:16:9
   |
16 |     def run(self) -> None: ...
   |         ^^^ Overrides a definition from superclass `Base`
info: `Base.run` is decorated with `@final`, forbidding overrides
 --> src/main.py:5:5
  |
5 |     @final
  |     ------
6 |     def run(self) -> None: ...
  |         --- `Base.run` defined here
help: Remove the override of `run`
```

## Constructor methods are also checked

```py
from typing import final

class A:
    @final
    def __init__(self) -> None: ...

class B(A):
    def __init__(self) -> None: ...  # error: [override-of-final-method]
```

## Only the first `@final` violation is reported

(Don't do this.)

```py
from typing import final

class A:
    @final
    def f(self): ...

class B(A):
    @final
    def f(self): ...  # snapshot: override-of-final-method

class C(B):
    @final
    # we only emit one error here, not two
    def f(self): ...  # snapshot: override-of-final-method
```

```snapshot
error[override-of-final-method]: Cannot override `A.f`
 --> src/mdtest_snippet.py:9:9
  |
9 |     def f(self): ...  # snapshot: override-of-final-method
  |         ^ Overrides a definition from superclass `A`
info: `A.f` is decorated with `@final`, forbidding overrides
 --> src/mdtest_snippet.py:4:5
  |
4 |     @final
  |     ------
5 |     def f(self): ...
  |         - `A.f` defined here
help: Remove the override of `f`
  |
7 | class B(A):
  -     @final
  -     def f(self): ...  # snapshot: override-of-final-method
8 +     pass  # snapshot: override-of-final-method
9 |
  |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `B.f`
  --> src/mdtest_snippet.py:14:9
   |
14 |     def f(self): ...  # snapshot: override-of-final-method
   |         ^ Overrides a definition from superclass `B`
info: `B.f` is decorated with `@final`, forbidding overrides
 --> src/mdtest_snippet.py:8:5
  |
8 |     @final
  |     ------
9 |     def f(self): ...  # snapshot: override-of-final-method
  |         - `B.f` defined here
help: Remove the override of `f`
   |
11 | class C(B):
   -     @final
   -     # we only emit one error here, not two
   -     def f(self): ...  # snapshot: override-of-final-method
12 +     pass  # snapshot: override-of-final-method
   |
note: This is an unsafe fix and may change runtime behavior
```

## For when you just really want to drive the point home

```py
from typing import final, Final

@final
@final
@final
@final
@final
@final
class A:
    @final
    @final
    @final
    @final
    @final
    def method(self): ...

@final
@final
@final
@final
@final
class B:
    method: Final = A.method

class C(A):  # error: [subclass-of-final-class]
    def method(self): ...  # error: [override-of-final-method]

class D(B):  # error: [subclass-of-final-class]
    def method(self): ...  # error: [override-of-final-variable]
```

## `@final` cannot be applied to non-method functions

The `@final` decorator is only valid on methods and classes. Using it on a module-level or nested
function is an error.

```py
from typing import final

@final  # error: [final-on-non-method] "`@final` cannot be applied to non-method function `func1`"
def func1(): ...

# Nested function decorated with `@final` is also invalid
def outer():
    @final  # error: [final-on-non-method]
    def inner(): ...

# A function nested inside a method is also not a method
class F:
    def method(self):
        @final  # error: [final-on-non-method]
        def not_a_method(): ...
```

## A method cannot be both abstract and final

An abstract method must be overridden for a subclass to become concrete, but a final method cannot
be overridden.

```py
from abc import abstractmethod
from typing import final

class A:
    @final
    @abstractmethod
    def first(self) -> None: ...  # error: [abstract-and-final-method]

    # Decorator order does not matter.
    @abstractmethod
    @final
    def second(self) -> None: ...  # error: [abstract-and-final-method]
    @abstractmethod
    def abstract(self) -> None: ...
    @final
    def final(self) -> None: ...
```

## An overloaded method cannot be both abstract and final

`runtime.py`:

```py
from abc import ABC, abstractmethod
from typing import final, overload

class A(ABC):
    @overload
    def method(self, value: int) -> int: ...
    @overload
    def method(self, value: str) -> str: ...
    @final
    @abstractmethod
    def method(self, value: int | str) -> int | str:  # error: [abstract-and-final-method]
        raise NotImplementedError
```

`stub.pyi`:

```pyi
from abc import abstractmethod
from typing import final, overload

class A:
    @overload
    @final
    @abstractmethod
    def method(self, value: int) -> int: ...  # error: [abstract-and-final-method]
    @overload
    @abstractmethod
    def method(self, value: str) -> str: ...
```

## An `@final` method is overridden by an implicit instance attribute

```py
from typing import final, Any

class Parent:
    @final
    def method(self) -> None: ...

class Child(Parent):
    def __init__(self) -> None:
        self.method: Any = 42  # TODO: we should emit `[override-of-final-method]` here
```

## A possibly-undefined `@final` method is overridden

```py
from typing import final

def coinflip() -> bool:
    return False

class A:
    if coinflip():
        @final
        def method1(self) -> None: ...

    else:
        def method1(self) -> None: ...

    if coinflip():
        def method2(self) -> None: ...

    else:
        @final
        def method2(self) -> None: ...

    if coinflip():
        @final
        def method3(self) -> None: ...

    else:
        @final
        def method3(self) -> None: ...

    if coinflip():
        def method4(self) -> None: ...

    elif coinflip():
        @final
        def method4(self) -> None: ...

    else:
        def method4(self) -> None: ...

class B(A):
    def method1(self) -> None: ...  # snapshot: override-of-final-method
    def method2(self) -> None: ...  # snapshot: override-of-final-method
    def method3(self) -> None: ...  # snapshot: override-of-final-method

    # check that autofixes don't introduce invalid syntax
    # if there are multiple statements on one line
    #
    # TODO: we should emit a Liskov violation here too
    # snapshot: override-of-final-method
    method4 = 42
    unrelated = 56  # fmt: skip
```

```snapshot
error[override-of-final-method]: Cannot override `A.method1`
  --> src/mdtest_snippet.py:40:9
   |
40 |     def method1(self) -> None: ...  # snapshot: override-of-final-method
   |         ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method1` is decorated with `@final`, forbidding overrides
 --> src/mdtest_snippet.py:8:9
  |
8 |         @final
  |         ------
9 |         def method1(self) -> None: ...
  |             ------- `A.method1` defined here
help: Remove the override of `method1`
   |
39 | class B(A):
   -     def method1(self) -> None: ...  # snapshot: override-of-final-method
40 +       # snapshot: override-of-final-method
41 |     def method2(self) -> None: ...  # snapshot: override-of-final-method
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `A.method2`
  --> src/mdtest_snippet.py:41:9
   |
41 |     def method2(self) -> None: ...  # snapshot: override-of-final-method
   |         ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method2` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.py:18:9
   |
18 |         @final
   |         ------
19 |         def method2(self) -> None: ...
   |             ------- `A.method2` defined here
help: Remove the override of `method2`
   |
40 |     def method1(self) -> None: ...  # snapshot: override-of-final-method
   -     def method2(self) -> None: ...  # snapshot: override-of-final-method
41 +       # snapshot: override-of-final-method
42 |     def method3(self) -> None: ...  # snapshot: override-of-final-method
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `A.method3`
  --> src/mdtest_snippet.py:42:9
   |
42 |     def method3(self) -> None: ...  # snapshot: override-of-final-method
   |         ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method3` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.py:22:9
   |
22 |         @final
   |         ------
23 |         def method3(self) -> None: ...
   |             ------- `A.method3` defined here
help: Remove the override of `method3`
   |
41 |     def method2(self) -> None: ...  # snapshot: override-of-final-method
   -     def method3(self) -> None: ...  # snapshot: override-of-final-method
42 +       # snapshot: override-of-final-method
43 |
   |
note: This is an unsafe fix and may change runtime behavior


error[override-of-final-method]: Cannot override `A.method4`
  --> src/mdtest_snippet.py:49:5
   |
49 |     method4 = 42
   |     ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method4` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.py:33:9
   |
33 |         @final
   |         ------
34 |         def method4(self) -> None: ...
   |             ------- `A.method4` defined here
help: Remove the override of `method4`
```

```py
# Possible overrides of possibly `@final` methods...
class C(A):
    if coinflip():
        def method1(self) -> None: ...  # snapshot: override-of-final-method

    else:
        pass

    if coinflip():
        def method2(self) -> None: ...  # snapshot: override-of-final-method

    else:
        def method2(self) -> None: ...

    if coinflip():
        def method3(self) -> None: ...  # snapshot: override-of-final-method

    # TODO: we should emit Liskov violations here too:
    if coinflip():
        method4 = 42  # snapshot: override-of-final-method
    else:
        method4 = 56
```

```snapshot
error[override-of-final-method]: Cannot override `A.method1`
  --> src/mdtest_snippet.py:54:13
   |
54 |         def method1(self) -> None: ...  # snapshot: override-of-final-method
   |             ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method1` is decorated with `@final`, forbidding overrides
 --> src/mdtest_snippet.py:8:9
  |
8 |         @final
  |         ------
9 |         def method1(self) -> None: ...
  |             ------- `A.method1` defined here
help: Remove the override of `method1`


error[override-of-final-method]: Cannot override `A.method2`
  --> src/mdtest_snippet.py:60:13
   |
60 |         def method2(self) -> None: ...  # snapshot: override-of-final-method
   |             ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method2` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.py:18:9
   |
18 |         @final
   |         ------
19 |         def method2(self) -> None: ...
   |             ------- `A.method2` defined here
help: Remove the override of `method2`


error[override-of-final-method]: Cannot override `A.method3`
  --> src/mdtest_snippet.py:66:13
   |
66 |         def method3(self) -> None: ...  # snapshot: override-of-final-method
   |             ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method3` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.py:22:9
   |
22 |         @final
   |         ------
23 |         def method3(self) -> None: ...
   |             ------- `A.method3` defined here
help: Remove the override of `method3`


error[override-of-final-method]: Cannot override `A.method4`
  --> src/mdtest_snippet.py:70:9
   |
70 |         method4 = 42  # snapshot: override-of-final-method
   |         ^^^^^^^ Overrides a definition from superclass `A`
info: `A.method4` is decorated with `@final`, forbidding overrides
  --> src/mdtest_snippet.py:33:9
   |
33 |         @final
   |         ------
34 |         def method4(self) -> None: ...
   |             ------- `A.method4` defined here
help: Remove the override of `method4`
```

## Definitions in statically known branches

```toml
[environment]
python-version = "3.10"
```

```py
import sys
from typing_extensions import final

class Parent:
    if sys.version_info >= (3, 10):
        @final
        def foo(self) -> None: ...
        @final
        def foooo(self) -> None: ...
        @final
        def baaaaar(self) -> None: ...

    else:
        @final
        def bar(self) -> None: ...
        @final
        def baz(self) -> None: ...
        @final
        def spam(self) -> None: ...

class Child(Parent):
    def foo(self) -> None: ...  # error: [override-of-final-method]

    # The declaration on `Parent` is not reachable,
    # so this is fine
    def bar(self) -> None: ...

    if sys.version_info >= (3, 10):
        def foooo(self) -> None: ...  # error: [override-of-final-method]
        def baz(self) -> None: ...

    else:
        # Fine because this doesn't override any reachable definitions
        def foooo(self) -> None: ...

        # There are `@final` definitions being overridden here,
        # but the definitions that override them are unreachable
        def spam(self) -> None: ...
        def baaaaar(self) -> None: ...
```

## Overloads in statically-known branches in stub files

```toml
[environment]
python-version = "3.10"
```

```pyi
import sys
from typing_extensions import overload, final

class Foo:
    if sys.version_info >= (3, 10):
        @overload
        @final
        def method(self, x: int) -> int: ...

    else:
        @overload
        def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...

    if sys.version_info >= (3, 10):
        @overload
        def method2(self, x: int) -> int: ...

    else:
        @overload
        @final
        def method2(self, x: int) -> int: ...
    @overload
    def method2(self, x: str) -> str: ...

class Bar(Foo):
    @overload
    def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...  # snapshot: override-of-final-method

    # This is fine: the only overload that is marked `@final`
    # is in a statically-unreachable branch
    @overload
    def method2(self, x: int) -> int: ...
    @overload
    def method2(self, x: str) -> str: ...
```

```snapshot
error[override-of-final-method]: Cannot override `Foo.method`
  --> src/mdtest_snippet.pyi:31:9
   |
31 |     def method(self, x: str) -> str: ...  # snapshot: override-of-final-method
   |         ^^^^^^ Overrides a definition from superclass `Foo`
info: `Foo.method` is decorated with `@final`, forbidding overrides
 --> src/mdtest_snippet.pyi:7:9
  |
7 |         @final
  |         ------
8 |         def method(self, x: int) -> int: ...
  |             ------ `Foo.method` defined here
help: Remove all overloads for `method`
   |
27 | class Bar(Foo):
   -     @overload
   -     def method(self, x: int) -> int: ...
   -     @overload
   -     def method(self, x: str) -> str: ...  # snapshot: override-of-final-method
28 +     
29 +       # snapshot: override-of-final-method
30 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## A `@final` class must provide required protocol attributes

An intermediate class can leave a protocol attribute for its subclasses to implement. A final class
has to provide the attribute itself or inherit an implementation. An assignment in any instance
method counts.

```py
from typing import Protocol, final

class HasValue(Protocol):
    value: int

class Intermediate(HasValue): ...  # ok

@final
# snapshot: abstract-method-in-final-class
class Incomplete(Intermediate): ...
```

```snapshot
error[abstract-method-in-final-class]: Final class `Incomplete` has unimplemented abstract attributes
  --> src/mdtest_snippet.py:10:7
   |
 4 |     value: int
   |     ----- Protocol `HasValue` declares `value` without a default
 5 |
 6 | class Intermediate(HasValue): ...  # ok
 7 |
 8 | @final
   | ------
 9 | # snapshot: abstract-method-in-final-class
10 | class Incomplete(Intermediate): ...
   |       ^^^^^^^^^^ `value` is unimplemented
```

```py
Incomplete()  # error: [abstract-class-instantiation] "unimplemented abstract attribute `value`"

@final
class Complete(Intermediate):
    def set_value(self, value: int):
        self.value = value

Complete()  # ok
```

## A `@final` class must implement all abstract methods

A class decorated with `@final` cannot be subclassed. Therefore, if such a class has abstract
methods, those methods must be implemented in the final class itself - there's no other way to
provide implementations.

At runtime, instantiation of classes with unimplemented abstract methods is only prevented for
classes that have `ABCMeta` (or a subclass of it) as their metaclass. However, type checkers also
enforce this for classes that do not use `ABCMeta`, since the intent for the class to be abstract is
clear from the use of `@abstractmethod`.

### Basic case with ABC

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @abstractmethod
    def foo(self) -> int:
        raise NotImplementedError

@final
class Derived(Base):  # snapshot: abstract-method-in-final-class
    pass
```

```snapshot
error[abstract-method-in-final-class]: Final class `Derived` has unimplemented abstract methods
  --> src/mdtest_snippet.py:10:7
   |
 5 | /     @abstractmethod
 6 | |     def foo(self) -> int:
   | |________________________- `foo` declared as abstract on superclass `Base`
 7 |           raise NotImplementedError
 8 |
 9 |   @final
   |   ------
10 |   class Derived(Base):  # snapshot: abstract-method-in-final-class
   |         ^^^^^^^ `foo` is unimplemented
```

### Multiple abstract methods

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @abstractmethod
    def foo(self) -> int: ...
    @abstractmethod
    def bar(self) -> str: ...
    @abstractmethod
    def baz(self) -> None: ...

@final
class MissingAll(Base):  # snapshot: abstract-method-in-final-class
    pass

@final
class PartiallyImplemented(Base):  # snapshot: abstract-method-in-final-class
    def foo(self) -> int:
        return 42

    def bar(self) -> str:
        return "hello"
```

```snapshot
error[abstract-method-in-final-class]: Final class `MissingAll` has unimplemented abstract methods
  --> src/mdtest_snippet.py:13:7
   |
12 |   @final
   |   ------
13 |   class MissingAll(Base):  # snapshot: abstract-method-in-final-class
   |         ^^^^^^^^^^ Abstract methods `foo`, `bar` and `baz` are unimplemented
   |
  ::: src/mdtest_snippet.py:5:5
   |
 5 | /     @abstractmethod
 6 | |     def foo(self) -> int: ...
   | |_____________________________- `foo` declared as abstract on superclass `Base`


error[abstract-method-in-final-class]: Final class `PartiallyImplemented` has unimplemented abstract methods
  --> src/mdtest_snippet.py:17:7
   |
16 |   @final
   |   ------
17 |   class PartiallyImplemented(Base):  # snapshot: abstract-method-in-final-class
   |         ^^^^^^^^^^^^^^^^^^^^ `baz` is unimplemented
   |
  ::: src/mdtest_snippet.py:9:5
   |
 9 | /     @abstractmethod
10 | |     def baz(self) -> None: ...
   | |______________________________- `baz` declared as abstract on superclass `Base`
```

### Protocol with abstract methods

```py
from abc import abstractmethod
from typing import Protocol, final

class MyProtocol(Protocol):
    @abstractmethod
    def method(self) -> int: ...

@final
class Implementer(MyProtocol):  # error: [abstract-method-in-final-class]
    pass
```

### Protocol with implicitly abstract methods

A method in a `Protocol` class can be "implicitly abstract" if one of the following conditions are
met:

1. The function body only consists of `...` and/or `pass` statements
1. The function is an overloaded function without an implementation
1. The function body only consists of `raise NotImplementedError` or `raise NotImplementedError()`

In either case, we also allow the function to have a docstring and still be considered implicitly
abstract.

```toml
[environment]
python-version = "3.12"
```

```py
from typing_extensions import Protocol, final, Never, overload

class P(Protocol):
    # There'd be no unsoundness here if a subclass of this
    # class were to be instantiated without the method having been overridden:
    # the function returns `None`, and `None` is assignable to the inferred return
    # type of the function (`Unknown`). Nonetheless, we consider this method
    # implicitly abstract anyway, since the distinction based on the return type
    # would probably be subtle and surprising to many users. This also matches the
    # behaviour of all other type checkers
    def still_abstractmethod(self): ...

@final
class Q(P): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `Q` has unimplemented abstract methods
  --> src/mdtest_snippet.py:14:7
   |
11 |     def still_abstractmethod(self): ...
   |     ----------------------------------- `still_abstractmethod` declared as abstract on superclass `P`
12 |
13 | @final
   | ------
14 | class Q(P): ...  # snapshot: abstract-method-in-final-class
   |       ^ `still_abstractmethod` is unimplemented
info: `P.still_abstractmethod` is implicitly abstract because `P` is a `Protocol` class and `still_abstractmethod` lacks an implementation
 --> src/mdtest_snippet.py:3:7
  |
3 | class P(Protocol):
  |       ----------- `P` declared here
help: Change the body of `still_abstractmethod` to `return` or `return None` if it was not intended to be abstract
```

```py
class R(Protocol):
    # same here
    def also_still_abstractmethod(self) -> None: ...

@final
class S(R): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `S` has unimplemented abstract methods
  --> src/mdtest_snippet.py:20:7
   |
17 |     def also_still_abstractmethod(self) -> None: ...
   |     ------------------------------------------------ `also_still_abstractmethod` declared as abstract on superclass `R`
18 |
19 | @final
   | ------
20 | class S(R): ...  # snapshot: abstract-method-in-final-class
   |       ^ `also_still_abstractmethod` is unimplemented
info: `R.also_still_abstractmethod` is implicitly abstract because `R` is a `Protocol` class and `also_still_abstractmethod` lacks an implementation
  --> src/mdtest_snippet.py:15:7
   |
15 | class R(Protocol):
   |       ----------- `R` declared here
help: Change the body of `also_still_abstractmethod` to `return` or `return None` if it was not intended to be abstract
```

```py
class Raises(Protocol):
    def even_this_is_abstract(self):
        raise NotImplementedError

@final
class RaisesSub(Raises): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `RaisesSub` has unimplemented abstract methods
  --> src/mdtest_snippet.py:26:7
   |
22 | /     def even_this_is_abstract(self):
23 | |         raise NotImplementedError
   | |_________________________________- `even_this_is_abstract` declared as abstract on superclass `Raises`
24 |
25 |   @final
   |   ------
26 |   class RaisesSub(Raises): ...  # snapshot: abstract-method-in-final-class
   |         ^^^^^^^^^ `even_this_is_abstract` is unimplemented
info: `Raises.even_this_is_abstract` is implicitly abstract because `Raises` is a `Protocol` class and `even_this_is_abstract` lacks an implementation
  --> src/mdtest_snippet.py:21:7
   |
21 | class Raises(Protocol):
   |       ---------------- `Raises` declared here
```

```py
class AlsoRaises(Protocol):
    def also_abstractmethod(self) -> Never:
        raise NotImplementedError

@final
class AlsoRaisesSub(AlsoRaises): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `AlsoRaisesSub` has unimplemented abstract methods
  --> src/mdtest_snippet.py:32:7
   |
28 | /     def also_abstractmethod(self) -> Never:
29 | |         raise NotImplementedError
   | |_________________________________- `also_abstractmethod` declared as abstract on superclass `AlsoRaises`
30 |
31 |   @final
   |   ------
32 |   class AlsoRaisesSub(AlsoRaises): ...  # snapshot: abstract-method-in-final-class
   |         ^^^^^^^^^^^^^ `also_abstractmethod` is unimplemented
info: `AlsoRaises.also_abstractmethod` is implicitly abstract because `AlsoRaises` is a `Protocol` class and `also_abstractmethod` lacks an implementation
  --> src/mdtest_snippet.py:27:7
   |
27 | class AlsoRaises(Protocol):
   |       -------------------- `AlsoRaises` declared here
```

```py
type NotImplementedErrorAlias = NotImplementedError

def _(x: NotImplementedErrorAlias):
    class Strange(Protocol):
        def weird_abstractmethod(self):
            raise x

    @final
    class StrangeSub(Strange): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `StrangeSub` has unimplemented abstract methods
  --> src/mdtest_snippet.py:41:11
   |
37 | /         def weird_abstractmethod(self):
38 | |             raise x
   | |___________________- `weird_abstractmethod` declared as abstract on superclass `Strange`
39 |
40 |       @final
   |       ------
41 |       class StrangeSub(Strange): ...  # snapshot: abstract-method-in-final-class
   |             ^^^^^^^^^^ `weird_abstractmethod` is unimplemented
info: `Strange.weird_abstractmethod` is implicitly abstract because `Strange` is a `Protocol` class and `weird_abstractmethod` lacks an implementation
  --> src/mdtest_snippet.py:36:11
   |
36 |     class Strange(Protocol):
   |           ----------------- `Strange` declared here
```

```py
class HasOverloads(Protocol):
    @overload
    def foo(self) -> int: ...
    @overload
    def foo(self, x: int) -> str: ...

@final
class HasOverloadSub(HasOverloads): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `HasOverloadSub` has unimplemented abstract methods
  --> src/mdtest_snippet.py:49:7
   |
46 |     def foo(self, x: int) -> str: ...
   |         --- `foo` declared as abstract on superclass `HasOverloads`
47 |
48 | @final
   | ------
49 | class HasOverloadSub(HasOverloads): ...  # snapshot: abstract-method-in-final-class
   |       ^^^^^^^^^^^^^^ `foo` is unimplemented
info: `HasOverloads.foo` is implicitly abstract because `HasOverloads` is a `Protocol` class and `foo` lacks an implementation
  --> src/mdtest_snippet.py:42:7
   |
42 | class HasOverloads(Protocol):
   |       ---------------------- `HasOverloads` declared here
```

```py
class RaisesDifferentException(Protocol):
    def not_abstractmethod(self) -> int:
        raise TypeError

@final
class RaisesDifferentSub(RaisesDifferentException): ...

class RaisesMultiple(Protocol):
    def not_abstractmethod(self) -> int:
        raise NotImplementedError
        raise NotImplementedError

@final
class RaisesMultipleSub(RaisesMultiple): ...
```

```py
class HasAbstract(Protocol):
    def a(self) -> int: ...

class HasAbstract2(Protocol):
    def a(self) -> int:
        pass

class HasAbstract3(Protocol):
    def a(self) -> int:
        """My awesome docs"""

class HasAbstract4(Protocol):
    def a(self) -> int:
        """My awesome docs"""
        ...

class HasAbstract5(Protocol):
    def a(self) -> int:
        """My awesome docs"""
        pass

class HasAbstract6(Protocol):
    def a(self) -> int:
        """My awesome docs"""
        pass
        ...
        pass
        ...
        pass
        pass
        pass
        ...

class HasAbstract7(Protocol):
    def a(self) -> int:
        raise NotImplementedError

class HasAbstract8(Protocol):
    def a(self) -> int:
        raise NotImplementedError()

class HasAbstract9(Protocol):
    def a(self) -> int:
        """My awesome docs"""
        raise NotImplementedError

class HasAbstract10(Protocol):
    def a(self) -> int:
        """My awesome docs"""
        raise NotImplementedError()

@final
class HasAbstractSub(HasAbstract): ...  # snapshot: abstract-method-in-final-class

@final
class HasAbstract2Sub(HasAbstract2): ...  # snapshot: abstract-method-in-final-class

@final
class HasAbstract3Sub(HasAbstract4): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `HasAbstractSub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:116:7
    |
115 | @final
    | ------
116 | class HasAbstractSub(HasAbstract): ...  # snapshot: abstract-method-in-final-class
    |       ^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:65:5
    |
 65 |     def a(self) -> int: ...
    |     ----------------------- `a` declared as abstract on superclass `HasAbstract`
info: `HasAbstract.a` is implicitly abstract because `HasAbstract` is a `Protocol` class and `a` lacks an implementation
  --> src/mdtest_snippet.py:64:7
   |
64 | class HasAbstract(Protocol):
   |       --------------------- `HasAbstract` declared here


error[abstract-method-in-final-class]: Final class `HasAbstract2Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:119:7
    |
118 |   @final
    |   ------
119 |   class HasAbstract2Sub(HasAbstract2): ...  # snapshot: abstract-method-in-final-class
    |         ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:68:5
    |
 68 | /     def a(self) -> int:
 69 | |         pass
    | |____________- `a` declared as abstract on superclass `HasAbstract2`
info: `HasAbstract2.a` is implicitly abstract because `HasAbstract2` is a `Protocol` class and `a` lacks an implementation
  --> src/mdtest_snippet.py:67:7
   |
67 | class HasAbstract2(Protocol):
   |       ---------------------- `HasAbstract2` declared here


error[abstract-method-in-final-class]: Final class `HasAbstract3Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:122:7
    |
121 | @final
    | ------
122 | class HasAbstract3Sub(HasAbstract4): ...  # snapshot: abstract-method-in-final-class
    |       ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:76:5
    |
 76 |     def a(self) -> int:
    |     ------------------ `a` declared as abstract on superclass `HasAbstract4`
info: `HasAbstract4.a` is implicitly abstract because `HasAbstract4` is a `Protocol` class and `a` lacks an implementation
  --> src/mdtest_snippet.py:75:7
   |
75 | class HasAbstract4(Protocol):
   |       ---------------------- `HasAbstract4` declared here
```

```py
@final
class HasAbstract4Sub(HasAbstract4): ...  # snapshot: abstract-method-in-final-class

@final
class HasAbstract5Sub(HasAbstract5): ...  # snapshot: abstract-method-in-final-class

@final
class HasAbstract6Sub(HasAbstract6): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `HasAbstract4Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:124:7
    |
123 | @final
    | ------
124 | class HasAbstract4Sub(HasAbstract4): ...  # snapshot: abstract-method-in-final-class
    |       ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:76:5
    |
 76 |     def a(self) -> int:
    |     ------------------ `a` declared as abstract on superclass `HasAbstract4`
info: `HasAbstract4.a` is implicitly abstract because `HasAbstract4` is a `Protocol` class and `a` lacks an implementation
  --> src/mdtest_snippet.py:75:7
   |
75 | class HasAbstract4(Protocol):
   |       ---------------------- `HasAbstract4` declared here


error[abstract-method-in-final-class]: Final class `HasAbstract5Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:127:7
    |
126 | @final
    | ------
127 | class HasAbstract5Sub(HasAbstract5): ...  # snapshot: abstract-method-in-final-class
    |       ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:81:5
    |
 81 |     def a(self) -> int:
    |     ------------------ `a` declared as abstract on superclass `HasAbstract5`
info: `HasAbstract5.a` is implicitly abstract because `HasAbstract5` is a `Protocol` class and `a` lacks an implementation
  --> src/mdtest_snippet.py:80:7
   |
80 | class HasAbstract5(Protocol):
   |       ---------------------- `HasAbstract5` declared here


error[abstract-method-in-final-class]: Final class `HasAbstract6Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:130:7
    |
129 | @final
    | ------
130 | class HasAbstract6Sub(HasAbstract6): ...  # snapshot: abstract-method-in-final-class
    |       ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:86:5
    |
 86 |     def a(self) -> int:
    |     ------------------ `a` declared as abstract on superclass `HasAbstract6`
info: `HasAbstract6.a` is implicitly abstract because `HasAbstract6` is a `Protocol` class and `a` lacks an implementation
  --> src/mdtest_snippet.py:85:7
   |
85 | class HasAbstract6(Protocol):
   |       ---------------------- `HasAbstract6` declared here
```

```py
@final
class HasAbstract7Sub(HasAbstract7): ...  # snapshot: abstract-method-in-final-class

@final
class HasAbstract8Sub(HasAbstract8): ...  # snapshot: abstract-method-in-final-class

@final
class HasAbstract9Sub(HasAbstract9): ...  # snapshot: abstract-method-in-final-class

@final
class HasAbstract10Sub(HasAbstract10): ...  # snapshot: abstract-method-in-final-class
```

```snapshot
error[abstract-method-in-final-class]: Final class `HasAbstract7Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:132:7
    |
131 |   @final
    |   ------
132 |   class HasAbstract7Sub(HasAbstract7): ...  # snapshot: abstract-method-in-final-class
    |         ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:98:5
    |
 98 | /     def a(self) -> int:
 99 | |         raise NotImplementedError
    | |_________________________________- `a` declared as abstract on superclass `HasAbstract7`
info: `HasAbstract7.a` is implicitly abstract because `HasAbstract7` is a `Protocol` class and `a` lacks an implementation
  --> src/mdtest_snippet.py:97:7
   |
97 | class HasAbstract7(Protocol):
   |       ---------------------- `HasAbstract7` declared here


error[abstract-method-in-final-class]: Final class `HasAbstract8Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:135:7
    |
134 |   @final
    |   ------
135 |   class HasAbstract8Sub(HasAbstract8): ...  # snapshot: abstract-method-in-final-class
    |         ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:102:5
    |
102 | /     def a(self) -> int:
103 | |         raise NotImplementedError()
    | |___________________________________- `a` declared as abstract on superclass `HasAbstract8`
info: `HasAbstract8.a` is implicitly abstract because `HasAbstract8` is a `Protocol` class and `a` lacks an implementation
   --> src/mdtest_snippet.py:101:7
    |
101 | class HasAbstract8(Protocol):
    |       ---------------------- `HasAbstract8` declared here


error[abstract-method-in-final-class]: Final class `HasAbstract9Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:138:7
    |
137 | @final
    | ------
138 | class HasAbstract9Sub(HasAbstract9): ...  # snapshot: abstract-method-in-final-class
    |       ^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:106:5
    |
106 |     def a(self) -> int:
    |     ------------------ `a` declared as abstract on superclass `HasAbstract9`
info: `HasAbstract9.a` is implicitly abstract because `HasAbstract9` is a `Protocol` class and `a` lacks an implementation
   --> src/mdtest_snippet.py:105:7
    |
105 | class HasAbstract9(Protocol):
    |       ---------------------- `HasAbstract9` declared here


error[abstract-method-in-final-class]: Final class `HasAbstract10Sub` has unimplemented abstract methods
   --> src/mdtest_snippet.py:141:7
    |
140 | @final
    | ------
141 | class HasAbstract10Sub(HasAbstract10): ...  # snapshot: abstract-method-in-final-class
    |       ^^^^^^^^^^^^^^^^ `a` is unimplemented
    |
   ::: src/mdtest_snippet.py:111:5
    |
111 |     def a(self) -> int:
    |     ------------------ `a` declared as abstract on superclass `HasAbstract10`
info: `HasAbstract10.a` is implicitly abstract because `HasAbstract10` is a `Protocol` class and `a` lacks an implementation
   --> src/mdtest_snippet.py:110:7
    |
110 | class HasAbstract10(Protocol):
    |       ----------------------- `HasAbstract10` declared here
```

### `Protocol` methods in stub files are never implicitly abstract

Methods in stub files are generally allowed to have stub bodies, so methods on `Protocol` classes in
stub files are only inferred as being abstract if they are explicitly decorated with
`@abstractmethod`:

`stub.pyi`:

```pyi
from abc import abstractmethod
from typing import Protocol

class Abstract(Protocol):
    @abstractmethod
    def a(self) -> int: ...

class NotAbstract(Protocol):
    def a(self) -> int: ...
```

`main.py`:

```py
from typing import final
from stub import Abstract, NotAbstract

@final
class Bad(Abstract): ...  # error: [abstract-method-in-final-class]

@final
class Fine(NotAbstract): ...
```

### `@final` `Protocol` classes are excluded

We allow `@final` `Protocol` classes to have unimplemented abstract methods. Unlike non-`Protocol`
classes, it is possible to subtype a `Protocol` class without explicitly subclassing it, so an
`@final` `Protocol` class with unimplemented abstract methods is not inherently broken in the same
way as an `@final` non-`Protocol` class:

```py
from typing import final, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

class Base(Protocol):
    def abstract(self) -> int: ...

@final
class Sub(Base, Protocol):  # No error
    def also_abstract(self) -> int: ...

# This is rejected:
#
# error: [subclass-of-final-class]
class SubclassesSub(Sub): ...

# But this is fine:
class ImplementsSubWithoutSubclassing:
    def abstract(self) -> int:
        return 42

    def also_abstract(self) -> int:
        return 56

static_assert(is_subtype_of(ImplementsSubWithoutSubclassing, Sub))
```

### Fully implemented final class is fine

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @abstractmethod
    def foo(self) -> int: ...
    @abstractmethod
    def bar(self) -> str: ...

@final
class FullyImplemented(Base):
    def foo(self) -> int:
        return 42

    def bar(self) -> str:
        return "hello"
```

### Abstract method in grandparent class

```py
from abc import ABC, abstractmethod
from typing import final

class GrandParent(ABC):
    @abstractmethod
    def method(self) -> int: ...

class Parent(GrandParent):
    pass

@final
class Child(Parent):  # snapshot: abstract-method-in-final-class
    pass
```

```snapshot
error[abstract-method-in-final-class]: Final class `Child` has unimplemented abstract methods
  --> src/mdtest_snippet.py:12:7
   |
 5 | /     @abstractmethod
 6 | |     def method(self) -> int: ...
   | |________________________________- `method` declared as abstract on superclass `GrandParent`
 7 |
 8 |   class Parent(GrandParent):
 9 |       pass
10 |
11 |   @final
   |   ------
12 |   class Child(Parent):  # snapshot: abstract-method-in-final-class
   |         ^^^^^ `method` is unimplemented
```

### Abstract method re-abstracted after concrete implementation

An abstract method can be overridden as concrete in a middle class, then re-declared as abstract in
a subclass. A `@final` class inheriting from that subclass must implement it.

```py
from abc import ABC, abstractmethod
from typing import final

class GreatGrandparent(ABC):
    @abstractmethod
    def f(self): ...

class Grandparent(GreatGrandparent):
    def f(self): ...

class Parent(Grandparent):
    @abstractmethod
    def f(self): ...

@final
class Child(Parent):  # error: [abstract-method-in-final-class]
    pass
```

### Abstract method implemented via dynamic class

A dynamic class created with `type()` can provide concrete implementations of abstract methods.

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @abstractmethod
    def foo(self) -> int: ...

DynamicMiddle = type("DynamicMiddle", (Base,), {"foo": lambda self: 42})

@final
class Final(DynamicMiddle):  # No error; `foo` is implemented by `DynamicMiddle`
    pass
```

### Abstract method implemented via a synthesized method

```py
from abc import ABC, abstractmethod
from dataclasses import dataclass
from functools import total_ordering
from typing import final

class AbstractOrdered(ABC):
    @abstractmethod
    def __lt__(self, other): ...

@final
@dataclass(order=True)
class ConcreteOrdered(AbstractOrdered): ...  # fine

# total_ordering does not override a comparison method
# if it already exists in the MRO, even if the one that
# exists in the MRO is abstract!
@final
@total_ordering
class AlsoConcreteOrdered(AbstractOrdered):  # error: [abstract-method-in-final-class]
    def __gt__(self, other): ...
```

### Non-final class with unimplemented abstract methods is fine

Non-final classes are allowed to have unimplemented abstract methods, as they can be implemented by
subclasses.

```py
from abc import ABC, abstractmethod

class Base(ABC):
    @abstractmethod
    def foo(self) -> int: ...

class Derived(Base):  # No error - not final, can be subclassed
    pass
```

### Enum classes are implicitly final

Enum classes cannot be subclassed if they have any members, so they are treated as final.

```py
from abc import abstractmethod
from enum import Enum

class Stringable:
    @abstractmethod
    def stringify(self) -> str: ...

class MyEnum(Stringable, Enum):  # error: [abstract-method-in-final-class]
    A = 1
    B = 2
```

### A `@final` class that directly defines an abstract method

A `@final` class that directly defines an `@abstractmethod` is equally invalid, since the method can
never be implemented by a subclass.

```py
from abc import abstractmethod
from typing import final

@final
class Broken:  # error: [abstract-method-in-final-class]
    @abstractmethod
    def foo(self) -> int: ...
```

### Abstract property

A `@final` class must also implement abstract properties.

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @property
    @abstractmethod
    def value(self) -> int: ...

@final
class Good(Base):
    @property
    def value(self) -> int:
        return 42

@final
class Bad(Base):  # error: [abstract-method-in-final-class]
    pass
```

A property with an abstract setter (but concrete getter) is also abstract:

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @property
    def value(self) -> int:
        return 42

    @value.setter
    @abstractmethod
    def value(self, v: int) -> None: ...

@final
class Good(Base):
    @Base.value.setter
    def value(self, v: int) -> None:
        pass

@final
class Bad(Base):  # error: [abstract-method-in-final-class]
    pass
```

Similarly, a property with an abstract deleter (but concrete getter and setter) is also abstract:

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @property
    def value(self) -> int:
        return 42

    @value.setter
    def value(self, v: int) -> None:
        pass

    @value.deleter
    @abstractmethod
    def value(self) -> None: ...

@final
class Good(Base):
    @Base.value.deleter
    def value(self) -> None:
        pass

@final
class Bad(Base):  # error: [abstract-method-in-final-class]
    pass
```

### Binding overrides abstract property

A binding like `f = 42` does override an abstract property, because the class attribute provides a
concrete value that will be returned when accessing the property. An annotated assignment with a
value (`f: int = 42`) also overrides the abstract property.

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @property
    @abstractmethod
    def f(self) -> int: ...

@final
class Child1(Base):
    f = 42  # OK: binding overrides the abstract property

@final
class Child2(Base):
    f: int = 42  # OK: annotated assignment with value also overrides
```

### Annotation doesn't override abstract method

A simple annotation like `method: int` shadows the name but doesn't actually implement the abstract
method. Attempting to instantiate the class will still fail at runtime. The diagnostic identifies
the abstract declaration and explains why the attribute annotation does not implement it.

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @abstractmethod
    def method(self) -> int: ...

@final
# snapshot: abstract-method-in-final-class
class Bad(Base):
    method: int  # error: [incompatible-attribute-override]
```

```snapshot
error[abstract-method-in-final-class]: Final class `Bad` has unimplemented abstract methods
  --> src/mdtest_snippet.py:10:7
   |
 5 | /     @abstractmethod
 6 | |     def method(self) -> int: ...
   | |________________________________- `method` declared as abstract on superclass `Base`
 7 |
 8 |   @final
   |   ------
 9 |   # snapshot: abstract-method-in-final-class
10 |   class Bad(Base):
   |         ^^^ `method` is unimplemented
info: The instance-attribute annotation for `method` does not override the abstract method
help: Either assign a value or add `ClassVar` to this declaration
  --> src/mdtest_snippet.py:11:5
   |
11 |     method: int  # error: [incompatible-attribute-override]
   |     ------ Instance-attribute declaration
```

The same applies to abstract properties:

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @property
    @abstractmethod
    def f(self) -> int: ...

@final
# snapshot: abstract-method-in-final-class
class BadChild(Base):
    f: int
```

```snapshot
error[abstract-method-in-final-class]: Final class `BadChild` has unimplemented abstract methods
  --> src/mdtest_snippet.py:22:7
   |
18 |     def f(self) -> int: ...
   |         - `f` declared as abstract on superclass `Base`
19 |
20 | @final
   | ------
21 | # snapshot: abstract-method-in-final-class
22 | class BadChild(Base):
   |       ^^^^^^^^ `f` is unimplemented
info: The instance-attribute annotation for `f` does not override the abstract method
help: Either assign a value or add `ClassVar` to this declaration
  --> src/mdtest_snippet.py:23:5
   |
23 |     f: int
   |     - Instance-attribute declaration
```

But we make an exception here for `ClassVar` annotations: we assume in this case that the user will
dynamically patch the attribute onto the class (e.g., using a metaclass):

```py
from typing import ClassVar

@final
class GoodChild(Base):  # fine
    f: ClassVar[int]
```

### Abstract classmethod

A `@final` class must also implement abstract classmethods.

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @classmethod
    @abstractmethod
    def make(cls) -> "Base": ...

@final
class Good(Base):
    @classmethod
    def make(cls) -> "Good":
        return cls()

@final
class Bad(Base):  # error: [abstract-method-in-final-class]
    pass
```

### Abstract staticmethod

A `@final` class must also implement abstract staticmethods.

```py
from abc import ABC, abstractmethod
from typing import final

class Base(ABC):
    @staticmethod
    @abstractmethod
    def create() -> int: ...

@final
class Good(Base):
    @staticmethod
    def create() -> int:
        return 42

@final
class Bad(Base):  # error: [abstract-method-in-final-class]
    pass
```

### Deprecated abstract decorators

The `abc.abstractproperty`, `abc.abstractclassmethod`, and `abc.abstractstaticmethod` decorators are
deprecated since Python 3.3 and not currently detected in `@final` classes.

```py
from abc import (
    ABC,
    abstractproperty,  # error: [deprecated]
    abstractclassmethod,  # error: [deprecated]
    abstractstaticmethod,  # error: [deprecated]
)
from typing import final

class Base(ABC):
    @abstractproperty  # error: [deprecated]
    def value(self) -> int:
        return 0
    # error: [invalid-argument-type]
    @abstractclassmethod  # error: [deprecated]
    def make(cls) -> "Base":
        raise NotImplementedError

    @abstractstaticmethod  # error: [deprecated]
    def create() -> int:
        return 0

@final
# TODO: should emit [abstract-method-in-final-class] for `value`, `make`, and `create`
class Bad(Base):
    pass
```

### Diagnostic when there are many abstract methods

If the class has many unimplemented abstract methods, we do not list them all unless the user has
specified `--verbose`:

```toml
verbose = false
```

```py
from abc import ABC, abstractmethod
from typing import final

@final
# snapshot: abstract-method-in-final-class
class Abstract(ABC):
    @abstractmethod
    def aaaaaaaaaa(self) -> int: ...
    @abstractmethod
    def bbbbbbbb(self) -> int: ...
    @abstractmethod
    def cccccccc(self) -> int: ...
    @abstractmethod
    def ddddddddd(self) -> int: ...
    @abstractmethod
    def eeeeeeeee(self) -> int: ...
    @abstractmethod
    def ffffffff(self) -> int: ...
    @abstractmethod
    def ggggggg(self) -> int: ...
    @abstractmethod
    def hhhhhhhh(self) -> int: ...
    @abstractmethod
    def iiiiiiiii(self) -> int: ...
    @abstractmethod
    def kkkkkkkkkk(self) -> int: ...
```

```snapshot
error[abstract-method-in-final-class]: Final class `Abstract` has unimplemented abstract methods
 --> src/mdtest_snippet.py:6:7
  |
4 |   @final
  |   ------
5 |   # snapshot: abstract-method-in-final-class
6 |   class Abstract(ABC):
  |         ^^^^^^^^ 10 abstract methods are unimplemented, including `aaaaaaaaaa`, `bbbbbbbb` and `cccccccc`
7 | /     @abstractmethod
8 | |     def aaaaaaaaaa(self) -> int: ...
  | |____________________________________- `aaaaaaaaaa` declared as abstract
info: Use `--verbose` to see all 10 unimplemented abstract methods
```

### Diagnostic when there are many abstract methods and `--verbose` has been specified

If the class has many unimplemented abstract methods, we still list them all if the user has
specified `--verbose`:

```toml
verbose = true
```

```py
from abc import ABC, abstractmethod
from typing import final

@final
# snapshot: abstract-method-in-final-class
class Abstract(ABC):
    @abstractmethod
    def aaaaaaaaaa(self) -> int: ...
    @abstractmethod
    def bbbbbbbb(self) -> int: ...
    @abstractmethod
    def cccccccc(self) -> int: ...
    @abstractmethod
    def ddddddddd(self) -> int: ...
    @abstractmethod
    def eeeeeeeee(self) -> int: ...
    @abstractmethod
    def ffffffff(self) -> int: ...
    @abstractmethod
    def ggggggg(self) -> int: ...
    @abstractmethod
    def hhhhhhhh(self) -> int: ...
    @abstractmethod
    def iiiiiiiii(self) -> int: ...
    @abstractmethod
    def kkkkkkkkkk(self) -> int: ...
```

```snapshot
error[abstract-method-in-final-class]: Final class `Abstract` has unimplemented abstract methods
 --> src/mdtest_snippet.py:6:7
  |
4 |   @final
  |   ------
5 |   # snapshot: abstract-method-in-final-class
6 |   class Abstract(ABC):
  |         ^^^^^^^^ Abstract methods `aaaaaaaaaa`, `bbbbbbbb`, `cccccccc`, `ddddddddd`, `eeeeeeeee`, `ffffffff`, `ggggggg`, `hhhhhhhh`, `iiiiiiiii` and `kkkkkkkkkk` are unimplemented
7 | /     @abstractmethod
8 | |     def aaaaaaaaaa(self) -> int: ...
  | |____________________________________- `aaaaaaaaaa` declared as abstract
info: rule `abstract-method-in-final-class` is enabled by default
```
