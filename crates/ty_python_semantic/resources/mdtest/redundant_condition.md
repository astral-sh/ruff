# Detection of boolean tests that are always truthy or always falsy

A common error in Python is to accidentally test truthiness of the wrong object: for example
`if func:` (which is always true) where `if func():` was intended, or `if coroutine():` where
`if await coroutine():` was intended. By default, ty alerts the user to these errors with the error
code `redundant-condition`, but only if the inferred type of the object is not assignable to `int`
and has fixed truthiness. This heuristic catches the `if func` and `if coroutine()` cases, while
avoiding false positives on cases such as `if DEBUG:` where `DEBUG = 0` or `DEBUG = False` is a
constant.

The remaining cases -- where the inferred type is assignable to `int`, or only short-circuit
evaluation or the value of a numeric literal makes the condition's truthiness fixed -- are covered
by a separate, stricter rule (`redundant-condition-strict`).

```toml
[environment]
python-version = "3.14"
python-platform = "linux"

[rules]
redundant-condition-strict = "error"
```

## Basic cases

We catch testing a function without calling it:

```py
def func(): ...

if func:  # snapshot: redundant-condition
    pass
```

```snapshot
warning[redundant-condition]: Function `func` is always truthy
 --> src/mdtest_snippet.py:3:4
  |
3 | if func:  # snapshot: redundant-condition
  |    ^^^^ Did you mean to call this function?
help: Replace with `func()`
  |
2 |
  - if func:  # snapshot: redundant-condition
3 + if func():  # snapshot: redundant-condition
4 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

And testing a method without calling it:

```py
class Foo:
    def bar(self) -> bool:
        return True

    def baz(self):
        if self.bar:  # snapshot: redundant-condition
            pass
```

```snapshot
warning[redundant-condition]: Method `Foo.bar` is always truthy
  --> src/mdtest_snippet.py:10:12
   |
10 |         if self.bar:  # snapshot: redundant-condition
   |            ^^^^^^^^ Did you mean to call this method?
help: Replace with `self.bar()`
   |
9  |     def baz(self):
   -         if self.bar:  # snapshot: redundant-condition
10 +         if self.bar():  # snapshot: redundant-condition
11 |             pass
   |
note: This is an unsafe fix and may change runtime behavior
```

And testing a generator expression without executing it:

```py
def work(items: list[int]):
    filtered = (item for item in items if item < 42)
    if filtered:  # snapshot: redundant-condition
        pass
    # error: [redundant-condition] "Object of type `GeneratorType[int, None, None]` is always truthy"
    assert filtered
```

```snapshot
warning[redundant-condition]: A generator is always truthy
  --> src/mdtest_snippet.py:14:8
   |
14 |     if filtered:  # snapshot: redundant-condition
   |        ^^^^^^^^ Inferred type `GeneratorType[int, None, None]` is always truthy
help: Did you mean to use `any()`?
   |
13 |     filtered = (item for item in items if item < 42)
   -     if filtered:  # snapshot: redundant-condition
14 +     if any(filtered):  # snapshot: redundant-condition
15 |         pass
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

And testing an awaitable without awaiting it:

```py
async def coroutine(): ...
async def main():
    if coroutine():  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:20:8
   |
20 |     if coroutine():  # snapshot: redundant-condition
   |        ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
   |
19 | async def main():
   -     if coroutine():  # snapshot: redundant-condition
20 +     if await coroutine():  # snapshot: redundant-condition
21 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

And testing a tuple that is known to always be empty or non-empty:

```py
class Foo:
    def __init__(self):
        self.two_element_tuple: tuple[int, int] = (423, 432)
        self.at_least_one_element: tuple[int, *tuple[int, ...]] = (42,)
        self.at_least_two_elements: tuple[int, int, *tuple[int, ...]] = (42, 42)
        self.no_elements: tuple[()] = ()

    def other_method(self):
        if self.two_element_tuple:  # snapshot: redundant-condition
            pass
        if self.at_least_one_element:  # snapshot: redundant-condition
            pass
        if self.at_least_two_elements:  # snapshot: redundant-condition
            pass
        if self.no_elements:  # snapshot: redundant-condition
            pass

        # error: [redundant-condition] "Object of type `tuple[int, *tuple[int, ...]]` is always truthy"
        assert self.at_least_one_element
        # error: [redundant-condition] "Object of type `tuple[int, int, *tuple[int, ...]]` is always truthy"
        assert self.at_least_two_elements
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:30:12
   |
30 |         if self.two_element_tuple:  # snapshot: redundant-condition
   |            ^^^^^^^^^^^^^^^^^^^^^^ Inferred type `tuple[int, int]` is always truthy


warning[redundant-condition]: A tuple with >=1 element is always truthy
  --> src/mdtest_snippet.py:32:12
   |
32 |         if self.at_least_one_element:  # snapshot: redundant-condition
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type `tuple[int, *tuple[int, ...]]` is always truthy


warning[redundant-condition]: A tuple with >=2 elements is always truthy
  --> src/mdtest_snippet.py:34:12
   |
34 |         if self.at_least_two_elements:  # snapshot: redundant-condition
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type `tuple[int, int, *tuple[int, ...]]` is always truthy


warning[redundant-condition]: An empty tuple is always falsy
  --> src/mdtest_snippet.py:36:12
   |
36 |         if self.no_elements:  # snapshot: redundant-condition
   |            ^^^^^^^^^^^^^^^^ Inferred type `tuple[()]` is always falsy
```

Annotating a variable as `tuple[X]` is almost always a mistake (the user almost always meant to
write `tuple[X, ...]`), so we point to the annotation and suggest an arbitrary-length tuple instead:

```py
class Bar:
    def __init__(self):
        self.single_element_tuple: tuple[int] = (42,)

    def first_method(self):
        self.single_element_tuple = (56,)

    def other_method(self, y: tuple[str]):
        if self.single_element_tuple:  # snapshot: redundant-condition
            pass

        if y:  # snapshot: redundant-condition
            pass
```

```snapshot
warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:51:12
   |
51 |         if self.single_element_tuple:  # snapshot: redundant-condition
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type `tuple[int]` is always truthy
   |
  ::: src/mdtest_snippet.py:45:36
   |
45 |         self.single_element_tuple: tuple[int] = (42,)
   |                                    ----------
   |                                    |
   |                                    Inferred as a 1-element tuple due to this annotation
   |                                    Did you mean `tuple[int, ...]`?


warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:54:12
   |
50 |     def other_method(self, y: tuple[str]):
   |                               ----------
   |                               |
   |                               Inferred as a 1-element tuple due to this annotation
   |                               Did you mean `tuple[str, ...]`?
51 |         if self.single_element_tuple:  # snapshot: redundant-condition
52 |             pass
53 |
54 |         if y:  # snapshot: redundant-condition
   |            ^ Inferred type `tuple[str]` is always truthy
```

If the original tuple annotation was variadic, our suggested hint suggests a variadic replacement:

```py
def f(*args: *tuple[int]):
    if args:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:57:8
   |
56 | def f(*args: *tuple[int]):
   |              -----------
   |              |
   |              Inferred as a 1-element tuple due to this annotation
   |              Did you mean `*tuple[int, ...]`?
57 |     if args:  # snapshot: redundant-condition
   |        ^^^^ Inferred type `tuple[int]` is always truthy
```

And testing `None`:

```py
X = None

if X:  # snapshot: redundant-condition
    pass
```

```snapshot
warning[redundant-condition]: `None` is always falsy
  --> src/mdtest_snippet.py:61:4
   |
61 | if X:  # snapshot: redundant-condition
   |    ^
```

And testing a string that is known to always be truthy or always be falsy:

```py
x = "foo"
y = ""

if x:  # snapshot: redundant-condition
    pass

if y:  # snapshot: redundant-condition
    pass

dictionary = {"foo": "bar"}

# error: [redundant-condition] "Expression `dictionary["foo"]` is always truthy (has type `Literal["bar"]`)"
if dictionary["foo"]:
    pass

# error: [redundant-condition] "String literal "this asserts that a string literal is truthy -- strange, but it comes up in the ecosystem" is always truthy"
assert "this asserts that a string literal is truthy -- strange, but it comes up in the ecosystem"
```

```snapshot
warning[redundant-condition]: A nonempty string is always truthy
  --> src/mdtest_snippet.py:66:4
   |
66 | if x:  # snapshot: redundant-condition
   |    ^ Inferred type `Literal["foo"]` is always truthy


warning[redundant-condition]: An empty string is always falsy
  --> src/mdtest_snippet.py:69:4
   |
69 | if y:  # snapshot: redundant-condition
   |    ^ Inferred type `Literal[""]` is always falsy
```

or even a union of strings that is known to always be truthy:

```py
from typing import Literal

def f(x: Literal["a", "b"]):
    if x:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: A nonempty string is always truthy
  --> src/mdtest_snippet.py:83:8
   |
83 |     if x:  # snapshot: redundant-condition
   |        ^ Inferred type `Literal["a", "b"]` is always truthy
```

and testing a `TypedDict` that is known to always be truthy:

```py
from typing import TypedDict, NotRequired, Required

class NeverEmpty(TypedDict):
    x: int
    y: str

class AlsoNeverEmpty(TypedDict, total=False):
    x: Required[int]

class SometimesEmpty(TypedDict):
    x: NotRequired[int]

class AlsoSometimesEmpty(TypedDict, total=False):
    x: int

def test(
    never_empty: NeverEmpty,
    also_never_empty: AlsoNeverEmpty,
    sometimes_empty: SometimesEmpty,
    also_sometimes_empty: AlsoSometimesEmpty,
):
    if never_empty:  # snapshot: redundant-condition
        pass

    if also_never_empty:  # snapshot: redundant-condition
        pass

    if sometimes_empty:  # ok
        pass

    if also_sometimes_empty:  # ok
        pass

    assert never_empty  # error: [redundant-condition] "TypedDict `NeverEmpty` with 2 required fields is always truthy"
    assert also_never_empty  # error: [redundant-condition] "TypedDict `AlsoNeverEmpty` with 1 required field is always truthy"
    assert sometimes_empty  # ok
    assert also_sometimes_empty  # ok
```

```snapshot
warning[redundant-condition]: A TypedDict with 2 required fields is always truthy
   --> src/mdtest_snippet.py:106:8
    |
106 |     if never_empty:  # snapshot: redundant-condition
    |        ^^^^^^^^^^^ Inferred type `NeverEmpty` is always truthy
    |
   ::: src/mdtest_snippet.py:87:7
    |
 87 | class NeverEmpty(TypedDict):
    |       ---------- `NeverEmpty` defined here
 88 |     x: int
    |     ------ First required field defined here


warning[redundant-condition]: A TypedDict with 1 required field is always truthy
   --> src/mdtest_snippet.py:109:8
    |
109 |     if also_never_empty:  # snapshot: redundant-condition
    |        ^^^^^^^^^^^^^^^^ Inferred type `AlsoNeverEmpty` is always truthy
    |
   ::: src/mdtest_snippet.py:91:7
    |
 91 | class AlsoNeverEmpty(TypedDict, total=False):
    |       -------------- `AlsoNeverEmpty` defined here
 92 |     x: Required[int]
    |     ---------------- Required field declared here
```

and testing an object that is known to be always truthy due to it being `@final` and not defining
`__bool__` or `__len__`:

```py
from re import Pattern

def f(x: Pattern[str]):
    if x:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
   --> src/mdtest_snippet.py:125:8
    |
125 |     if x:  # snapshot: redundant-condition
    |        ^ Inferred type `Pattern[str]` is always truthy
info: `Pattern` instances are always truthy because `Pattern` cannot be subclassed and does not define `__bool__` or `__len__`
   --> stdlib/re.pyi:285:1
    |
285 | / @final
286 | | class Pattern(Generic[AnyStr]):
    | |______________________________^ `Pattern` defined here
```

## Classmethods wrapping callable objects

A bound classmethod is always truthy even when it wraps a callable instance instead of a Python
function. Testing the method does not call the wrapped object.

```py
class CallableObject:
    def __call__(self, cls: type[object]) -> bool:
        return False

class C:
    method = classmethod(CallableObject())

if C.method:  # error: [redundant-condition] "Method is always truthy: Did you mean to call this method?"
    pass
```

## Classmethods wrapping async callable objects

When the wrapped object's `__call__` is async, testing the bound method in an async function
suggests calling and awaiting it.

```py
class CallableObject:
    async def __call__(self, cls: type[object]) -> bool:
        return False

class C:
    method = classmethod(CallableObject())

async def check():
    if C.method:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Method is always truthy
 --> src/mdtest_snippet.py:9:8
  |
9 |     if C.method:  # snapshot: redundant-condition
  |        ^^^^^^^^ Did you mean to `await` and call this method?
help: Replace with `await C.method()`
   |
8  | async def check():
   -     if C.method:  # snapshot: redundant-condition
9  +     if await C.method():  # snapshot: redundant-condition
10 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Enum instances

An enum with members is implicitly final, so its instances are always truthy if the enum defines
neither `__bool__` nor `__len__`.

```py
from enum import Enum

class Choice(Enum):
    FIRST = 1
    SECOND = 2

def f(choice: Choice):
    if choice:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:8:8
  |
8 |     if choice:  # snapshot: redundant-condition
  |        ^^^^^^ Inferred type `Choice` is always truthy
info: `Choice` instances are always truthy because `Choice` cannot be subclassed and does not define `__bool__` or `__len__`
 --> src/mdtest_snippet.py:3:7
  |
3 | class Choice(Enum):
  |       ^^^^^^^^^^^^ `Choice` defined here
info: `Choice` cannot be subclassed because it is an `Enum` subclass and defines enum members
```

## Inherited required `TypedDict` fields

A required field makes a `TypedDict` nonempty even when the field is inherited from a class in
another module. The diagnostic points to the inherited field's declaration in that module.

`base.py`:

```py
from typing import TypedDict

class Base(TypedDict):
    value: int
```

`child.py`:

```py
from base import Base

class Child(Base):
    pass

def check(value: Child):
    if value:  # snapshot: redundant-condition
        pass
    assert value  # error: [redundant-condition] "TypedDict `Child` with 1 required field is always truthy"
```

```snapshot
warning[redundant-condition]: A TypedDict with 1 required field is always truthy
 --> src/child.py:7:8
  |
7 |     if value:  # snapshot: redundant-condition
  |        ^^^^^ Inferred type `Child` is always truthy
  |
 ::: src/child.py:3:7
  |
3 | class Child(Base):
  |       ----- `Child` defined here
  |
 ::: src/base.py:4:5
  |
4 |     value: int
  |     ---------- Required field declared here
```

## Required keys established by narrowing

A key-presence check can narrow an open `TypedDict` to an unnamed schema with required keys. The
diagnostic describes the number of required fields without inventing a class name.

```py
from typing import TypedDict

class Record(TypedDict):
    pass

def check(value: Record):
    if "x" in value:
        if value:  # error: [redundant-condition] "A TypedDict with 1 required field is always truthy"
            pass
```

## One-element tuple annotation hints

A named tuple or another tuple subclass can deliberately have exactly one element. An annotation
naming that class is not a mistaken use of `tuple[T]`, so we report its truthiness without
suggesting an arbitrary-length tuple annotation.

```py
from typing import NamedTuple

class Record(NamedTuple):
    value: int

class SingleTuple(tuple[int]):
    pass

def check(record: Record, single: SingleTuple):
    if record:  # snapshot: redundant-condition
        print(record.value)
    if single:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:10:8
   |
10 |     if record:  # snapshot: redundant-condition
   |        ^^^^^^ Inferred type `Record` is always truthy
   |
  ::: src/mdtest_snippet.py:3:7
   |
 3 | class Record(NamedTuple):
   |       ------ `Record` defined here


warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:12:8
   |
12 |     if single:  # snapshot: redundant-condition
   |        ^^^^^^ Inferred type `SingleTuple` is always truthy
   |
  ::: src/mdtest_snippet.py:6:7
   |
 6 | class SingleTuple(tuple[int]):
   |       ----------- `SingleTuple` defined here
```

An implicit type alias for `tuple[T]` still refers to the built-in tuple type, so it remains
eligible for the annotation hint.

```py
IntTuple = tuple[int]

def check_alias(value: IntTuple):
    if value:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:17:8
   |
16 | def check_alias(value: IntTuple):
   |                        --------
   |                        |
   |                        Inferred as a 1-element tuple due to this annotation
   |                        Did you mean `tuple[int, ...]`?
17 |     if value:  # snapshot: redundant-condition
   |        ^^^^^ Inferred type `tuple[int]` is always truthy
```

The diagnostic still explains the one-element annotation when the suggested replacement would
contain notation that cannot be used in a Python annotation, such as a type variable's scope suffix.
In these cases, we omit the replacement suggestion, including when the type variable is nested
inside another generic type.

```py
def check_generic[T](value: tuple[T]):
    if value:  # snapshot: redundant-condition
        pass

def check_nested_generic[T](value: tuple[list[T]]):
    if value:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:20:8
   |
19 | def check_generic[T](value: tuple[T]):
   |                             -------- Inferred as a 1-element tuple due to this annotation
20 |     if value:  # snapshot: redundant-condition
   |        ^^^^^ Inferred type `tuple[T@check_generic]` is always truthy


warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:24:8
   |
23 | def check_nested_generic[T](value: tuple[list[T]]):
   |                                    -------------- Inferred as a 1-element tuple due to this annotation
24 |     if value:  # snapshot: redundant-condition
   |        ^^^^^ Inferred type `tuple[list[T@check_nested_generic]]` is always truthy
```

Captured variables retain the annotation hint when their type comes from a declaration in the
enclosing scope:

```py
def outer():
    value: tuple[int]

    def inner():
        if value:  # snapshot: redundant-condition
            pass
```

```snapshot
warning[redundant-condition]: A 1-element tuple is always truthy
  --> src/mdtest_snippet.py:30:12
   |
27 |     value: tuple[int]
   |            ----------
   |            |
   |            Inferred as a 1-element tuple due to this annotation
   |            Did you mean `tuple[int, ...]`?
28 |
29 |     def inner():
30 |         if value:  # snapshot: redundant-condition
   |            ^^^^^ Inferred type `tuple[int]` is always truthy
```

## Tuple annotations in dependencies

A one-element tuple annotation in a dependency also explains why the condition is redundant. The
suggestion refers to the dependency's author, since the annotation is outside first-party code.

```toml
[environment]
python = "/.venv"
```

`/.venv/<path-to-site-packages>/records.pyi`:

```pyi
values: tuple[str]
```

`main.py`:

```py
import records

if records.values:  # snapshot: redundant-condition
    pass
```

```snapshot
warning[redundant-condition]: A 1-element tuple is always truthy
 --> src/main.py:3:4
  |
3 | if records.values:  # snapshot: redundant-condition
  |    ^^^^^^^^^^^^^^ Inferred type `tuple[str]` is always truthy
  |
 ::: .venv/<path-to-site-packages>/records.pyi:1:9
  |
1 | values: tuple[str]
  |         ----------
  |         |
  |         Inferred as a 1-element tuple due to this annotation
  |         The author of this code might have meant `tuple[str, ...]`?
```

## Other boolean contexts

Redundant conditions are not merely detected in `if`-statement tests. They are also detected in
unary `not` operations, `while` loops, `assert` statements, `if` expressions, `match` guards, and
comprehension `if` tests. When an `and` or `or` expression is used as a condition, each operand is
checked.

An `and` or `or` expression used to compute a value is exempt. The assignments to `b` and `c` below
therefore produce no diagnostic, while the corresponding `if` conditions do.

```py
def coinflip() -> bool:
    return True

def func(): ...

if not func:  # error: [redundant-condition]
    pass

if not not func:  # error: [redundant-condition]
    pass

a = True if func else False  # error: [redundant-condition]

if coinflip() if func else False:  # error: [redundant-condition]
    pass

b = func and coinflip()  # ok

if func and coinflip():  # error: [redundant-condition]
    pass

c = func or coinflip()  # ok

if func or coinflip():  # error: [redundant-condition]
    pass

[x for x in range(3) if func]  # error: [redundant-condition]

def function(flag: bool):
    if flag:
        pass
    elif func:  # error: [redundant-condition]
        pass

def _():
    assert func  # error: [redundant-condition]

def _():
    while func and coinflip():  # error: [redundant-condition]
        pass

def _():
    while not (func and coinflip()):  # error: [redundant-condition]
        pass
```

An always-falsy `match` guard makes its `case` body unreachable. We add a secondary annotation to
the first nontrivial statement's first line to note this. An always-truthy guard leaves its case
body reachable, meanwhile, so no secondary annotation is added in this case:

```py
def f(x: str | int, empty: tuple[()]):
    match x:
        case str() if empty:  # snapshot: redundant-condition
            pass
            print(
                "unreachable",
            )
        case int() if func:  # snapshot: redundant-condition
            print("reachable")
```

```snapshot
warning[redundant-condition]: An empty tuple is always falsy
  --> src/mdtest_snippet.py:47:23
   |
47 |         case str() if empty:  # snapshot: redundant-condition
   |                       ^^^^^ Inferred type `tuple[()]` is always falsy
48 |             pass
49 |             print(
   |             ------ This statement is unreachable


warning[redundant-condition]: Function `func` is always truthy
  --> src/mdtest_snippet.py:52:23
   |
52 |         case int() if func:  # snapshot: redundant-condition
   |                       ^^^^ Did you mean to call this function?
help: Replace with `func()`
   |
51 |             )
   -         case int() if func:  # snapshot: redundant-condition
52 +         case int() if func():  # snapshot: redundant-condition
53 |             print("reachable")
   |
note: This is an unsafe fix and may change runtime behavior
```

An always-falsy loop condition similarly makes the loop body unreachable:

```py
def _(empty: tuple[()]):
    while empty:  # snapshot: redundant-condition
        pass
        print(
            "unreachable",
        )
    else:
        print("reachable")
    print("still reachable")
```

```snapshot
warning[redundant-condition]: An empty tuple is always falsy
  --> src/mdtest_snippet.py:55:11
   |
55 |     while empty:  # snapshot: redundant-condition
   |           ^^^^^ Inferred type `tuple[()]` is always falsy
56 |         pass
57 |         print(
   |         ------ This statement is unreachable
```

The same is true for `match` guards:

```py
def negated_guard(nonempty: tuple[str, str]):
    match nonempty:
        case _ if not nonempty:  # snapshot: redundant-condition
            print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:65:23
   |
65 |         case _ if not nonempty:  # snapshot: redundant-condition
   |                       ^^^^^^^^ Inferred type `tuple[str, str]` is always truthy
66 |             print("unreachable")
   |             -------------------- This statement is unreachable
```

The condition of a loop guard can be false because it negates an always-truthy operand. The
diagnostic identifies the operand, and we also add a secondary annotation identifying the code that
cannot execute:

```py
def negated_loop(nonempty: tuple[str, str]):
    while not nonempty:  # snapshot: redundant-condition
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:68:15
   |
68 |     while not nonempty:  # snapshot: redundant-condition
   |               ^^^^^^^^ Inferred type `tuple[str, str]` is always truthy
69 |         print("unreachable")
   |         -------------------- This statement is unreachable
```

Negating an empty tuple makes a loop condition true. Without a reachable `break`, the statement
after the loop is unreachable:

```py
def negated_infinite_loop(empty: tuple[()]):
    while not empty:  # snapshot: redundant-condition
        print("reachable")
    print("unreachable")
```

```snapshot
warning[redundant-condition]: An empty tuple is always falsy
  --> src/mdtest_snippet.py:71:15
   |
71 |     while not empty:  # snapshot: redundant-condition
   |               ^^^^^ Inferred type `tuple[()]` is always falsy
72 |         print("reachable")
73 |     print("unreachable")
   |     -------------------- This following statement is unreachable
```

## Unreachable `else` suites for `while` loops

The `else` suite of a `while` loop is only reachable if the loop condition can be falsy. Here,
`nonempty` is always truthy, so the `else` suite is unreachable. The `break` exits the loop without
running the `else` suite, allowing the final `print` to run:

```py
def loop_else(nonempty: tuple[int, int]):
    while nonempty:  # snapshot: redundant-condition
        break
    else:
        "Some documentation about this branch"

        print(
            "unreachable",
        )
    print("reachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
 --> src/mdtest_snippet.py:2:11
  |
2 |     while nonempty:  # snapshot: redundant-condition
  |           ^^^^^^^^ Inferred type `tuple[int, int]` is always truthy
3 |         break
4 |     else:
5 |         "Some documentation about this branch"
6 |
7 |         print(
  |         ------ This statement is unreachable
```

Without a reachable `break`, both the `else` suite and the following statements are unreachable:

```py
def infinite_loop(value: int):
    while isinstance(value, int):  # snapshot: redundant-condition-strict
        print("loop body")
    else:
        print("unreachable else")

    print("unreachable following statement")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:12:11
   |
12 |     while isinstance(value, int):  # snapshot: redundant-condition-strict
   |           ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
13 |         print("loop body")
14 |     else:
15 |         print("unreachable else")
   |         ------------------------- This statement is unreachable
16 |
17 |     print("unreachable following statement")
   |     ---------------------------------------- This following statement is also unreachable
```

A truthy operand alone does not make the `else` suite unreachable when another operand can stop the
loop; the `else` branch here is reachable and does not receive a diagnostic falsely describing it as
unreachable:

```py
def conditional_loop(nonempty: tuple[int, int], enabled: bool):
    while nonempty and enabled:  # snapshot: redundant-condition
        break
    else:
        print("reachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:19:11
   |
19 |     while nonempty and enabled:  # snapshot: redundant-condition
   |           ^^^^^^^^ Inferred type `tuple[int, int]` is always truthy
```

## Unreachable cases after always-true match guards

An irrefutable pattern with an always-true guard selects its case whenever it is reached. The
diagnostic points to the first later case with a nontrivial body, skipping cases containing only
`pass`:

```py
def catchall(value: object, nonempty: tuple[int, int]):
    match value:
        case _ if nonempty:  # snapshot: redundant-condition
            print("selected")
        case str():
            pass
        case int():
            print(
                "unreachable",
            )
        case bytes():
            print("Also unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
 --> src/mdtest_snippet.py:3:19
  |
3 |           case _ if nonempty:  # snapshot: redundant-condition
  |                     ^^^^^^^^ Inferred type `tuple[int, int]` is always truthy
4 |               print("selected")
5 |           case str():
6 |               pass
7 | /         case int():
8 | |             print(
  | |__________________- This following branch is unreachable
```

A [capture pattern](https://docs.python.org/3/reference/compound_stmts.html#capture-patterns) is
also irrefutable. Boolean guards diagnosed by the strict rule receive the same annotation:

```py
def capture(value: object, number: int):
    match value:
        case captured if isinstance(number, int):  # snapshot: redundant-condition-strict
            print(captured)
        case _:
            print("unreachable")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:15:26
   |
15 |           case captured if isinstance(number, int):  # snapshot: redundant-condition-strict
   |                            ^^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
16 |               print(captured)
17 | /         case _:
18 | |             print("unreachable")
   | |________________________________- This following branch is unreachable
```

An always-true guard on a refutable pattern does not prevent later cases from matching; we do not
describe any code as unreachable here:

```py
def refutable(value: object, nonempty: tuple[int, int]):
    match value:
        case int() if nonempty:  # snapshot: redundant-condition
            print("integer")
        case _:
            print("reachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:21:23
   |
21 |         case int() if nonempty:  # snapshot: redundant-condition
   |                       ^^^^^^^^ Inferred type `tuple[int, int]` is always truthy
```

An irrefutable pattern can also fall through when its guard has ambiguous truthiness. We do not
describe any code as unreachable here, as a diagnostic on one truthy operand does not imply that the
whole guard succeeds:

```py
def conditional_guard(value: object, nonempty: tuple[int, int], enabled: bool):
    match value:
        case _ if nonempty and enabled:  # snapshot: redundant-condition
            print("selected")
        case _:
            print("reachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:27:19
   |
27 |         case _ if nonempty and enabled:  # snapshot: redundant-condition
   |                   ^^^^^^^^ Inferred type `tuple[int, int]` is always truthy
```

## Always truthy values appearing later in compound conditions

A subexpression in a compound condition can be inferred as always truthy or always falsy even if the
condition overall is inferred as having ambiguous truthiness. We still report these subexpressions:

```py
def func(): ...
def compound_statement_conditions(flag: bool, other: bool):
    if flag and func:  # snapshot: redundant-condition
        pass

    if other:
        pass
    elif flag and func:  # error: [redundant-condition]
        pass

    while flag and func:  # error: [redundant-condition]
        break

    match flag:
        case bool() if flag and func:  # error: [redundant-condition]
            pass

def compound_expression_conditions(flag: bool):
    selected = True if flag and func else False  # snapshot: redundant-condition
    filtered = [value for value in range(1) if flag and func]  # error: [redundant-condition]
    result = flag and func

def compound_assertion_condition(flag: bool):
    assert flag and func  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Function `func` is always truthy
 --> src/mdtest_snippet.py:3:17
  |
3 |     if flag and func:  # snapshot: redundant-condition
  |                 ^^^^ Did you mean to call this function?
help: Replace with `func()`
  |
2 | def compound_statement_conditions(flag: bool, other: bool):
  -     if flag and func:  # snapshot: redundant-condition
3 +     if flag and func():  # snapshot: redundant-condition
4 |         pass
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Function `func` is always truthy
  --> src/mdtest_snippet.py:19:33
   |
19 |     selected = True if flag and func else False  # snapshot: redundant-condition
   |                                 ^^^^ Did you mean to call this function?
help: Replace with `func()`
   |
18 | def compound_expression_conditions(flag: bool):
   -     selected = True if flag and func else False  # snapshot: redundant-condition
19 +     selected = True if flag and func() else False  # snapshot: redundant-condition
20 |     filtered = [value for value in range(1) if flag and func]  # error: [redundant-condition]
   |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Function `func` is always truthy
  --> src/mdtest_snippet.py:24:21
   |
24 |     assert flag and func  # snapshot: redundant-condition
   |                     ^^^^ Did you mean to call this function?
help: Replace with `func()`
   |
23 | def compound_assertion_condition(flag: bool):
   -     assert flag and func  # snapshot: redundant-condition
24 +     assert flag and func()  # snapshot: redundant-condition
   |
note: This is an unsafe fix and may change runtime behavior
```

## Chained comparison conditions

A comparison chain used directly as a condition is always false if any comparison is always false,
even when an earlier comparison returns an object with mutable truthiness. The condition below
always fails because `1 < 0` is false.

```py
class Comparable:
    def __lt__(self, other: int) -> object: ...

def direct_condition(value: Comparable):
    reveal_type(value < 1 < 0)  # revealed: ~AlwaysTruthy
    reveal_type(bool(value < 1 < 0))  # revealed: bool

    # Short-circuiting makes the direct condition always false, despite the standalone types above.
    if value < 1 < 0:  # error: [redundant-condition-strict]
        pass

def negated_condition(value: Comparable):
    reveal_type(not (value < 1 < 0))  # revealed: bool
    reveal_type(bool(not (value < 1 < 0)))  # revealed: bool

    # Short-circuiting makes the direct condition always true, despite the standalone types above.
    if not (value < 1 < 0):  # snapshot: redundant-condition-strict
        pass
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:17:8
   |
17 |     if not (value < 1 < 0):  # snapshot: redundant-condition-strict
   |        ^^^^^^^^^^^^^^^^^^^ Inferred type is `bool`
```

Calling a `lambda` to obtain the first operand does not change the comparison chain's outcome. Both
`if` and `while` conditions remain always false, even though the `lambda` causes their statements to
be inferred separately from the surrounding suite.

```py
def lambda_conditions(value: Comparable):
    if (lambda: value)() < 1 < 0:  # error: [redundant-condition-strict] "is always false"
        pass
    while (lambda: value)() < 1 < 0:  # error: [redundant-condition-strict] "is always false"
        pass
```

The comparison's truthiness is also preserved when it occurs inside a walrus expression. Here, the
comparison always selects the `else` branch, independently of the enclosing call's result.

```py
def consume(value: bool) -> bool:
    return value

def walrus_condition(value: Comparable):
    # error: [redundant-condition-strict] "Condition `value < 1 < 0` is always false"
    if consume(saved := True if value < 1 < 0 else False):
        pass
```

An always-false condition is exempt when its body raises an exception, since this can be a
deliberate defensive check. This exemption also applies when the condition is always false because
of short-circuit evaluation.

```py
def defensive_condition(value: Comparable):
    if value < 1 < 0:  # ok
        raise ValueError
```

Saving the chain's result, or negating it outside a condition, can cause an intermediate object's
truthiness to be tested twice. Its truthiness can change between those tests, so neither test below
has fixed truthiness.

```py
def saved_condition(value: Comparable):
    saved = value < 1 < 0
    reveal_type(saved)  # revealed: ~AlwaysTruthy
    reveal_type(bool(saved))  # revealed: bool

    if saved:  # ok
        pass
    return not (value < 1 < 0)  # ok
```

## Conditional expressions used as conditions

Using `a if flag else b` as a condition tests the truthiness of `a` when `flag` is true, or `b`
otherwise. We report uncalled functions in either position, even when the complete condition has
ambiguous truthiness. Reporting an uncalled function in a subexpression suppresses a second
diagnostic on the complete condition.

```py
def ready() -> bool:
    return False

def uncalled_functions(flag: bool):
    if ready if flag else False:  # error: [redundant-condition]
        pass
    if False if flag else ready:  # error: [redundant-condition]
        pass
    if ready if flag else True:  # error: [redundant-condition]
        pass
    assert ready if flag else False  # error: [redundant-condition]
```

The `not` operator also tests truthiness, so we report the uncalled function in
`not (ready if flag else False)`. `not` expressions are flagged in all contexts, not just
`if`/`elif`/`while`/`assert` tests:

```py
def negated_expression(flag: bool) -> bool:
    return not (ready if flag else False)  # error: [redundant-condition]
```

Passing a function as an argument does not test its truthiness. Here, `callable()` checks whether
`ready` or `None` can be called, so there is no redundant truthiness test of `ready`:

```py
def callable_check(flag: bool):
    if callable(ready if flag else None):  # ok
        pass
```

Boolean branches inside an assertion remain exempt, since the assertion can defend against
incorrectly typed runtime values. Outside assertions, an always-true conditional expression is
reported as a whole:

```py
def boolean_branches(value: int, flag: bool):
    assert isinstance(value, int) if flag else True  # ok

    # error: [redundant-condition-strict]
    if isinstance(value, int) if flag else True:
        pass
```

Both branches of this conditional expression are truthy when evaluated directly as conditions. Even
if `value` has mutable truthiness, `value or True` short-circuits directly to the loop body when
`value` is truthy and evaluates `True` otherwise.

```py
def conditional_expression(value: object, flag: bool):
    # error: [redundant-condition-strict]
    while True if flag else (value or True):
        break
```

## Edge cases

### Falsy tuple subclasses

A nonempty tuple subclass can still be falsy if it overrides `__bool__`:

```py
from typing import Literal

class FalsyTuple(tuple[int, int]):
    def __bool__(self) -> Literal[False]:
        return False

def check_falsy_tuple(value: FalsyTuple):
    if value:  # error: [redundant-condition] "Object of type `FalsyTuple` is always falsy"
        pass
```

### Call fixes for asynchronous functions

Simply calling an asynchronous function would not resolve the redundant condition: the function must
be called *and* awaited, so this is what the autofix suggests:

```py
async def coroutine(): ...
async def inspect_async_function():
    if coroutine:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Function `coroutine` is always truthy
 --> src/mdtest_snippet.py:3:8
  |
3 |     if coroutine:  # snapshot: redundant-condition
  |        ^^^^^^^^^ Did you mean to `await` and call this function?
help: Replace with `await coroutine()`
  |
2 | async def inspect_async_function():
  -     if coroutine:  # snapshot: redundant-condition
3 +     if await coroutine():  # snapshot: redundant-condition
4 |         pass
  |
note: This is an unsafe fix and may change runtime behavior
```

### Call fixes for always-truthy return values

Calling a function with an always-truthy return value does not resolve the redundant condition --
but they still probably meant to call the function, so we still offer autofixes in these cases:

```py
from typing import Literal

def always_truthy() -> Literal[True]:
    return True

def inspect_truthy_function():
    if always_truthy:  # snapshot: redundant-condition
        pass

async def always_truthy_coro() -> Literal[True]:
    return True

async def foo():
    if always_truthy_coro:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Function `always_truthy` is always truthy
 --> src/mdtest_snippet.py:7:8
  |
7 |     if always_truthy:  # snapshot: redundant-condition
  |        ^^^^^^^^^^^^^ Did you mean to call this function?
help: Replace with `always_truthy()`
  |
6 | def inspect_truthy_function():
  -     if always_truthy:  # snapshot: redundant-condition
7 +     if always_truthy():  # snapshot: redundant-condition
8 |         pass
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Function `always_truthy_coro` is always truthy
  --> src/mdtest_snippet.py:14:8
   |
14 |     if always_truthy_coro:  # snapshot: redundant-condition
   |        ^^^^^^^^^^^^^^^^^^ Did you mean to `await` and call this function?
help: Replace with `await always_truthy_coro()`
   |
13 | async def foo():
   -     if always_truthy_coro:  # snapshot: redundant-condition
14 +     if await always_truthy_coro():  # snapshot: redundant-condition
15 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

### Call fixes for functions with parameters

If a function has parameters, we still offer a "fix", but we do not attempt to make the fix valid --
it's just to show the user visually what kind of edit we're suggesting that they make. The fix is
"display-only" to indicate that it's almost certainly incorrect:

```py
def wut(x): ...

if wut:  # snapshot: redundant-condition
    pass

async def wuttt(x): ...
async def bar():
    if wuttt:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Function `wut` is always truthy
 --> src/mdtest_snippet.py:3:4
  |
3 | if wut:  # snapshot: redundant-condition
  |    ^^^ Did you mean to call this function?
help: Replace with `wut(...)`
  |
2 |
  - if wut:  # snapshot: redundant-condition
3 + if wut(...):  # snapshot: redundant-condition
4 |     pass
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


warning[redundant-condition]: Function `wuttt` is always truthy
 --> src/mdtest_snippet.py:8:8
  |
8 |     if wuttt:  # snapshot: redundant-condition
  |        ^^^^^ Did you mean to `await` and call this function?
help: Replace with `await wuttt(...)`
  |
7 | async def bar():
  -     if wuttt:  # snapshot: redundant-condition
8 +     if await wuttt(...):  # snapshot: redundant-condition
9 |         pass
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

### Call fixes for overloaded functions

When every overload returns a coroutine, we suggest calling and awaiting the function regardless of
which overload the intended arguments select:

```py
from typing import overload

@overload
async def asynchronous(value: int) -> bool: ...
@overload
async def asynchronous(value: str) -> bool: ...
async def asynchronous(value: int | str) -> bool:
    return False

async def inspect_asynchronous_overloads():
    if asynchronous:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Function `asynchronous` is always truthy
  --> src/mdtest_snippet.py:11:8
   |
11 |     if asynchronous:  # snapshot: redundant-condition
   |        ^^^^^^^^^^^^ Did you mean to `await` and call this function?
help: Replace with `await asynchronous(...)`
   |
10 | async def inspect_asynchronous_overloads():
   -     if asynchronous:  # snapshot: redundant-condition
11 +     if await asynchronous(...):  # snapshot: redundant-condition
12 |         pass
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

If an overload returns a non-awaitable value, calling and awaiting the function might be invalid. We
suggest only calling the function in this case:

```py
@overload
def mixed() -> bool: ...
@overload
async def mixed(value: int) -> bool: ...
def mixed(value: int | None = None):
    return False if value is None else asynchronous(value)

async def inspect_mixed_overloads():
    if mixed:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Function `mixed` is always truthy
  --> src/mdtest_snippet.py:21:8
   |
21 |     if mixed:  # snapshot: redundant-condition
   |        ^^^^^ Did you mean to call this function?
help: Replace with `mixed(...)`
   |
20 | async def inspect_mixed_overloads():
   -     if mixed:  # snapshot: redundant-condition
21 +     if mixed(...):  # snapshot: redundant-condition
22 |         pass
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

### Call fixes for synchronous functions with gradual or `Never` return types

Synchronous functions returning `Any`, an inferred `Unknown`, or `Never` are not known to return
coroutines. We suggest calling them without adding `await`, even inside an asynchronous function. An
alias to `Never` has the same behavior as `Never` itself.

```py
from typing import Any, Never

def unannotated():
    return False

def dynamic() -> Any:
    return False

def terminate() -> Never:
    raise RuntimeError

type Bottom = Never

def terminate_via_alias() -> Bottom:
    raise RuntimeError

async def check_synchronous_functions():
    if unannotated:  # snapshot: redundant-condition
        pass
    if dynamic:  # snapshot: redundant-condition
        pass
    if terminate:  # snapshot: redundant-condition
        pass
    if terminate_via_alias:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Function `unannotated` is always truthy
  --> src/mdtest_snippet.py:18:8
   |
18 |     if unannotated:  # snapshot: redundant-condition
   |        ^^^^^^^^^^^ Did you mean to call this function?
help: Replace with `unannotated()`
   |
17 | async def check_synchronous_functions():
   -     if unannotated:  # snapshot: redundant-condition
18 +     if unannotated():  # snapshot: redundant-condition
19 |         pass
   |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Function `dynamic` is always truthy
  --> src/mdtest_snippet.py:20:8
   |
20 |     if dynamic:  # snapshot: redundant-condition
   |        ^^^^^^^ Did you mean to call this function?
help: Replace with `dynamic()`
   |
19 |         pass
   -     if dynamic:  # snapshot: redundant-condition
20 +     if dynamic():  # snapshot: redundant-condition
21 |         pass
   |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Function `terminate` is always truthy
  --> src/mdtest_snippet.py:22:8
   |
22 |     if terminate:  # snapshot: redundant-condition
   |        ^^^^^^^^^ Did you mean to call this function?
help: Replace with `terminate()`
   |
21 |         pass
   -     if terminate:  # snapshot: redundant-condition
22 +     if terminate():  # snapshot: redundant-condition
23 |         pass
   |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Function `terminate_via_alias` is always truthy
  --> src/mdtest_snippet.py:24:8
   |
24 |     if terminate_via_alias:  # snapshot: redundant-condition
   |        ^^^^^^^^^^^^^^^^^^^ Did you mean to call this function?
help: Replace with `terminate_via_alias()`
   |
23 |         pass
   -     if terminate_via_alias:  # snapshot: redundant-condition
24 +     if terminate_via_alias():  # snapshot: redundant-condition
25 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

A call that never returns has no condition to diagnose:

```py
async def check_nonreturning_call():
    if terminate():
        pass
```

### Call fixes for synchronous functions returning coroutines

A synchronous function can explicitly return a coroutine. Calling and awaiting that function is a
valid suggestion:

```py
from types import CoroutineType
from typing import Any

async def coroutine() -> bool:
    return True

def make_coroutine() -> CoroutineType[Any, Any, bool]:
    return coroutine()

async def check_coroutine_factory():
    if make_coroutine:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Function `make_coroutine` is always truthy
  --> src/mdtest_snippet.py:11:8
   |
11 |     if make_coroutine:  # snapshot: redundant-condition
   |        ^^^^^^^^^^^^^^ Did you mean to `await` and call this function?
help: Replace with `await make_coroutine()`
   |
10 | async def check_coroutine_factory():
   -     if make_coroutine:  # snapshot: redundant-condition
11 +     if await make_coroutine():  # snapshot: redundant-condition
12 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes in synchronous functions and lambdas

An awaitable in a synchronous function or a lambda still produces a diagnostic, but suggesting
`await` would create invalid syntax, so we also do not add an autofix here:

```py
async def coroutine(): ...
def inspect_synchronous_awaitable():
    if coroutine():  # snapshot: redundant-condition
        pass

async def inspect_lambda_awaitable():
    return lambda: True if coroutine() else False  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:3:8
  |
3 |     if coroutine():  # snapshot: redundant-condition
  |        ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:7:28
  |
7 |     return lambda: True if coroutine() else False  # snapshot: redundant-condition
  |                            ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
```

### `await` fixes in comprehensions and generator expressions

Awaiting an expression is valid within a comprehension in an asynchronous function or within a
generator expression:

```py
async def coroutine(): ...
async def inspect_comprehension_awaitable():
    return [value for value in range(1) if coroutine()]  # snapshot: redundant-condition

def inspect_generator_awaitable():
    return (value for value in range(1) if coroutine())  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:3:44
  |
3 |     return [value for value in range(1) if coroutine()]  # snapshot: redundant-condition
  |                                            ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
2 | async def inspect_comprehension_awaitable():
  -     return [value for value in range(1) if coroutine()]  # snapshot: redundant-condition
3 +     return [value for value in range(1) if await coroutine()]  # snapshot: redundant-condition
4 |
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:6:44
  |
6 |     return (value for value in range(1) if coroutine())  # snapshot: redundant-condition
  |                                            ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
5 | def inspect_generator_awaitable():
  -     return (value for value in range(1) if coroutine())  # snapshot: redundant-condition
6 +     return (value for value in range(1) if await coroutine())  # snapshot: redundant-condition
  |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes for assignment expressions

Assignment expressions need parentheses so the assignment still happens before awaiting its result:

```py
async def coroutine(): ...
async def inspect_named_awaitable():
    if value := coroutine():  # snapshot: redundant-condition-strict
        pass
```

```snapshot
error[redundant-condition-strict]: Condition is always truthy
 --> src/mdtest_snippet.py:3:8
  |
3 |     if value := coroutine():  # snapshot: redundant-condition-strict
  |        ^^^^^^^^^^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
2 | async def inspect_named_awaitable():
  -     if value := coroutine():  # snapshot: redundant-condition-strict
3 +     if await (value := coroutine()):  # snapshot: redundant-condition-strict
4 |         pass
  |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes for unary and binary operations

Unary and binary operations need parentheses so the entire original expression is awaited:

```py
class AwaitableOperations:
    async def __neg__(self) -> bool:
        return True

    async def __add__(self, other: object) -> bool:
        return True

async def inspect_awaitable_operations(value: AwaitableOperations):
    if -value:  # snapshot: redundant-condition
        pass

    if value + value:  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:9:8
  |
9 |     if -value:  # snapshot: redundant-condition
  |        ^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
   |
8  | async def inspect_awaitable_operations(value: AwaitableOperations):
   -     if -value:  # snapshot: redundant-condition
9  +     if await (-value):  # snapshot: redundant-condition
10 |         pass
   |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:12:8
   |
12 |     if value + value:  # snapshot: redundant-condition
   |        ^^^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
   |
11 |
   -     if value + value:  # snapshot: redundant-condition
12 +     if await (value + value):  # snapshot: redundant-condition
13 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes in conditional expressions

When a conditional expression is tested for truthiness, each awaitable branch receives its own
`await` fix:

```py
async def coroutine(): ...
async def inspect_conditional_awaitable(flag: bool):
    if (
        coroutine()  # snapshot: redundant-condition
        if flag
        else coroutine()  # snapshot: redundant-condition
    ):
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:4:9
  |
4 |         coroutine()  # snapshot: redundant-condition
  |         ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
3 |     if (
  -         coroutine()  # snapshot: redundant-condition
4 +         await coroutine()  # snapshot: redundant-condition
5 |         if flag
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:6:14
  |
6 |         else coroutine()  # snapshot: redundant-condition
  |              ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
5 |         if flag
  -         else coroutine()  # snapshot: redundant-condition
6 +         else await coroutine()  # snapshot: redundant-condition
7 |     ):
  |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes for already-awaited expressions

An expression that has already been awaited needs parentheses before adding another `await`:

```py
from types import CoroutineType
from typing import Any

async def coroutine(): ...
async def nested_coroutine() -> CoroutineType[Any, Any, bool]:
    return coroutine()

async def inspect_nested_awaitable():
    if await nested_coroutine():  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:9:8
  |
9 |     if await nested_coroutine():  # snapshot: redundant-condition
  |        ^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
   |
8  | async def inspect_nested_awaitable():
   -     if await nested_coroutine():  # snapshot: redundant-condition
9  +     if await (await nested_coroutine()):  # snapshot: redundant-condition
10 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes in annotations and type parameters

Annotations, type aliases, type-parameter bounds, and generic class bases cannot contain `await`,
even when they appear inside an asynchronous function. This includes the first iterable of a
comprehension or generator expression in an annotation, which is evaluated in the enclosing scope.
Their diagnostics therefore have no autofix:

```py
from typing import Annotated

async def coroutine(): ...

class Base: ...

async def inspect_restricted_awaitable_contexts():
    type Alias = Annotated[int, 1 if coroutine() else 0]  # snapshot: redundant-condition

    class Generic[T: Annotated[int, 1 if coroutine() else 0]]:  # snapshot: redundant-condition
        pass

    def generic[T: Annotated[int, 1 if coroutine() else 0]]():  # snapshot: redundant-condition
        pass

    type GenericAlias[T: Annotated[int, 1 if coroutine() else 0]] = list[T]  # snapshot: redundant-condition

    class GenericBase[T](Base if coroutine() else Base):  # snapshot: redundant-condition
        pass

    def nested(value: Annotated[int, 1 if coroutine() else 0]):  # snapshot: redundant-condition
        pass

    def returned() -> Annotated[int, 1 if coroutine() else 0]:  # snapshot: redundant-condition
        return 1

    variable: Annotated[int, 1 if coroutine() else 0]  # snapshot: redundant-condition
    first_iterable: Annotated[int, [value for value in ([1] if coroutine() else [])]]  # snapshot: redundant-condition

    list_comprehension: Annotated[int, [value for value in range(1) if coroutine()]]  # snapshot: redundant-condition
    set_comprehension: Annotated[int, {value for value in range(1) if coroutine()}]  # snapshot: redundant-condition
    dict_comprehension: Annotated[int, {value: value for value in range(1) if coroutine()}]  # snapshot: redundant-condition

    def nested_comprehension(
        value: Annotated[int, [item for item in range(1) if coroutine()]],  # snapshot: redundant-condition
    ):
        pass

    def nested_comprehension_first_iterable(
        value: Annotated[int, [item for item in ([1] if coroutine() else [])]],  # snapshot: redundant-condition
    ):
        pass

    def returned_comprehension() -> Annotated[
        int, [value for value in range(1) if coroutine()]  # snapshot: redundant-condition
    ]:
        return 1

    def returned_generator_first_iterable() -> Annotated[
        int, (value for value in ([1] if coroutine() else []))  # snapshot: redundant-condition
    ]:
        return 1

class AnnotatedHolder:
    async def inspect(self):
        self.value: Annotated[int, 1 if coroutine() else 0]  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:8:38
  |
8 |     type Alias = Annotated[int, 1 if coroutine() else 0]  # snapshot: redundant-condition
  |                                      ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:10:42
   |
10 |     class Generic[T: Annotated[int, 1 if coroutine() else 0]]:  # snapshot: redundant-condition
   |                                          ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:13:40
   |
13 |     def generic[T: Annotated[int, 1 if coroutine() else 0]]():  # snapshot: redundant-condition
   |                                        ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:16:46
   |
16 |     type GenericAlias[T: Annotated[int, 1 if coroutine() else 0]] = list[T]  # snapshot: redundant-condition
   |                                              ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:18:34
   |
18 |     class GenericBase[T](Base if coroutine() else Base):  # snapshot: redundant-condition
   |                                  ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:21:43
   |
21 |     def nested(value: Annotated[int, 1 if coroutine() else 0]):  # snapshot: redundant-condition
   |                                           ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:24:43
   |
24 |     def returned() -> Annotated[int, 1 if coroutine() else 0]:  # snapshot: redundant-condition
   |                                           ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:27:35
   |
27 |     variable: Annotated[int, 1 if coroutine() else 0]  # snapshot: redundant-condition
   |                                   ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:28:64
   |
28 |     first_iterable: Annotated[int, [value for value in ([1] if coroutine() else [])]]  # snapshot: redundant-condition
   |                                                                ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:30:72
   |
30 |     list_comprehension: Annotated[int, [value for value in range(1) if coroutine()]]  # snapshot: redundant-condition
   |                                                                        ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:31:71
   |
31 |     set_comprehension: Annotated[int, {value for value in range(1) if coroutine()}]  # snapshot: redundant-condition
   |                                                                       ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:32:79
   |
32 |     dict_comprehension: Annotated[int, {value: value for value in range(1) if coroutine()}]  # snapshot: redundant-condition
   |                                                                               ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:35:61
   |
35 |         value: Annotated[int, [item for item in range(1) if coroutine()]],  # snapshot: redundant-condition
   |                                                             ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:40:57
   |
40 |         value: Annotated[int, [item for item in ([1] if coroutine() else [])]],  # snapshot: redundant-condition
   |                                                         ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:45:46
   |
45 |         int, [value for value in range(1) if coroutine()]  # snapshot: redundant-condition
   |                                              ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:50:42
   |
50 |         int, (value for value in ([1] if coroutine() else []))  # snapshot: redundant-condition
   |                                          ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:56:41
   |
56 |         self.value: Annotated[int, 1 if coroutine() else 0]  # snapshot: redundant-condition
   |                                         ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
```

### `await` fixes in generator expressions inside annotations

A generator expression introduces a scope where `await` is valid even when the generator appears
inside an annotation. This also permits awaiting in the first iterable of a comprehension nested in
the generator's body:

```py
from typing import Annotated

async def coroutine(): ...
async def inspect_generator_annotations():
    direct: Annotated[int, (value for value in range(1) if coroutine())]  # snapshot: redundant-condition
    nested: Annotated[int, ([value for value in ([1] if coroutine() else [])] for _ in range(1))]  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:5:60
  |
5 |     direct: Annotated[int, (value for value in range(1) if coroutine())]  # snapshot: redundant-condition
  |                                                            ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
4 | async def inspect_generator_annotations():
  -     direct: Annotated[int, (value for value in range(1) if coroutine())]  # snapshot: redundant-condition
5 +     direct: Annotated[int, (value for value in range(1) if await coroutine())]  # snapshot: redundant-condition
6 |     nested: Annotated[int, ([value for value in ([1] if coroutine() else [])] for _ in range(1))]  # snapshot: redundant-condition
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:6:57
  |
6 |     nested: Annotated[int, ([value for value in ([1] if coroutine() else [])] for _ in range(1))]  # snapshot: redundant-condition
  |                                                         ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
5 |     direct: Annotated[int, (value for value in range(1) if coroutine())]  # snapshot: redundant-condition
  -     nested: Annotated[int, ([value for value in ([1] if coroutine() else [])] for _ in range(1))]  # snapshot: redundant-condition
6 +     nested: Annotated[int, ([value for value in ([1] if await coroutine() else [])] for _ in range(1))]  # snapshot: redundant-condition
  |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes in class bases and parameter defaults

Non-generic class bases and function parameter defaults can contain `await` when they are evaluated
in an asynchronous function, even if the function being defined has type parameters:

```py
async def coroutine(): ...

class Base: ...

async def inspect_allowed_definition_awaitables():
    class NongenericBase(Base if coroutine() else Base):  # snapshot: redundant-condition
        pass

    def generic_default[T](value: int = 1 if coroutine() else 0):  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:6:34
  |
6 |     class NongenericBase(Base if coroutine() else Base):  # snapshot: redundant-condition
  |                                  ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
5 | async def inspect_allowed_definition_awaitables():
  -     class NongenericBase(Base if coroutine() else Base):  # snapshot: redundant-condition
6 +     class NongenericBase(Base if await coroutine() else Base):  # snapshot: redundant-condition
7 |         pass
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:9:46
  |
9 |     def generic_default[T](value: int = 1 if coroutine() else 0):  # snapshot: redundant-condition
  |                                              ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
   |
8  |
   -     def generic_default[T](value: int = 1 if coroutine() else 0):  # snapshot: redundant-condition
9  +     def generic_default[T](value: int = 1 if await coroutine() else 0):  # snapshot: redundant-condition
10 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes in runtime type expressions and annotated assignment values

Type expressions used as runtime values and the values of annotated assignments are ordinary Python
expressions, so they can contain `await` inside an asynchronous function:

```py
from typing import Annotated

async def coroutine(): ...
async def inspect_runtime_type_expressions():
    alias = list[Annotated[int, 1 if coroutine() else 0]]  # snapshot: redundant-condition
    value: int = 1 if coroutine() else 0  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:5:38
  |
5 |     alias = list[Annotated[int, 1 if coroutine() else 0]]  # snapshot: redundant-condition
  |                                      ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
4 | async def inspect_runtime_type_expressions():
  -     alias = list[Annotated[int, 1 if coroutine() else 0]]  # snapshot: redundant-condition
5 +     alias = list[Annotated[int, 1 if await coroutine() else 0]]  # snapshot: redundant-condition
6 |     value: int = 1 if coroutine() else 0  # snapshot: redundant-condition
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:6:23
  |
6 |     value: int = 1 if coroutine() else 0  # snapshot: redundant-condition
  |                       ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
5 |     alias = list[Annotated[int, 1 if coroutine() else 0]]  # snapshot: redundant-condition
  -     value: int = 1 if coroutine() else 0  # snapshot: redundant-condition
6 +     value: int = 1 if await coroutine() else 0  # snapshot: redundant-condition
  |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes in compound conditions

An awaitable in the final operand of a compound condition still receives an autofix when the
condition as a whole has ambiguous truthiness:

```py
async def coroutine(): ...
async def inspect_compound_awaitable(flag: bool):
    if flag and coroutine():  # snapshot: redundant-condition
        pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:3:17
  |
3 |     if flag and coroutine():  # snapshot: redundant-condition
  |                 ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
help: Did you mean to `await` this expression?
  |
2 | async def inspect_compound_awaitable(flag: bool):
  -     if flag and coroutine():  # snapshot: redundant-condition
3 +     if flag and await coroutine():  # snapshot: redundant-condition
4 |         pass
  |
note: This is an unsafe fix and may change runtime behavior
```

### `await` fixes at module scope

Python modules do not allow top-level `await`, so awaitable conditions at module scope have no
autofix:

```py
async def coroutine(): ...

if coroutine():  # snapshot: redundant-condition
    pass
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:3:4
  |
3 | if coroutine():  # snapshot: redundant-condition
  |    ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, Unknown]` is always truthy
```

## `await` fixes in nested comprehensions before Python 3.11

Before Python 3.11, an asynchronous comprehension cannot implicitly make its containing
comprehension or generator expression asynchronous. Adding `await` in these nested conditions would
therefore produce invalid syntax, so their diagnostics have no autofix.

```toml
[environment]
python-version = "3.10"
python-platform = "linux"

[rules]
redundant-condition-strict = "error"
```

```py
async def predicate() -> bool:
    return False

def nested_in_generators():
    lists = ([item for item in [1] if predicate()] for _ in [1])  # snapshot: redundant-condition
    sets = ({item for item in [1] if predicate()} for _ in [1])  # snapshot: redundant-condition
    dicts = ({item: item for item in [1] if predicate()} for _ in [1])  # snapshot: redundant-condition

async def nested_in_list():
    return [[item for item in [1] if predicate()] for _ in [1]]  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:5:39
  |
5 |     lists = ([item for item in [1] if predicate()] for _ in [1])  # snapshot: redundant-condition
  |                                       ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:6:38
  |
6 |     sets = ({item for item in [1] if predicate()} for _ in [1])  # snapshot: redundant-condition
  |                                      ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:7:45
  |
7 |     dicts = ({item: item for item in [1] if predicate()} for _ in [1])  # snapshot: redundant-condition
  |                                             ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:10:38
   |
10 |     return [[item for item in [1] if predicate()] for _ in [1]]  # snapshot: redundant-condition
   |                                      ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
```

A containing generator that already uses `await` is asynchronous, so awaiting a nested condition is
valid even on Python 3.10. A condition directly inside a generator also remains eligible.

```py
def already_async_generator():
    return ([item for item in [1] if predicate()] for _ in [1] if await predicate())  # snapshot: redundant-condition

def direct_generator():
    return (item for item in [1] if predicate())  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:12:38
   |
12 |     return ([item for item in [1] if predicate()] for _ in [1] if await predicate())  # snapshot: redundant-condition
   |                                      ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
   |
11 | def already_async_generator():
   -     return ([item for item in [1] if predicate()] for _ in [1] if await predicate())  # snapshot: redundant-condition
12 +     return ([item for item in [1] if await predicate()] for _ in [1] if await predicate())  # snapshot: redundant-condition
13 |
   |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
  --> src/mdtest_snippet.py:15:37
   |
15 |     return (item for item in [1] if predicate())  # snapshot: redundant-condition
   |                                     ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
   |
14 | def direct_generator():
   -     return (item for item in [1] if predicate())  # snapshot: redundant-condition
15 +     return (item for item in [1] if await predicate())  # snapshot: redundant-condition
   |
note: This is an unsafe fix and may change runtime behavior
```

## `await` fixes in nested comprehensions on Python 3.11

Python 3.11 allows a nested asynchronous comprehension to make its enclosing comprehension or
generator expression asynchronous. Both conditions below can therefore receive an `await` fix.

```toml
[environment]
python-version = "3.11"
python-platform = "linux"

[rules]
redundant-condition-strict = "error"
```

```py
async def predicate() -> bool:
    return False

def nested_in_generator():
    return ([item for item in [1] if predicate()] for _ in [1])  # snapshot: redundant-condition

async def nested_in_list():
    return [[item for item in [1] if predicate()] for _ in [1]]  # snapshot: redundant-condition
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:5:38
  |
5 |     return ([item for item in [1] if predicate()] for _ in [1])  # snapshot: redundant-condition
  |                                      ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
  |
4 | def nested_in_generator():
  -     return ([item for item in [1] if predicate()] for _ in [1])  # snapshot: redundant-condition
5 +     return ([item for item in [1] if await predicate()] for _ in [1])  # snapshot: redundant-condition
6 |
  |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.py:8:38
  |
8 |     return [[item for item in [1] if predicate()] for _ in [1]]  # snapshot: redundant-condition
  |                                      ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
  |
7 | async def nested_in_list():
  -     return [[item for item in [1] if predicate()] for _ in [1]]  # snapshot: redundant-condition
8 +     return [[item for item in [1] if await predicate()] for _ in [1]]  # snapshot: redundant-condition
  |
note: This is an unsafe fix and may change runtime behavior
```

## Notebook cells

Notebook cells do allow top-level `await`, so the same condition receives an autofix there:

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": [
        "async def coroutine() -> bool:\n",
        "    return False\n",
        "\n",
        "if coroutine():  # snapshot: redundant-condition\n",
        "    pass\n"
      ]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```

```snapshot
warning[redundant-condition]: Condition is always truthy
 --> src/mdtest_snippet.ipynb:cell 1:4:4
  |
4 | if coroutine():  # snapshot: redundant-condition
  |    ^^^^^^^^^^^ Inferred type `CoroutineType[Any, Any, bool]` is always truthy
help: Did you mean to `await` this expression?
 ::: cell 1
  |
3 |
  - if coroutine():  # snapshot: redundant-condition
4 + if await coroutine():  # snapshot: redundant-condition
5 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

## Strict version

Our stricter `redundant-condition-strict` rule extends this logic to boolean and integer tests:

```py
from typing import Literal

def f(x: Literal[1, 2]):
    if x > 5:  # error: [redundant-condition-strict]
        pass

    if x:  # snapshot: redundant-condition-strict
        pass

def g(flag: bool, some_bytes: bytes):
    if flag:
        pass
    elif some_bytes[0] == b"\x1e":  # snapshot: redundant-condition-strict
        pass
```

```snapshot
error[redundant-condition-strict]: Condition is always truthy
 --> src/mdtest_snippet.py:7:8
  |
7 |     if x:  # snapshot: redundant-condition-strict
  |        ^ Inferred type `Literal[1, 2]` is always truthy


error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:13:10
   |
13 |     elif some_bytes[0] == b"\x1e":  # snapshot: redundant-condition-strict
   |          -------------^^^^-------
   |          |                |
   |          |                Has type `Literal[b"\x1e"]`
   |          Has type `int`
```

We offer bespoke diagnostics for common mistakes such as accidentally comparing a string with a
bytestring:

```py
def falsy(flag: bool):
    if flag:
        pass
    elif "foo" == b"foo":  # snapshot: redundant-condition-strict
        pass
```

```snapshot
error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:18:10
   |
18 |     elif "foo" == b"foo":  # snapshot: redundant-condition-strict
   |          -----^^^^------
   |          |        |
   |          |        Instance of `bytes`
   |          Instance of `str`
```

Or comparing a number with a string:

```py
x = 1
if x == "1":  # snapshot: redundant-condition-strict
    pass
```

```snapshot
error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:21:4
   |
21 | if x == "1":  # snapshot: redundant-condition-strict
   |    -^^^^---
   |    |    |
   |    |    Instance of `str`
   |    Instance of `int`
```

Or testing the length of a tuple that always has a fixed length:

```py
def test(x: tuple[int]):  # the user probably meant to use `tuple[int, ...]` here
    # error: [redundant-condition-strict] "`x` always has length 1"
    if len(x) == 1:
        pass

    if len(x) == 2:  # snapshot: redundant-condition-strict
        pass
```

```snapshot
error[redundant-condition-strict]: `x` always has length 1
  --> src/mdtest_snippet.py:28:8
   |
23 | def test(x: tuple[int]):  # the user probably meant to use `tuple[int, ...]` here
   |             ----------
   |             |
   |             Inferred as a 1-element tuple due to this annotation
   |             Did you mean `tuple[int, ...]`?
24 |     # error: [redundant-condition-strict] "`x` always has length 1"
25 |     if len(x) == 1:
26 |         pass
27 |
28 |     if len(x) == 2:  # snapshot: redundant-condition-strict
   |        ^^^^-^^^^^^
   |            |
   |            Has type `tuple[int]`
```

We avoid annotating the inferred types of comparison conditions for very obvious AST literals such
as the `None` keyword or number-literal expressions, including signed numbers:

```py
def f(x: None):
    if x is None:  # snapshot: redundant-condition-strict
        pass

    if x == 3:  # snapshot: redundant-condition-strict
        pass

    if x == -3:  # snapshot: redundant-condition-strict
        pass

    if x == +3:  # snapshot: redundant-condition-strict
        pass
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:31:8
   |
31 |     if x is None:  # snapshot: redundant-condition-strict
   |        -^^^^^^^^
   |        |
   |        Has type `None`


error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:34:8
   |
34 |     if x == 3:  # snapshot: redundant-condition-strict
   |        -^^^^^
   |        |
   |        Has type `None`


error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:37:8
   |
37 |     if x == -3:  # snapshot: redundant-condition-strict
   |        -^^^^^^
   |        |
   |        Has type `None`


error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:40:8
   |
40 |     if x == +3:  # snapshot: redundant-condition-strict
   |        -^^^^^^
   |        |
   |        Has type `None`
```

`redundant-condition-strict` is also emitted on negated conditions where the negated condition is
inferred as an instance of `bool`:

```py
def negated_conditions():
    if not 1 > 2:  # error: [redundant-condition-strict] "Condition `not 1 > 2` is always true"
        pass

    if not 1 < 2:  # error: [redundant-condition-strict] "Condition `not 1 < 2` is always false"
        pass

    if not 0 == 1:  # error: [redundant-condition-strict] "Condition `not 0 == 1` is always true"
        pass

    if not 1 == 1:  # error: [redundant-condition-strict] "Condition `not 1 == 1` is always false"
        pass

    if not not 1 == 1:  # error: [redundant-condition-strict] "Condition `not not 1 == 1` is always true"
        pass

def negated_conditional_contexts(flag: bool):
    if flag:
        pass
    elif not 1 == 0:  # error: [redundant-condition-strict] "Condition `not 1 == 0` is always true"
        pass
```

If an always-true loop has no reachable `break`, we also add a secondary annotation noting that the
following statement is unreachable:

```py
def negated_conditional_contexts(flag: bool):
    while not 1 == 0:  # snapshot: redundant-condition-strict
        print("loop body")
    print("unreachable")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:64:11
   |
64 |     while not 1 == 0:  # snapshot: redundant-condition-strict
   |           ^^^^^^^^^^ Inferred type is `Literal[True]`
65 |         print("loop body")
66 |     print("unreachable")
   |     -------------------- This following statement is unreachable
```

In cases where an always-true `if` or `elif` test makes a following branch unreachable, and that
following branch has a "nontrivial" body, we warn about this in a secondary annotation. A nontrivial
body is a suite of statements where at least one statement in the suite is not either `pass`, `...`
or a string-literal expression: all of these are known to never have any runtime effect.

```py
def f(x: int):
    if isinstance(x, int):  # snapshot: redundant-condition-strict
        return
    else:
        return
    print("unreachable")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:68:8
   |
68 |       if isinstance(x, int):  # snapshot: redundant-condition-strict
   |          ^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
69 |           return
70 | /     else:
71 | |         return
   | |______________- This following branch is unreachable
```

For a branch with a multiline body, the secondary annotation ends on its first statement's first
line rather than quoting the entire suite (which could be very long):

```py
def g(x: int | str):
    if isinstance(x, int):
        print("a")
    elif isinstance(x, str):  # snapshot: redundant-condition-strict
        print("b")
    elif isinstance(x, bytes):
        for byte in x:
            print(byte)
    else:
        assert False, "unreachable"
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:76:10
   |
76 |       elif isinstance(x, str):  # snapshot: redundant-condition-strict
   |            ^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
77 |           print("b")
78 | /     elif isinstance(x, bytes):
79 | |         for byte in x:
   | |______________________- This following branch is unreachable
```

In cases where an always-false `if` test makes its own nontrivial body unreachable, we also issue a
subdiagnostic warning:

```py
def f(x: int):
    if not isinstance(x, int):  # snapshot: redundant-condition-strict
        print("not an int")
```

```snapshot
error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:84:8
   |
84 |     if not isinstance(x, int):  # snapshot: redundant-condition-strict
   |        ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[False]`
85 |         print("not an int")
   |         ------------------- This statement is unreachable
```

Negating an always-truthy tuple makes the `if` body unreachable:

```py
def negated_tuple(x: tuple[str, str]):
    if not x:  # snapshot: redundant-condition
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:87:12
   |
87 |     if not x:  # snapshot: redundant-condition
   |            ^ Inferred type `tuple[str, str]` is always truthy
88 |         print("unreachable")
   |         -------------------- This statement is unreachable
```

while negating it twice makes the `else` branch unreachable:

```py
def negated_tuple(x: tuple[str, str]):
    if not not x:  # snapshot: redundant-condition
        pass
    else:
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:90:16
   |
90 |       if not not x:  # snapshot: redundant-condition
   |                  ^ Inferred type `tuple[str, str]` is always truthy
91 |           pass
92 | /     else:
93 | |         print("unreachable")
   | |____________________________- This following branch is unreachable
```

We also warn when always-true, always-terminal `if`s make the remaining suite unreachable:

```py
def f(x: int):
    if isinstance(x, int):  # snapshot: redundant-condition-strict
        return

    print("hi")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:95:8
   |
95 |     if isinstance(x, int):  # snapshot: redundant-condition-strict
   |        ^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
96 |         return
97 |
98 |     print("hi")
   |     ----------- This following statement is unreachable
```

Outside a statement condition, a `not` expression still tests its operand's truthiness. The strict
rule reports redundant boolean and integer operands in assignments and return expressions:

```py
def negated_boolean_assignment(value: str):
    result = not isinstance(value, str)  # error: [redundant-condition-strict] "Condition `isinstance(value, str)` is always true"

def negated_integer_return(value: Literal[1, 2]) -> bool:
    return not value  # error: [redundant-condition-strict] "Object of type `Literal[1, 2]` is always truthy"
```

When the strict rule is needed because of a test's type or short-circuit behavior, we report the
complete compound condition instead of its operands. Only a single diagnostic is emitted on each of
these.

```py
def compound_conditions(x: str):
    if isinstance(x, str) and isinstance(x, str):  # error: [redundant-condition-strict]
        pass
```

A reachable `break` keeps the statement after the loop reachable, so this loop diagnostic has no
secondary annotation alerting the user to unreachable code:

```py
def compound_conditions(x: str):
    while isinstance(x, str) and isinstance(x, str):  # snapshot: redundant-condition-strict
        break
```

```snapshot
error[redundant-condition-strict]: Condition is always true
   --> src/mdtest_snippet.py:108:11
    |
108 |     while isinstance(x, str) and isinstance(x, str):  # snapshot: redundant-condition-strict
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
```

Here, however, the always-false `match` guard makes its case body unreachable:

```py
    match x:
        case str() if not isinstance(x, str) or not isinstance(x, str):  # snapshot: redundant-condition-strict
            print("unreachable")
```

```snapshot
error[redundant-condition-strict]: Condition is always false
   --> src/mdtest_snippet.py:111:23
    |
111 |         case str() if not isinstance(x, str) or not isinstance(x, str):  # snapshot: redundant-condition-strict
    |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[False]`
112 |             print("unreachable")
    |             -------------------- This statement is unreachable
```

## Unreachable branches after disjoint `isinstance` checks

We report the impossible condition, not the invalid assignment in the unreachable branch:

```py
def check(x: str):
    if isinstance(x, list):  # snapshot: redundant-condition-strict
        n: int = "unreachable"

def mixed(x: str | list[str]):
    if isinstance(x, list):
        n: int = "reachable"  # error: [invalid-assignment]
```

```snapshot
error[redundant-condition-strict]: Condition is always false
 --> src/mdtest_snippet.py:2:8
  |
2 |     if isinstance(x, list):  # snapshot: redundant-condition-strict
  |        ^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[False]`
3 |         n: int = "unreachable"
  |         ---------------------- This statement is unreachable
```

By the time we evaluate the `elif` condition, `node` has narrowed to `Text & ~Page`. Since `Text`
inherits nonempty `__slots__`, it can't share a subclass with `list`.

```py
class Node:
    __slots__ = ("value",)

class Page(Node): ...
class Text(Node): ...

def visit(node: Page | Text):
    if isinstance(node, Page):
        pass
    elif isinstance(node, list):  # error: [redundant-condition-strict] "always false"
        n: int = "unreachable"
```

## Unreachable branches after trivial clauses

An always-truthy `elif` makes every later branch unreachable. If the immediately following branch
has a trivial body, we point to the first later branch with a nontrivial body:

```py
def later_branch(nonempty: tuple[int, int], flag: bool):
    if flag:
        print("first branch")
    elif nonempty:  # snapshot: redundant-condition
        print("second branch")
    elif flag:
        pass
    else:
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
 --> src/mdtest_snippet.py:4:10
  |
4 |       elif nonempty:  # snapshot: redundant-condition
  |            ^^^^^^^^ Inferred type `tuple[int, int]` is always truthy
5 |           print("second branch")
6 |       elif flag:
7 |           pass
8 | /     else:
9 | |         print("unreachable")
  | |____________________________- This following branch is unreachable
```

## Reachability after loop exits

An always-taken `break` makes the remaining statements in the loop body unreachable, while the
statements after the loop remain reachable:

```py
def exits_loop(items: list[int], nonempty: tuple[int, int]):
    for item in items:
        if nonempty:  # snapshot: redundant-condition
            break

        print("unreachable", item)

    print("reachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
 --> src/mdtest_snippet.py:3:12
  |
3 |         if nonempty:  # snapshot: redundant-condition
  |            ^^^^^^^^ Inferred type `tuple[int, int]` is always truthy
4 |             break
5 |
6 |         print("unreachable", item)
  |         -------------------------- This following statement is unreachable
```

An always-taken `continue` also makes the remaining statements in the loop body unreachable:

```py
def continues_loop(items: list[int], value: int):
    for item in items:
        if isinstance(value, int):  # snapshot: redundant-condition-strict
            continue

        print("unreachable", item)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:11:12
   |
11 |         if isinstance(value, int):  # snapshot: redundant-condition-strict
   |            ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
12 |             continue
13 |
14 |         print("unreachable", item)
   |         -------------------------- This following statement is unreachable
```

## Reachability after exhaustive `if`/`elif` chains

### Terminal branches

When a final `elif` is always true and every branch exits, the statements after the chain are
unreachable. We add a secondary annotation noting this that points to the first nontrivial statement
following that `elif` branch, since it may be unintentional.

We also do not offer a fix that adds an explicit `else` calling `assert_never` here. It *looks* as
though the suite after the `if`/`elif`/`else` chain is meant to be reachable here, so adding another
branch to the chain that is also terminal would just make the user's problems worse.

```py
def terminal_branches(value: int | str | bytes):
    if isinstance(value, int):
        return
    elif isinstance(value, str):
        raise ValueError
    elif isinstance(value, bytes):  # snapshot: redundant-condition-strict
        return
    print("unreachable")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif isinstance(value, bytes):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
7 |         return
8 |     print("unreachable")
  |     -------------------- This following statement is unreachable
```

### An earlier branch falls through

An earlier branch that falls through keeps the following statements reachable, even if the final
`elif` is always true and exits. Here, the initial `if` and final `elif` both return, but the middle
branch continues after the chain if its assertion succeeds.

```py
def earlier_fallthrough(value: int | str | bytes, enabled: bool):
    if isinstance(value, int):
        return
    elif isinstance(value, str):
        assert enabled
    elif isinstance(value, bytes):  # snapshot: redundant-condition-strict
        return
    print("reachable")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif isinstance(value, bytes):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def earlier_fallthrough(value: int | str | bytes, enabled: bool):
--------------------------------------------------------------------------------
8  |         return
9  +     else:
10 +         assert_never(value)
11 |     print("reachable")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Redundant boolean operands in ambiguous conditions

When a condition's outcome is unknown, the strict rule reports individual operands with fixed
truthiness. These checks do not affect the outcome: `value is not None` is always true given the
annotation, while `value is None` is always false. The result depends on `enabled` in either case:

```py
def check(value: int, enabled: bool):
    if enabled and value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        print(value)
    if value is not None and enabled:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        print(value)
    if enabled or value is None:  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        print(value)
    if value is None or enabled:  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        print(value)
```

The same operand checks apply to loops, match guards, conditional expressions, and comprehension
filters:

```py
def condition_contexts(value: int, enabled: bool):
    while enabled and value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        break
    
    match value:
        # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        case _ if enabled and value is not None:
            pass

    # error: [redundant-condition-strict] "Condition `value is not None` is always true"
    selected = value if enabled and value is not None else 0

    # error: [redundant-condition-strict] "Condition `item is not None` is always true"
    filtered = [item for item in range(3) if enabled and item is not None]
```

Nested conditions are reported at the largest expression with fixed truthiness. Negation does not
hide a redundant operand when the complete condition still has unknown truthiness:

```py
def nested(value: int, enabled: bool):
    # error: [redundant-condition-strict] "Condition `value is not None and isinstance(value, int)` is always true"
    if enabled and (value is not None and isinstance(value, int)):
        print(value)
    if not (enabled or value is None):  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        print(value)
    # error: [redundant-condition-strict] "Condition `(enabled and value is not None) or True` is always true"
    if (enabled and value is not None) or True:
        print(value)
```

When separate operands are redundant, both are reported. An always-true operand later in an `and`
expression does not replace a diagnostic on an earlier operand:

```py
def separate_operands(value: int, text: str, enabled: bool):
    if (
        value is not None  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        and enabled
        and isinstance(text, str)  # error: [redundant-condition-strict] "Condition `isinstance(text, str)` is always true"
    ):
        print(value)
```

An operand can have fixed truthiness due to short-circuit evaluation, even when its value type does
not guarantee that truthiness:

```py
def short_circuit_operands(value: object, enabled: bool):
    if enabled and (value or True):  # error: [redundant-condition-strict] "Condition `value or True` is always true"
        pass
    if enabled or (value and False):  # snapshot: redundant-condition-strict
        pass
```

```snapshot
error[redundant-condition-strict]: Condition is always false
  --> src/mdtest_snippet.py:43:20
   |
43 |     if enabled or (value and False):  # snapshot: redundant-condition-strict
   |                    ^^^^^^^^^^^^^^^ Inferred type is `~AlwaysTruthy`
```

The strict rule also checks the body and `else` expression of a conditional expression used as a
condition. Here, `value is not None` is always true, even though the complete condition can be false
when it evaluates to `enabled`:

```py
def conditional_branch(value: int, select: bool, enabled: bool):
    # error: [redundant-condition-strict] "Condition `value is not None` is always true"
    if value is not None if select else enabled:
        print(value)
```

## Uninhabited operands

A comparison or call cannot finish evaluating an operand of type `Never`, even if its result type is
`bool`. Such expressions do not make an enclosing condition always true or always false.

```py
from typing import Callable, Never

def comparisons(value, never: Never):
    if value in never or value:
        pass
    if value != never or not value:
        pass

def calls(never: Never, flag: bool, predicate: Callable[[object], bool]):
    if predicate(never) or (flag and never):
        pass
```

The same applies to a call with a fixed return type, including when `not` tests its result while
computing a value:

```py
from typing import Literal

def always_true(value: object) -> Literal[True]:
    return True

def fixed_return_type(never: Never):
    if always_true(never):
        pass
    negated = not always_true(never)
```

## Short-circuiting before an uninhabited operand

A condition can still finish by short-circuiting before the uninhabited operand. We report its fixed
outcome when that is the only way evaluation can finish.

```py
from typing import Never

def short_circuit(never: Never, flag: bool):
    # error: [redundant-condition-strict] "Condition `flag or bool(never)` is always true"
    if flag or bool(never):
        pass
    # error: [redundant-condition-strict] "Condition `flag and bool(never)` is always false"
    if flag and bool(never):
        pass
```

## Compound conditions with mixed value types

Reporting a subexpression under `redundant-condition` takes precedence over reporting the complete
condition under `redundant-condition-strict`. Negating the condition does not add a second
diagnostic for the same subexpression.

```py
def func(): ...
def mixed_operands(value: object):
    if func and False:  # error: [redundant-condition] "Function `func` is always truthy"
        pass
    
    if not (value or func):  # error: [redundant-condition] "Function `func` is always truthy"
        pass
```

When neither operand is reported, the strict rule can report a fixed outcome established by
short-circuit evaluation, even if the expression's value type has ambiguous truthiness.

```py
def short_circuit(value: object):
    reveal_type(value and False)  # revealed: ~AlwaysTruthy
    reveal_type(bool(value and False))  # revealed: bool

    # Short-circuiting means this body is never reached, despite the standalone types above.
    if value and False:  # error: [redundant-condition-strict] "Condition `value and False` is always false"
        pass
```

We normally suppress `redundant-condition-strict` on a complete condition if any subexpression would
trigger `redundant-condition`, to avoid reporting the same mistake twice. An unreachable
subexpression is different: we would suppress its diagnostic because Python never evaluates it.
Suppressing the outer diagnostic as well would leave no warning at all, so we still report the
complete condition in these cases.

When Python checks `falsy and flag` in the below example, it checks `falsy` first. Since that is
false, the whole condition is false, and Python skips checking `flag`. Replacing `flag` with
`"yes"`, as in the second `if` test, does not change this: the `and` condition can still be
determined to always be false without checking the truthiness of the string.

The `or` condition works the other way around. Since `truthy` is true, `truthy or ""` can be
determined to be always true without checking the truthiness of the empty string.

The strings `"yes"` and `""` would normally trigger `redundant-condition`, since one always counts
as true and the other always counts as false. Because neither is reached here, we report only
`redundant-condition-strict` on each complete condition:

```py
from typing import Literal

def unreachable_operands(falsy: Literal[False], truthy: Literal[True], flag: bool):
    if falsy and flag:  # error: [redundant-condition-strict] "Condition `falsy and flag` is always false"
        pass
    if falsy and "yes":  # error: [redundant-condition-strict] "Condition `falsy and "yes"` is always false"
        pass
    if truthy or "":  # error: [redundant-condition-strict] "Condition `truthy or ""` is always true"
        pass
```

The same applies to the strings in the inline `if` expressions below. Python's `a if test else b`
syntax chooses between two values: it evaluates `a` if `test` is true, and `b` otherwise. The other
expression is not evaluated. The chosen value is then checked by the outer `if` statement to decide
whether to run its body.

In `False if True else "yes"`, the middle `True` selects `False`, so the first `if` body never runs.
In `"yes" if False else True`, the middle `False` selects the `True` after `else`, so the second
`if` body always runs. We report both complete conditions under `redundant-condition-strict`. As
with the `and` and `or` examples above, neither string is evaluated, so we do not report a warning
on the string or let its presence hide the warning about the complete condition:

```py
def unreachable_branches():
    if False if True else "yes":  # error: [redundant-condition-strict] "Condition `False if True else "yes"` is always false"
        pass
    if "yes" if False else True:  # error: [redundant-condition-strict] "Condition `"yes" if False else True` is always true"
        pass
```

## Reachability diagnostics for compound conditions

An always-false `and` operand makes the body unreachable, even when an earlier operand is unknown.
The same operand can determine the reachability of a loop body:

```py
def check(empty: tuple[()], enabled: bool):
    while enabled and empty:  # snapshot: redundant-condition
        print("unreachable")
```

```snapshot
warning[redundant-condition]: An empty tuple is always falsy
 --> src/mdtest_snippet.py:2:23
  |
2 |     while enabled and empty:  # snapshot: redundant-condition
  |                       ^^^^^ Inferred type `tuple[()]` is always falsy
3 |         print("unreachable")
  |         -------------------- This statement is unreachable
```

or a guarded `match` case:

```py
def check(empty: tuple[()], enabled: bool):
    match enabled:
        case _ if enabled and empty:  # snapshot: redundant-condition
            print("unreachable")
```

```snapshot
warning[redundant-condition]: An empty tuple is always falsy
 --> src/mdtest_snippet.py:6:31
  |
6 |         case _ if enabled and empty:  # snapshot: redundant-condition
  |                               ^^^^^ Inferred type `tuple[()]` is always falsy
7 |             print("unreachable")
  |             -------------------- This statement is unreachable
```

An always-true `or` operand makes the `else` branch unreachable:

```py
def true_or_operand(flag: bool, nonempty: tuple[str, str]):
    if flag or nonempty:  # snapshot: redundant-condition
        pass
    else:
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:9:16
   |
 9 |       if flag or nonempty:  # snapshot: redundant-condition
   |                  ^^^^^^^^ Inferred type `tuple[str, str]` is always truthy
10 |           pass
11 | /     else:
12 | |         print("unreachable")
   | |____________________________- This following branch is unreachable
```

Negating the compound test instead makes the `if` body unreachable:

```py
def true_or_operand(flag: bool, nonempty: tuple[str, str]):
    if not (flag or nonempty):  # snapshot: redundant-condition
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:14:21
   |
14 |     if not (flag or nonempty):  # snapshot: redundant-condition
   |                     ^^^^^^^^ Inferred type `tuple[str, str]` is always truthy
15 |         print("unreachable")
   |         -------------------- This statement is unreachable
```

One operand does not explain the branch's reachability when another operand determines the result.
In this condition, the empty tuple makes the `and` test false:

```py
def contributing_operands(empty: tuple[()], nonempty: tuple[str, str]):
    # snapshot: redundant-condition
    # snapshot: redundant-condition
    if nonempty and empty:
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:19:8
   |
19 |     if nonempty and empty:
   |        ^^^^^^^^ Inferred type `tuple[str, str]` is always truthy


warning[redundant-condition]: An empty tuple is always falsy
  --> src/mdtest_snippet.py:19:21
   |
19 |     if nonempty and empty:
   |                     ^^^^^ Inferred type `tuple[()]` is always falsy
20 |         print("unreachable")
   |         -------------------- This statement is unreachable
```

But here, the nonempty tuple makes the `or` test true:

```py
def contributing_operands(empty: tuple[()], nonempty: tuple[str, str]):
    # snapshot: redundant-condition
    # snapshot: redundant-condition
    if empty or nonempty:
        pass
    else:
        print("unreachable")
```

```snapshot
warning[redundant-condition]: An empty tuple is always falsy
  --> src/mdtest_snippet.py:24:8
   |
24 |     if empty or nonempty:
   |        ^^^^^ Inferred type `tuple[()]` is always falsy


warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:24:17
   |
24 |       if empty or nonempty:
   |                   ^^^^^^^^ Inferred type `tuple[str, str]` is always truthy
25 |           pass
26 | /     else:
27 | |         print("unreachable")
   | |____________________________- This following branch is unreachable
```

If each operand must be truthy for an `and` expression to be true, neither operand alone explains
why the `else` branch is unreachable:

```py
def jointly_truthy(first: tuple[str, str], second: tuple[int, int]):
    # snapshot: redundant-condition
    # snapshot: redundant-condition
    if first and second:
        pass
    else:
        print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:31:8
   |
31 |     if first and second:
   |        ^^^^^ Inferred type `tuple[str, str]` is always truthy


warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:31:18
   |
31 |     if first and second:
   |                  ^^^^^^ Inferred type `tuple[int, int]` is always truthy
```

## Boolean tests inside value expressions

A call's arguments compute values, but can contain their own boolean tests. Those tests are checked
even when the call itself has ambiguous truthiness.

```py
def func(): ...
def accepts(value: object) -> bool:
    return bool(value)

def nested_tests():
    if accepts(not func):  # error: [redundant-condition]
        pass
```

`lambda` bodies and comprehension filters have their own scopes. `lambda` defaults and a
comprehension's first iterable are evaluated in the enclosing scope. Each nested boolean test is
reported once in either case.

```py
def nested_scopes():
    if accepts(lambda: not func):  # error: [redundant-condition]
        pass
    if accepts(lambda value=not func: value):  # error: [redundant-condition]
        pass
    if accepts([item for item in (not func,)]):  # error: [redundant-condition]
        pass
    if accepts([item for item in range(2) if not func]):  # error: [redundant-condition]
        pass
```

Compound conditions in conditional expressions and comprehension filters also report the complete
condition once, rather than both the condition and its negated operand.

```py
def compound_expression_tests():
    selected = 1 if not not (1 == 1) else 0  # error: [redundant-condition-strict] "Condition `not not (1 == 1)` is always true"
    filtered = [
        item
        for item in range(2)
        # error: [redundant-condition-strict] "Condition `not not (1 == 1)` is always true"
        if not not (1 == 1)
    ]
```

Each branch of a conditional expression can contain its own boolean test. Both `not func`
expressions are redundant, regardless of which one runs:

```py
def selected_values(flag: bool):
    # snapshot: redundant-condition
    # snapshot: redundant-condition
    selected = not func if flag else not func
```

```snapshot
warning[redundant-condition]: Function `func` is always truthy
  --> src/mdtest_snippet.py:28:20
   |
28 |     selected = not func if flag else not func
   |                    ^^^^ Did you mean to call this function?
help: Replace with `func()`
   |
27 |     # snapshot: redundant-condition
   -     selected = not func if flag else not func
28 +     selected = not func() if flag else not func
29 | def enclosing_scope_after_lambda():
   |
note: This is an unsafe fix and may change runtime behavior


warning[redundant-condition]: Function `func` is always truthy
  --> src/mdtest_snippet.py:28:42
   |
28 |     selected = not func if flag else not func
   |                                          ^^^^ Did you mean to call this function?
help: Replace with `func()`
   |
27 |     # snapshot: redundant-condition
   -     selected = not func if flag else not func
28 +     selected = not func if flag else not func()
29 | def enclosing_scope_after_lambda():
   |
note: This is an unsafe fix and may change runtime behavior
```

A boolean test inside a `lambda` body and another in the surrounding tuple are separate uses of the
function object. Both are reported once, even though the tuple is passed to the same `if` condition:

```py
def enclosing_scope_after_lambda():
    if accepts((
        lambda: not func,  # error: [redundant-condition]
        not func,  # error: [redundant-condition]
    )):
        pass
```

## Boolean tests in string annotations

`Annotated[int, ...]` describes an `int` with additional metadata. That metadata can contain
ordinary expressions, including boolean tests, even when the annotation is quoted. We skip both
`redundant-condition` rules inside string annotations, including for compound tests:

```py
from typing import Annotated

def func(): ...

negated: "Annotated[int, not not func]"  # ok
conditional: "Annotated[int, 1 if not func else 0]"  # ok
strict_negated: "Annotated[int, not not (1 == 1)]"  # ok
strict_conditional: "Annotated[int, 1 if 1 == 1 else 0]"  # ok
```

Unquoted annotations still report redundant tests in their metadata. The function object `func` is
always truthy, and the comparison `1 == 1` is always true:

```py
unquoted: Annotated[int, not not func]  # error: [redundant-condition]
unquoted_strict: Annotated[int, 1 if 1 == 1 else 0]  # error: [redundant-condition-strict]
```

## Redundant boolean tests in call arguments

Boolean tests in call arguments are independent of the enclosing condition's truthiness:

```py
def accepts(value: bool) -> bool:
    return value

def nested_boolean_test(value: int, enabled: bool):
    # error: [redundant-condition-strict] "Condition `value is None` is always false"
    if enabled and accepts(not (value is None)):
        pass
```

## Outermost and nested tests in concise diagnostics

When a name or attribute is the entire boolean test, the concise diagnostic describes its type.

```py
class Values:
    truthy: tuple[int]
    falsy: tuple[()]

def outermost(truthy: tuple[int], falsy: tuple[()], values: Values):
    if truthy:  # error: [redundant-condition] "Object of type `tuple[int]` is always truthy"
        pass
    if falsy:  # error: [redundant-condition] "Object of type `tuple[()]` is always falsy"
        pass
    if values.truthy:  # error: [redundant-condition] "Object of type `tuple[int]` is always truthy"
        pass
    if values.falsy:  # error: [redundant-condition] "Object of type `tuple[()]` is always falsy"
        pass
```

For nested tests, the message quotes the expression to identify the redundant operand.

```py
def nested(truthy: tuple[int], falsy: tuple[()], values: Values, flag: bool):
    if truthy and flag:  # error: [redundant-condition] "Variable `truthy` is always truthy (has type `tuple[int]`)"
        pass
    if falsy or flag:  # error: [redundant-condition] "Variable `falsy` is always falsy (has type `tuple[()]`)"
        pass
    # error: [redundant-condition] "Expression `values.truthy` is always truthy (has type `tuple[int]`)"
    if values.truthy and flag:
        pass
    if values.falsy or flag:  # error: [redundant-condition] "Expression `values.falsy` is always falsy (has type `tuple[()]`)"
        pass
```

Other outermost expressions also include their source text in the concise message.

```py
if (1,):  # error: [redundant-condition] "Expression `(1,)` is always truthy (has type `tuple[Literal[1]]`)"
    pass
if ():  # error: [redundant-condition] "Expression `()` is always falsy (has type `tuple[()]`)"
    pass
```

## Multiline conditions in concise diagnostics

Concise diagnostics usually quote source code in their diagnostics:

```py
if 1 + 1 == 2:  # error: [redundant-condition-strict] "Condition `1 + 1 == 2` is always true"
    pass
```

But the source code is omitted if the full condition is split over multiple lines:

```py
def multiline_conditions(value: int):
    if (
        value is not None  # error: [redundant-condition-strict] "Condition is always true"
        # Both operands are always true.
        and value is not None
    ):
        pass

    # fmt: off
    if (value  # error: [redundant-condition-strict] "Condition is always false"
        is
        None):
        pass
    # fmt: on
```

Nested tuple and string expressions also omit their source text when they span multiple lines.

```py
def multiline_operands(flag: bool):
    # error: [redundant-condition] "Object of type `tuple[Literal[1], Literal[2]]` is always truthy"
    if flag and (
        1,
        2,
    ):
        pass

    # fmt: off
    if flag and (
        "a"  # error: [redundant-condition] "Nonempty string of type `Literal["ab"]` is always truthy"
        "b"
    ):
        pass
    # fmt: on
```

## Long tuples in concise diagnostics

Concise diagnostics describe long tuples by their length, omitting the full tuple type. This is
because extremely long tuples are common in some application codebases that store configuration as
code, and the full type is often unnecessary to understand the error for these diagnostics.

```py
def f(value: tuple[int, int, int, int, int, int, int, int, int]):
    if value:  # error: [redundant-condition] "A 9-element tuple is always truthy"
        pass
```

## Adding an exhaustiveness check after a redundant final `elif`

```toml
[environment]
python-version = "3.11"

[rules]
redundant-condition-strict = "error"
```

When a final `elif` condition is always true, an `else` branch calling `assert_never` makes the
exhaustiveness check explicit. The argument is a variable whose type is a union before the chain
narrows it, and which narrows to `Never` when the final condition is false. The original condition
and body are preserved:

```py
def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
        print(value + 1)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def exhaustive(value: str | int):
--------------------------------------------------------------------------------
7  |         print(value + 1)
8  +     else:
9  +         assert_never(value)
10 | # fmt: off
   |
note: This is an unsafe fix and may change runtime behavior
```

The assertion uses the existing indentation of the branch body, including unconventional
indentation:

```py
# fmt: off
def unconventional_indentation(value: str | int):
  if isinstance(value, str):
    print(value)
  elif isinstance(value, int):  # snapshot: redundant-condition-strict
    print(value)
# fmt: on
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:11:8
   |
11 |   elif isinstance(value, int):  # snapshot: redundant-condition-strict
   |        ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def exhaustive(value: str | int):
--------------------------------------------------------------------------------
13 |     print(value)
14 +   else:
15 +     assert_never(value)
16 | # fmt: on
   |
note: This is an unsafe fix and may change runtime behavior
```

Comments inside a parenthesized condition, after the branch header, and in its body are all
preserved. Trailing body comments remain before the new `else`:

```py
def commented_condition(value: str | int):
    if isinstance(value, str):
        print(value)
    elif (
        # Explain the defensive runtime check.
        isinstance(value, int)  # snapshot: redundant-condition-strict
    ):  # Preserve this header comment.
        # Preserve this body comment.
        print(value)
        # Preserve this trailing body comment.
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:19:9
   |
19 |         isinstance(value, int)  # snapshot: redundant-condition-strict
   |         ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def exhaustive(value: str | int):
--------------------------------------------------------------------------------
24 |         # Preserve this trailing body comment.
25 +     else:
26 +         assert_never(value)
27 | def assignment_expression(value: str | int):
   |
note: This is an unsafe fix and may change runtime behavior
```

An unparenthesized assignment expression is valid in an `elif` condition but must be parenthesized
when moved into an assertion:

```py
def assignment_expression(value: str | int):
    if isinstance(value, str):
        print(value)
    elif matched := isinstance(value, int):  # snapshot: redundant-condition-strict
        print(matched)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:27:10
   |
27 |     elif matched := isinstance(value, int):  # snapshot: redundant-condition-strict
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
   |
26 |         print(value)
   -     elif matched := isinstance(value, int):  # snapshot: redundant-condition-strict
27 +     else:  # snapshot: redundant-condition-strict
28 +         assert (matched := isinstance(value, int))
29 |         print(matched)
   |
note: This is an unsafe fix and may change runtime behavior
```

If the branch body begins on the same line as its header, the new `else` still goes on a separate
line. Its body uses the file's indentation style:

```py
# fmt: off
def inline_branch(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int): print(value)  # snapshot: redundant-condition-strict
# fmt: on
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:33:10
   |
33 |     elif isinstance(value, int): print(value)  # snapshot: redundant-condition-strict
   |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def exhaustive(value: str | int):
--------------------------------------------------------------------------------
34 |     elif isinstance(value, int): print(value)  # snapshot: redundant-condition-strict
35 +     else:
36 +         assert_never(value)
37 | # fmt: on
   |
note: This is an unsafe fix and may change runtime behavior
```

A multiline header can also have a body on the same line as its closing colon:

```py
# fmt: off
def multiline_inline_branch(value: str | int):
    if isinstance(value, str):
        print(value)
    elif (
        isinstance(value, int)  # snapshot: redundant-condition-strict
    ): print(value)
# fmt: on
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:40:9
   |
40 |         isinstance(value, int)  # snapshot: redundant-condition-strict
   |         ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def exhaustive(value: str | int):
--------------------------------------------------------------------------------
42 |     ): print(value)
43 +     else:
44 +         assert_never(value)
45 | # fmt: on
   |
note: This is an unsafe fix and may change runtime behavior
```

Parser recovery can produce an `elif` branch with no statements. The redundant condition is still
reported, but no autofix is offered for the incomplete branch:

```py
def empty_branch(value: str | int):
    if isinstance(value, str):
        print(value)
    # error: [invalid-syntax] "Expected an indented block after `elif` clause"
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:47:10
   |
47 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
   |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
```

A redundant check on a variable whose type is `int` before the chain is still reported, but it does
not receive an exhaustiveness fix: there is no union of alternatives to exhaust.

```py
def non_boolean_first_condition(items: list[int], value: int):
    if items:
        print(items)
    elif value is not None:  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:51:10
   |
51 |     elif value is not None:  # snapshot: redundant-condition-strict
   |          -----^^^^^^^^^^^^
   |          |
   |          Has type `int`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
   |
50 |         print(items)
   -     elif value is not None:  # snapshot: redundant-condition-strict
51 +     else:  # snapshot: redundant-condition-strict
52 +         assert value is not None
53 |         print(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks after explicit line continuations

The new `else` follows the blank line so it is not part of the continued statement.

<!-- fmt:off -->

```py
def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value) \

    print("done")
```

<!-- fmt:on -->

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def exhaustive(value: str | int):
--------------------------------------------------------------------------------
7  |
8  +     else:
9  +         assert_never(value)
10 |     print("done")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks for inferred unions

The union can also be inferred from assignments. An unrelated condition before the first check of
`value` does not prevent the fix.

```py
def inferred(flag: bool, enabled: bool):
    if flag:
        value = 1
    else:
        value = None

    if enabled:
        print("enabled")
    elif value is None:
        print("None")
    elif value is not None:  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:11:10
   |
11 |     elif value is not None:  # snapshot: redundant-condition-strict
   |          -----^^^^^^^^^^^^
   |          |
   |          Has type `Literal[1]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def inferred(flag: bool, enabled: bool):
--------------------------------------------------------------------------------
12 |     elif value is not None:  # snapshot: redundant-condition-strict
   -         print(value)
13 +         print(value)
14 +     else:
15 +         assert_never(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks for union type aliases

A type alias for a union receives the same exhaustiveness suggestion as the union itself.

```py
type Choice = int | str

def exhaustive(value: Choice):
    if isinstance(value, int):
        print(value)
    elif isinstance(value, str):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif isinstance(value, str):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | type Choice = int | str
--------------------------------------------------------------------------------
7  |     elif isinstance(value, str):  # snapshot: redundant-condition-strict
   -         print(value)
8  +         print(value)
9  +     else:
10 +         assert_never(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks with an aliased condition

A condition stored in a variable can narrow `value` before its first use in the chain. The fix is
still offered because `value` has a union type before the chain starts.

```py
def aliased(value: int | None):
    is_none = value is None

    if is_none:
        print("None")
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + from typing import assert_never
2  | def aliased(value: int | None):
--------------------------------------------------------------------------------
7  |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
   -         print(value)
8  +         print(value)
9  +     else:
10 +         assert_never(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

## No exhaustiveness check for a type narrowed before the chain

Narrowing before the chain is preserved. Here, `value` already has type `int` when the chain starts,
so no exhaustiveness fix is offered despite its union annotation.

```py
def narrowed_before_chain(value: int | None, flag: bool):
    assert value is not None

    if flag:
        print("flag")
    elif value is not None:  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif value is not None:  # snapshot: redundant-condition-strict
  |          -----^^^^^^^^^^^^
  |          |
  |          Has type `int`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
5 |         print("flag")
  -     elif value is not None:  # snapshot: redundant-condition-strict
6 +     else:  # snapshot: redundant-condition-strict
7 +         assert value is not None
8 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks for captured variables

The type of a captured variable is also checked before the chain narrows it.

```py
def enclosing(value: int | None):
    def inner():
        if value is None:
            print("None")
        elif isinstance(value, int):  # snapshot: redundant-condition-strict
            print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:5:14
  |
5 |         elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |              ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
  |
1 + from typing import assert_never
2 | def enclosing(value: int | None):
--------------------------------------------------------------------------------
6 |         elif isinstance(value, int):  # snapshot: redundant-condition-strict
  -             print(value)
7 +             print(value)
8 +         else:
9 +             assert_never(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## No exhaustiveness check for a captured variable narrowed before the chain

Narrowing before the chain also applies to captured variables. Although the outer parameter has a
union type, the assertion narrows it to `int` before the inner function's chain starts.

```py
def enclosing_narrowed(value: int | None):
    def inner(flag: bool):
        assert value is not None

        if flag:
            print("flag")
        elif value is not None:  # snapshot: redundant-condition-strict
            print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:7:14
  |
7 |         elif value is not None:  # snapshot: redundant-condition-strict
  |              -----^^^^^^^^^^^^
  |              |
  |              Has type `int`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
6 |             print("flag")
  -         elif value is not None:  # snapshot: redundant-condition-strict
7 +         else:  # snapshot: redundant-condition-strict
8 +             assert value is not None
9 |             print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks for comparisons

Equality comparisons can narrow a literal union to `Never`. The new assertion reuses the tested
variable rather than evaluating the comparison again:

```py
from typing import Literal

def exhaustive(value: Literal["a", "b"]):
    if value == "a":
        print(value)
    elif "b" == value:  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif "b" == value:  # snapshot: redundant-condition-strict
  |          ---^^^^-----
  |          |      |
  |          |      Has type `Literal["b"]`
  |          Has type `Literal["b"]`
help: Add an `else` branch that calls `assert_never`
  |
  - from typing import Literal
1 + from typing import Literal, assert_never
2 |
--------------------------------------------------------------------------------
6 |     elif "b" == value:  # snapshot: redundant-condition-strict
  -         print(value)
7 +         print(value)
8 +     else:
9 +         assert_never(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Redundant comparison with a missing operand

```py
from typing import Literal

class AlwaysEqual:
    def __eq__(self, other: object) -> Literal[True]:
        return True

def check(value: AlwaysEqual, flag: bool):
    if flag:
        pass
    # error: [invalid-syntax] "Expected an expression"
    elif value == :  # error: [redundant-condition-strict]
        pass
```

## Exhaustiveness checks with imported aliases

An existing runtime import of `assert_never` can be reused, including an alias:

```py
from typing import assert_never as unreachable

def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
  |
6 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  -         print(value)
7 +         print(value)
8 +     else:
9 +         unreachable(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks with qualified imports

A qualified module import can also be reused. The assertion goes after the entire branch body,
including nested statements:

```py
import typing as t

def exhaustive(value: str | int, flag: bool):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        if flag:
            print(value)
        # This comment belongs to the `elif` body.
    print("done")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:6:10
  |
6 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
9  |         # This comment belongs to the `elif` body.
10 +     else:
11 +         t.assert_never(value)
12 |     print("done")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks with a shadowed function name

When `assert_never` is already bound, a qualified import avoids that binding:

```py
def exhaustive(value: str | int, assert_never: int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value, assert_never)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
  |
1 + import typing
2 | def exhaustive(value: str | int, assert_never: int):
3 |     if isinstance(value, str):
4 |         print(value)
5 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  -         print(value, assert_never)
6 +         print(value, assert_never)
7 +     else:
8 +         typing.assert_never(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks with shadowed imports

When both the function and module names are shadowed, the fix converts the original condition into a
defensive assertion. An import elsewhere in the module does not make a shadowed alias usable:

```py
import typing as t
from typing import assert_never

def exhaustive(value: str | int, t: int, typing: int, assert_never: int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:7:10
  |
7 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
6 |         print(value)
  -     elif isinstance(value, int):  # snapshot: redundant-condition-strict
7 +     else:  # snapshot: redundant-condition-strict
8 +         assert isinstance(value, int)
9 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks with a deleted import

An imported alias that has been deleted cannot be reused. A new qualified import provides a runtime
binding for the assertion:

```py
from typing import assert_never as unreachable

del unreachable

def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:8:10
  |
8 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
   |
1  + import typing
2  | from typing import assert_never as unreachable
--------------------------------------------------------------------------------
9  |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
   -         print(value)
10 +         print(value)
11 +     else:
12 +         typing.assert_never(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks without a reusable variable

Calling a function again could change its result or have side effects, so the fix retains the
original condition as an assertion when the tested value is not a plain variable:

```py
def get_value() -> int:
    return 1

def exhaustive(flag: bool):
    if flag:
        print("flag")
    elif isinstance(get_value(), int):  # snapshot: redundant-condition-strict
        print("integer")
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:7:10
  |
7 |     elif isinstance(get_value(), int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
6 |         print("flag")
  -     elif isinstance(get_value(), int):  # snapshot: redundant-condition-strict
7 +     else:  # snapshot: redundant-condition-strict
8 +         assert isinstance(get_value(), int)
9 |         print("integer")
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks on Python 3.10 without dependency metadata

Python 3.10 does not provide `typing.assert_never`. The fact that we vendor a stub for
`typing_extensions` from typeshed is not sufficient to establish that the package will be available
at runtime, so the fix converts the original condition into an assertion instead:

```toml
[environment]
python-version = "3.10"

[rules]
redundant-condition-strict = "error"
```

```py
def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
3 |         print(value)
  -     elif isinstance(value, int):  # snapshot: redundant-condition-strict
4 +     else:  # snapshot: redundant-condition-strict
5 +         assert isinstance(value, int)
6 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks with a direct `typing_extensions` dependency

On older Python versions, `assert_never` can be imported from `typing_extensions` when
`typing_extensions` is declared as a direct dependency and the version of `typing_extensions`
installed into `site-packages` exports the function. The `typing_extensions` stub that we vendor
from typeshed is not sufficient to establish runtime availability of
`typing_extensions.assert_never`:

```toml
[environment]
python-version = "3.10"
python = "/.venv"

[rules]
redundant-condition-strict = "error"

[dependency-metadata]
projects = [{ path = "/src", dependencies = ["extensions"] }]

[dependency-metadata.distributions]
extensions = { name = "typing-extensions" }

[dependency-metadata.module-owners]
typing_extensions = ["extensions"]
```

### Available runtime function

If the installed version of `typing_extensions` provides `assert_never`, the fix can import it:

`/.venv/<path-to-site-packages>/typing_extensions.py`:

```py
def assert_never(value):
    raise AssertionError(value)
```

`main.py`:

```py
def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/main.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Add an `else` branch that calls `assert_never`
  |
1 + from typing_extensions import assert_never
2 | def exhaustive(value: str | int):
3 |     if isinstance(value, str):
4 |         print(value)
5 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  -         print(value)
6 +         print(value)
7 +     else:
8 +         assert_never(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

### Older runtime module

We cannot provide an `assert_never` autofix if the installed version of `typing_extensions` does not
export `assert_never`, even though the bundled stub from typeshed claims that `typing_extensions`
always exposes `assert_never`. Here, we provide an autofix that adds an `assert` instead:

`/.venv/<path-to-site-packages>/typing_extensions.py`:

```py
```

`main.py`:

```py
def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/main.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
3 |         print(value)
  -     elif isinstance(value, int):  # snapshot: redundant-condition-strict
4 +     else:  # snapshot: redundant-condition-strict
5 +         assert isinstance(value, int)
6 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

### Missing runtime module

A dependency declaration alone does not establish that `typing_extensions` is installed at runtime.
If only the bundled stub from typeshed is available, and `typing_extensions` cannot be found in
`site-packages` despite the dependency declaration, the fix adds an `assert` instead of using
`assert_never`:

`/.venv/<path-to-site-packages>/unrelated.py`:

```py
```

`main.py`:

```py
def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/main.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
3 |         print(value)
  -     elif isinstance(value, int):  # snapshot: redundant-condition-strict
4 +     else:  # snapshot: redundant-condition-strict
5 +         assert isinstance(value, int)
6 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Exhaustiveness checks with an indirect `typing_extensions` dependency

If `typing_extensions` is installed in `site-packages`, this still does not justify adding a runtime
import unless `typing_extensions` is also declared as a direct dependency. The containing
workspace's declaration does not make it a direct dependency of a nested project:

```toml
[environment]
python-version = "3.10"
python = "/.venv"

[rules]
redundant-condition-strict = "error"

[dependency-metadata]
projects = [
    { path = "/src", dependencies = ["extensions"] },
    { path = "/src/member", dependencies = [] },
]

[dependency-metadata.distributions]
extensions = { name = "typing-extensions" }

[dependency-metadata.module-owners]
typing_extensions = ["extensions"]
```

`/.venv/<path-to-site-packages>/typing_extensions.py`:

```py
def assert_never(value):
    raise AssertionError(value)
```

`member/main.py`:

```py
def exhaustive(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/member/main.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
3 |         print(value)
  -     elif isinstance(value, int):  # snapshot: redundant-condition-strict
4 +     else:  # snapshot: redundant-condition-strict
5 +         assert isinstance(value, int)
6 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Defensive assertions preserve condition formatting

Without an available `assert_never` import, the fix moves the condition into an assertion.
Parentheses keep a multiline condition valid, and comments within the condition move with it. Header
and body comments stay with the branch, which retains its original indentation.

```toml
[environment]
python-version = "3.10"

[rules]
redundant-condition-strict = "error"
```

```py
# fmt: off
def commented_condition(value: str | int):
  if isinstance(value, str):
    print(value)
  elif (
    # Explain the defensive runtime check.
    isinstance(value, int)  # snapshot: redundant-condition-strict
  ):  # Preserve this header comment.
    # Preserve this body comment.
    print(value)
# fmt: on
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:7:5
  |
7 |     isinstance(value, int)  # snapshot: redundant-condition-strict
  |     ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
   |
4  |     print(value)
   -   elif (
5  +   else:  # Preserve this header comment.
6  +     # Preserve this body comment.
7  +     assert (
8  |     # Explain the defensive runtime check.
9  |     isinstance(value, int)  # snapshot: redundant-condition-strict
   -   ):  # Preserve this header comment.
   -     # Preserve this body comment.
10 +   )
11 |     print(value)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Defensive assertions with inline bodies

The fallback does not rewrite a branch whose body begins on the header line: inserting an indented
assertion would require moving the existing body. This also applies when the header spans several
lines.

```toml
[environment]
python-version = "3.10"

[rules]
redundant-condition-strict = "error"
```

```py
# fmt: off
def inline_branch(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int): print(value)  # snapshot: redundant-condition-strict
# fmt: on
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:5:10
  |
5 |     elif isinstance(value, int): print(value)  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
```

```py
# fmt: off
def multiline_inline_branch(value: str | int):
    if isinstance(value, str):
        print(value)
    elif (
        isinstance(value, int)  # snapshot: redundant-condition-strict
    ): print(value)
# fmt: on
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:12:9
   |
12 |         isinstance(value, int)  # snapshot: redundant-condition-strict
   |         ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
```

## Defensive assertions with continued conditions

A continuation within the condition moves with the condition into the assertion.

```toml
[environment]
python-version = "3.10"

[rules]
redundant-condition-strict = "error"
```

<!-- fmt:off -->

```py
def continued_condition(value: str | int):
    if isinstance(value, str):
        print(value)
    # snapshot: redundant-condition-strict
    elif isinstance(value, \
                    int):
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:5:10
  |
5 |       elif isinstance(value, \
  |  __________^
6 | |                     int):
  | |________________________^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
  |
4 |     # snapshot: redundant-condition-strict
  -     elif isinstance(value, \
  -                     int):
5 +     else:
6 +         assert isinstance(value, \
7 +                     int)
8 |         print(value)
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Defensive assertions with continued inline bodies

An inline body can start on a different physical line when the header ends with a backslash. No fix
is offered: inserting a newline after the assertion would leave the original statement with an
unexpected indent.

```toml
[environment]
python-version = "3.10"

[rules]
redundant-condition-strict = "error"
```

<!-- fmt:off -->

```py
def continued_inline_body(value: str | int):
    if isinstance(value, str):
        print(value)
    # snapshot: redundant-condition-strict
    elif isinstance(value, int): \
        print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:5:10
  |
5 |     elif isinstance(value, int): \
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
```

<!-- fmt:on -->

Continuation lines can also have the same indentation as the branch header. No fix is offered here
either: the newline would move the original statement outside the branch, making it run after either
branch.

<!-- fmt:off -->

```py
def continued_inline_body_at_header_indentation(value: str | int):
    if isinstance(value, str):
        print(value)
    # snapshot: redundant-condition-strict
    elif isinstance(value, int): \
    print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
  --> src/mdtest_snippet.py:11:10
   |
11 |     elif isinstance(value, int): \
   |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
```

<!-- fmt:on -->

## Defensive assertions with continued indented bodies

The first statement of an indented body can itself start on a continuation line. Its physical
indentation does not determine the body's indentation, so this case also receives no fix.

```toml
[environment]
python-version = "3.10"

[rules]
redundant-condition-strict = "error"
```

<!-- fmt:off -->

```py
def continued_indented_body(value: str | int):
    if isinstance(value, str):
        print(value)
    elif isinstance(value, int):  # snapshot: redundant-condition-strict
        \
    print(value)
```

```snapshot
error[redundant-condition-strict]: Condition is always true
 --> src/mdtest_snippet.py:4:10
  |
4 |     elif isinstance(value, int):  # snapshot: redundant-condition-strict
  |          ^^^^^^^^^^^^^^^^^^^^^^ Inferred type is `Literal[True]`
help: Replace this `elif` with an `else` branch that asserts the condition to be `True`
```

<!-- fmt:on -->

## `if` and `while` conditions that use AST literal bools or numbers

We maintain a special case for `while` loops, since `while True:` and `while 1:` are common idioms
used to create infinite loops in Python code. Complaining that the conditions `True` and `1` are
"always truthy" in these contexts would obviously be absurd.

```py
def _():
    while True:  # no error
        pass

def _():
    while 1:
        pass  # no error
```

Similarly, some projects use literal `if False:` or `if 0:` in their source code, to mark a region
that is intentionally unreachable, but which could be enabled for debugging purposes. If we see an
*AST literal* used as a condition, rather than a place that is inferred as having a literal *type*,
we suppress the diagnostic: it is assumed that this region is deliberately unreachable.

```py
if False:  # ok
    pass

if 0:  # ok
    pass
```

For consistency, we do the same for `if True:`, `if 1:`, `if 2:`, etc.:

```py
if 1:  # ok
    pass

if True:  # ok
    pass

if 2:  # ok
    pass

if 0.0:  # ok
    pass

if 1j:  # ok
    pass
```

`assert None` also comes up unexpectedly often in certain ecosystem projects to assert an
unreachable region, so we special-case a literal `None` too:

```py
assert None  # ok
```

## Defensive assertions

Assertion tests and their subexpressions are exempt from both rules when their inferred value type
is a subtype of `bool` or `int`, or when their truthiness is fixed only by short-circuit evaluation
or the values of numeric literals. Other always-truthy or always-falsy values remain eligible for
the ordinary rule, or the strict rule if they contain a walrus expression. These exemptions avoid
false positives on defensive assertions such as the following, which are common in well written
Python code:

```py
def f(x: str, y: str | int, z: str | int | bytes):
    assert isinstance(x, str)
    assert isinstance(y, str) or isinstance(y, int)
    assert isinstance(z, str) or isinstance(z, int) or isinstance(z, bytes)
    assert isinstance(x, str) and isinstance(y, (str, int))
    assert not not isinstance(x, str)
    assert isinstance(x, str) and (isinstance(y, str) or isinstance(y, int))
    assert (isinstance(y, str) or isinstance(y, int)) and not not isinstance(x, str)
```

The ordinary rule still applies inside assertion tests. An assertion message computes a value, so
neither rule checks its `and` or `or` operands:

```py
def func(): ...
def assertion_boundaries(x: str, flag: bool):
    assert func and isinstance(x, str)  # error: [redundant-condition]
    
    # ok: `and` is used as a value expression here, not as a condition.
    assert flag, isinstance(x, str) and flag
```

Boolean and short-circuit operands within assertions remain exempt when the complete assertion has
unknown truthiness. This includes boolean tests nested inside call arguments:

```py
def accepts(value: bool) -> bool:
    return value

def ambiguous_boolean_and(value: int, flag: bool):
    assert flag and value is not None  # ok

def ambiguous_boolean_or(value: int, flag: bool):
    assert flag or value is None  # ok

def ambiguous_short_circuit(other: object, flag: bool):
    assert flag and (other or True)  # ok

def nested_boolean_assertion(value: int, flag: bool):
    assert flag and accepts(not (value is None))  # ok
```

Short-circuit conditions remain exempt when they are the complete assertion, whether they always
succeed or always fail:

```py
def short_circuit_assertion(value: object):
    assert value or True  # ok
    assert value and False  # ok
```

The strict rule can still fire in assertion tests that use a walrus expression when their inferred
value type has fixed truthiness and is not a subtype of `bool` or `int`:

```py
# error: [redundant-condition-strict]
assert (value := "foo")
```

Always falsy variables that are not AST literals are still reported as redundant assertions by
`redundant-condition`. Since these assertions always fail, we also add a secondary annotation to the
first nontrivial following statement, indicating that it is unreachable. For a multiline statement,
the secondary annotation ends on its first line:

```py
def failing_assertion(value: None):
    assert value  # snapshot: redundant-condition
    pass
    print(
        "unreachable",
    )
```

```snapshot
warning[redundant-condition]: `None` is always falsy
  --> src/mdtest_snippet.py:35:12
   |
35 |     assert value  # snapshot: redundant-condition
   |            ^^^^^
36 |     pass
37 |     print(
   |     ------ This following statement is unreachable
```

Negating an always-truthy operand also makes an assertion fail, leaving its following statements
unreachable:

```py
def negated_assertion(nonempty: tuple[str, str]):
    assert not nonempty  # snapshot: redundant-condition
    print("unreachable")
```

```snapshot
warning[redundant-condition]: A 2-element tuple is always truthy
  --> src/mdtest_snippet.py:41:16
   |
41 |     assert not nonempty  # snapshot: redundant-condition
   |                ^^^^^^^^ Inferred type `tuple[str, str]` is always truthy
42 |     print("unreachable")
   |     -------------------- This following statement is unreachable
```

An always-false operand of an `and` expression also makes an assertion fail even when the other
operand is unknown:

```py
def compound_assertion(enabled: bool, empty: tuple[()]):
    assert enabled and empty  # snapshot: redundant-condition
    print("unreachable")
```

```snapshot
warning[redundant-condition]: An empty tuple is always falsy
  --> src/mdtest_snippet.py:44:24
   |
44 |     assert enabled and empty  # snapshot: redundant-condition
   |                        ^^^^^ Inferred type `tuple[()]` is always falsy
45 |     print("unreachable")
   |     -------------------- This following statement is unreachable
```

## `sys.version_info` checks, `sys.platform` checks, `os.name` checks, `if TYPE_CHECKING` checks

Certain stdlib constants are heavily special-cased by ty, leading us to infer that certain `if`
tests involving these constants will always be truthy or always be falsy. Since the branches of code
here are deliberately unreachable, we try to avoid emitting false-positive diagnostics on these as
well:

`a.py`:

```py
import sys
import os
import typing
from typing import TYPE_CHECKING

def coinflip() -> bool:
    return False

reveal_type(sys.version_info >= (3, 14))  # revealed: Literal[True]
reveal_type(sys.version_info < (3, 15))  # revealed: Literal[True]

if sys.version_info >= (3, 14):  # ok
    pass

if coinflip():
    pass
elif sys.version_info < (3, 15):  # ok
    pass

if os.name == "posix":  # ok
    pass

if coinflip():
    pass
elif os.name == "nt":  # ok
    pass

reveal_type(TYPE_CHECKING)  # revealed: Literal[True]

if TYPE_CHECKING:  # ok
    pass

reveal_type(typing.TYPE_CHECKING)  # revealed: Literal[True]

if not typing.TYPE_CHECKING:  # ok
    pass

if sys.version_info < (3, 15):
    pass
elif (3, 12) <= sys.version_info < (3, 13):  # ok
    pass

if os.name == "posix":
    pass
elif os.name == "nt":  # ok
    pass
```

This also applies to the enabled-by-default `redundant-condition` rule, which only applies when
checking a condition that is not inferred as being assignable to `int`. A value that depends on an
environment guard is exempt whether it is assigned using a conditional expression or an `if`
statement:

`b.py`:

```py
import sys

catch_exe_failure = "\n" if sys.platform == "win32" else ""

reveal_type(catch_exe_failure)  # revealed: Literal[""]

if catch_exe_failure:  # ok
    pass

if sys.platform == "win32":
    line_prefix = "\n"
else:
    line_prefix = ""

reveal_type(line_prefix)  # revealed: Literal[""]

if line_prefix:  # ok
    pass
```

This even applies to cases where the value of one of these constants is aliased to a variable in the
module namespace:

`c.py`:

```py
import os
import sys
from os import name as os_name
from typing import TYPE_CHECKING
from typing_extensions import TYPE_CHECKING as TYPE_CHECKINGGGGG
from sys import version_info as foo, platform as sys_platform

PLATFORM = sys.platform

if PLATFORM == "linux":  # ok
    pass

PLATFORM_ALIAS = PLATFORM

if PLATFORM_ALIAS == "linux":  # ok
    pass

OS_MODULE = os
OPERATING_SYSTEM = OS_MODULE.name

if OPERATING_SYSTEM == "posix":  # ok
    pass

IS_PY314 = sys.version_info >= (3, 14)
reveal_type(IS_PY314)  # revealed: Literal[True]

if IS_PY314:  # ok
    pass

if not IS_PY314:  # ok
    pass

VERSION_INFO = sys.version_info

if VERSION_INFO >= (3, 14):  # ok
    pass

CHECKING = TYPE_CHECKING

if CHECKING:  # ok
    pass

ORDINARY_CONSTANT = 1 == 1

if ORDINARY_CONSTANT:  # error: [redundant-condition-strict]
    pass

BAR = foo

reveal_type(BAR >= (3, 14))  # revealed: Literal[True]

if BAR >= (3, 14):  # ok
    pass

reveal_type(TYPE_CHECKINGGGGG)  # revealed: Literal[True]

if TYPE_CHECKINGGGGG:
    pass

reveal_type(sys_platform)  # revealed: Literal["linux"]

if sys_platform == "linux":  # ok
    pass

reveal_type(os_name)  # revealed: Literal["posix"]

if os_name == "posix":  # ok
    pass
```

And even in other imported modules:

`d.py`:

```py
import c
from b import line_prefix
from c import IS_PY314, PLATFORM, BAR

if line_prefix:  # ok
    pass

if PLATFORM == "linux":  # ok
    pass

if c.PLATFORM_ALIAS == "linux":  # ok
    pass

if IS_PY314:  # ok
    pass

reveal_type(BAR >= (3, 14))  # revealed: Literal[True]

if BAR >= (3, 14):  # ok
    pass
```

Attribute aliases retain their environment-dependent origin. Different members of the same receiver
can have different origins, and rebinding or narrowing the receiver can change which definition an
attribute refers to.

`attribute_aliases.py`:

```py
import sys
from typing import Final

class PlatformConfig:
    enabled: Final = sys.platform == "linux"
    fixed: Final = True

class FixedConfig:
    enabled: Final = True

def rebound_receiver():
    config = PlatformConfig()
    if config.enabled:  # ok
        pass
    if config.fixed:  # error: [redundant-condition-strict] "Condition `config.fixed` is always true"
        pass

    config = FixedConfig()
    if config.enabled:  # error: [redundant-condition-strict] "Condition `config.enabled` is always true"
        pass

def narrowed_receiver(config: PlatformConfig | FixedConfig):
    if config.enabled:  # ok
        pass

    if isinstance(config, FixedConfig):
        if config.enabled:  # error: [redundant-condition-strict] "Condition `config.enabled` is always true"
            pass
    else:
        if config.enabled:  # ok
            pass
```

Named expressions and unpacked assignments preserve the same environment-dependent origin as
ordinary assignments. Their aliases remain exempt when tested later.

`assignment_forms.py`:

```py
import sys

if windows := sys.platform == "win32":  # ok
    pass
if windows:  # ok
    pass

unix, version = sys.platform != "win32", sys.version_info
if unix:  # ok
    pass
if version >= (3, 14):  # ok
    pass

def local_aliases():
    if is_windows := sys.platform == "win32":  # ok
        pass
    if is_windows:  # ok
        pass

    is_unix, major = sys.platform != "win32", sys.version_info.major
    if is_unix:  # ok
        pass
    if major >= 3:  # ok
        pass

if ordinary := 1 == 1:  # error: [redundant-condition-strict] "Condition `ordinary := 1 == 1` is always true"
    pass
if ordinary:  # error: [redundant-condition-strict] "Condition `ordinary` is always true"
    pass
```

Augmented assignments also preserve the environment-dependent origin of their right-hand side.

`augmented_assignment.py`:

```py
import sys

platform = ""
platform += sys.platform
if platform == "win32":  # ok
    pass

fixed = ""
fixed += "linux"
if fixed == "win32":  # error: [redundant-condition-strict] "Condition `fixed == "win32"` is always false"
    pass
```

Following aliases also terminates when assignments form a cycle. An ordinary cycle does not make an
always-truthy condition environment-dependent, whether the aliases are names or instance attributes.

`cyclic_aliases.py`:

```py
def plain_cycle(flag: bool):
    first = second = "ready"
    while flag:
        first = second
        second = first
    if first:  # error: [redundant-condition] "Nonempty string `first` is always truthy (has type `Literal["ready"]`)"
        pass

class AttributeCycle:
    def check(self, flag: bool):
        self.first = self.second = "ready"

        while flag:
            self.first = self.second
            self.second = self.first

        # error: [redundant-condition] "Nonempty string `self.first` is always truthy (has type `Literal["ready"]`)"
        if self.first:
            pass
```

An environment-dependent assignment is still recognized after following a cycle of
instance-attribute aliases.

```py
import sys

class PlatformAttributeCycle:
    def check(self, flag: bool):
        self.first = self.second = "ready"
        while flag:
            self.first = self.second
            self.second = self.first
            self.second = sys.platform
        reveal_type(bool(self.first))  # revealed: Literal[True]
        if self.first:
            pass
```

## Environment-dependent assignments that reach the use

Only assignments that reach a condition can make it environment-dependent. A later assignment or an
overwritten value does not exempt an otherwise redundant condition:

```py
import sys

def later_assignment():
    value = 1
    if value:  # error: [redundant-condition-strict]
        pass
    value = sys.platform

def overwritten_assignment():
    value = sys.platform
    value = 1
    if value:  # error: [redundant-condition-strict]
        pass
```

Following an alias uses the assignments that reach its source expression. Reassigning the source
afterward does not change the alias's origin:

```py
def fixed_alias():
    source = 1
    alias = source
    source = sys.platform
    if alias:  # error: [redundant-condition-strict]
        pass

def environment_alias():
    source = sys.platform
    alias = source
    source = 1
    if alias == "linux":  # ok
        pass
```

An augmented assignment also depends on the previous value of its target:

```py
def augmented_assignment():
    value = sys.platform
    value += ""
    if value == "linux":  # ok
        pass
```

## Environment-dependent assignments in separate branches

An assignment in one branch does not affect a use in the other branch:

```py
import sys

def separate_branches(flag: bool):
    if flag:
        value = sys.platform
    else:
        value = 1
        if value:  # error: [redundant-condition-strict]
            pass
```

After branches merge, a reaching environment-dependent assignment still exempts the condition.
Assignments selected by an environment guard retain that exemption too:

```py
def reaching_assignment(flag: bool):
    if flag:
        value = sys.platform
    else:
        value = "ready"
    if value:  # ok
        pass

def reaching_guard():
    if sys.platform == "linux":
        value = 1
    else:
        value = 2
    if value:  # ok
        pass
```

An environment guard around a use does not change the origin of an earlier assignment:

```py
def fixed_value_under_environment_guard():
    value = 1
    if sys.platform == "linux":
        if value:  # error: [redundant-condition-strict]
            pass
```

## Environment-dependent values across scope boundaries

A class body sees the enclosing bindings present when it executes. A function can instead read a
module variable assigned after the function is defined:

```py
import sys

value = 1

class Snapshot:
    if value:  # error: [redundant-condition-strict]
        pass

value = sys.platform

def lazy_read():
    if later_platform == "linux":  # ok
        pass

later_platform = sys.platform
```

An assignment before the use also replaces an environment-dependent value reached through a `global`
or `nonlocal` declaration:

```py
global_value = sys.platform

def overwrite_global():
    global global_value
    global_value = 1
    if global_value:  # error: [redundant-condition-strict]
        pass

def outer():
    nonlocal_value = sys.platform

    def overwrite_nonlocal():
        nonlocal nonlocal_value
        nonlocal_value = 1
        if nonlocal_value:  # error: [redundant-condition-strict]
            pass
```

A walrus assignment in an eagerly evaluated comprehension can supply the environment-dependent value
to its enclosing scope:

```py
def comprehension_assignment():
    value = ""
    [(value := sys.platform) for _ in range(1)]
    if value is None:  # ok
        pass
```

Star imports preserve the imported value's environment-dependent origin:

```py
from sys import *

if platform == "linux":  # ok
    pass
```

## Environment-dependent attribute assignments that reach the use

An attribute with a definite assignment at the use follows the same rules as a local variable:

```py
import sys

class Config:
    def later_assignment(self):
        self.value = 1
        if self.value:  # error: [redundant-condition-strict]
            pass
        self.value = sys.platform

    def overwritten_assignment(self):
        self.value = sys.platform
        self.value = 1
        if self.value:  # error: [redundant-condition-strict]
            pass

    def reaching_assignment(self):
        self.value = sys.platform
        if self.value == "linux":  # ok
            pass
```

Aliases of attributes also retain the origin of the value at the source expression:

```py
class AttributeAlias:
    def check(self):
        self.value = 1
        alias = self.value
        self.value = sys.platform
        if alias:  # error: [redundant-condition-strict]
            pass
```

## Environment-dependent implicit instance attributes

Without a definite assignment at the use, an instance attribute can obtain its value from another
method. Its environment-dependent origin still exempts the condition, including when an ordinary
assignment in the current method only occurs on some paths:

```py
import sys

class Config:
    def __init__(self):
        self.value = sys.platform

    def check(self):
        reveal_type(self.value)  # revealed: str
        if self.value is None:  # ok
            pass

    def possibly_assigned(self, flag: bool):
        if flag:
            self.value = "ready"
        if self.value is None:  # ok
            pass
```

An augmented assignment reads its previous value, including an implicit instance attribute or a
variable in an enclosing scope:

```py
class AugmentedConfig:
    def __init__(self):
        self.value = sys.platform

    def check(self):
        self.value += ""
        if self.value is None:  # ok
            pass

value = sys.platform

def augmented_global():
    global value
    value += ""
    if value is None:  # ok
        pass
```

## Environment-dependent assignment guards

An assignment can depend on nested conditions or aliases of environment guards. The assigned value
remains exempt when tested inside a function:

```py
import sys

WINDOWS = sys.platform == "win32"

def nested_guards(enabled: bool):
    if enabled:
        if WINDOWS:
            prefix = "\n"
        else:
            prefix = ""
        reveal_type(prefix)  # revealed: Literal[""]
        if prefix:  # ok
            pass
```

Boolean values assigned under compound environment guards are also exempt, although they would
otherwise be reported by the strict rule:

```py
import os
from typing import TYPE_CHECKING

if os.name == "posix" and TYPE_CHECKING:
    enabled = True
else:
    enabled = False

reveal_type(enabled)  # revealed: Literal[True]
if enabled:  # ok
    pass
```

Assignments in `match` cases depend on the subject being matched, just as assignments in an `if`
statement depend on its condition:

```py
match sys.platform:
    case "win32":
        marker = ">"
    case _:
        marker = ""

reveal_type(marker)  # revealed: Literal[""]
if marker:  # ok
    pass
```

Ordinary predicates do not exempt assignments. A predicate can itself refer to the variable being
assigned without making it environment-dependent:

```py
def ordinary_guard(flag: bool):
    if flag:
        value = "ready"
    else:
        value = "ready"
    if value:  # error: [redundant-condition] "Nonempty string `value` is always truthy (has type `Literal["ready"]`)"
        pass

def recursive_guard():
    value = "ready"
    if value:  # error: [redundant-condition] "Nonempty string `value` is always truthy (has type `Literal["ready"]`)"
        value = "still ready"
```

A completed environment-dependent branch or a call that merely reads an environment constant does
not make subsequent assignments environment-dependent:

```py
if sys.platform == "win32":
    pass

print(sys.platform)
fixed = "ready"
if fixed:  # error: [redundant-condition] "Nonempty string `fixed` is always truthy (has type `Literal["ready"]`)"
    pass
```

## Environment-dependent constants in bundled stubs

The default pickle protocol changed in Python 3.14, and the value of `os.SEEK_HOLE` varies by
platform. Both constants have literal types for a given target, but conditions that depend on them
remain exempt.

### Python 3.14 on Linux

```py
import os
import pickle

reveal_type(pickle.DEFAULT_PROTOCOL)  # revealed: Literal[5]
override = None if pickle.DEFAULT_PROTOCOL == 5 else 5  # ok
reveal_type(override)  # revealed: None
if override:  # ok
    pass

# The same stub defines HIGHEST_PROTOCOL unconditionally.
if pickle.HIGHEST_PROTOCOL == 5:  # error: [redundant-condition-strict]
    pass

reveal_type(os.SEEK_HOLE)  # revealed: Literal[4]
if os.SEEK_HOLE == 4:  # ok
    pass
```

### Python 3.13 on macOS

```toml
[environment]
python-version = "3.13"
python-platform = "darwin"
```

```py
import os
import pickle

reveal_type(pickle.DEFAULT_PROTOCOL)  # revealed: Literal[4]
if pickle.DEFAULT_PROTOCOL == 5:  # ok
    pass

reveal_type(os.SEEK_HOLE)  # revealed: Literal[3]
if os.SEEK_HOLE == 4:  # ok
    pass
```

## Environment-dependent loop targets

Loop targets inherit the environment-dependent origin of their iterable, including when the target
is unpacked or an alias is tested inside the loop.

```py
import sys

for is_windows in (sys.platform == "win32",):
    if is_windows:  # ok
        pass

for platform, version in ((sys.platform, sys.version_info),):
    alias = platform
    if alias == "win32":  # ok
        pass
    if version >= (3, 14):  # ok
        pass
```

Comprehension targets follow the same rule. The first iterable is evaluated in the enclosing scope;
later iterables are evaluated in the comprehension's scope.

```py
[flag for flag in (sys.platform == "win32",) if flag]  # ok
[flag for _ in range(1) for flag in (sys.platform == "win32",) if flag]  # ok
[flag for flag, _ in ((sys.platform == "win32", 0),) if flag]  # ok
```

Loop and comprehension targets without an environment-dependent source still produce diagnostics.

```py
for fixed in (True,):
    if fixed:  # error: [redundant-condition-strict] "Condition `fixed` is always true"
        pass

[fixed for fixed in (True,) if fixed]  # error: [redundant-condition-strict] "Condition `fixed` is always true"
```

## Environment-dependent pattern captures

Pattern captures inherit the environment-dependent origin of the match subject. This applies to
simple captures, unpacked captures, and aliases used in case guards.

```py
import sys

match sys.platform:
    case platform:
        if platform == "win32":  # ok
            pass

match (sys.platform, sys.version_info):
    case (platform, version):
        if platform == "win32":  # ok
            pass
        if version >= (3, 14):  # ok
            pass

match sys.platform == "win32":
    case is_windows if is_windows:  # ok
        pass
```

A capture of an ordinary constant is not exempt.

```py
match True:
    case fixed:
        if fixed:  # error: [redundant-condition-strict] "Condition `fixed` is always true"
            pass
```

## Environment-dependent context manager bindings

A `with` target can also inherit an environment-dependent value from its context expression.

```py
import sys
from contextlib import nullcontext

with nullcontext(sys.version_info) as version:
    if version >= (3, 14):  # ok
        pass

with nullcontext((1,)) as fixed:
    if fixed:  # error: [redundant-condition] "Object of type `tuple[int]` is always truthy"
        pass
```

## Environment references in called `lambda` functions and consumed generators

If the top-level expression is a `lambda` or a generator, we know that the inferred type of the
expression will always be the same regardless of whether a subexpression is defined in terms of
`sys.version_info`, `sys.platform`, `os.name`, or similar. Therefore we continue to emit diagnostics
on these:

```py
import sys

if lambda: sys.version_info >= (3, 12):  # snapshot: redundant-condition
    pass

if (sys.platform == "linux" for _ in range(1)):  # error: [redundant-condition]
    pass
```

```snapshot
warning[redundant-condition]: Function object is always truthy
 --> src/mdtest_snippet.py:3:4
  |
3 | if lambda: sys.version_info >= (3, 12):  # snapshot: redundant-condition
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Did you mean to call this function?
```

However, if a `lambda`, generator or similar is found as a subexpression, we recurse into that
subexpression to search for references to `sys.version_info`, `os.name`, `sys.platform` and
`typing.TYPE_CHECKING`. This is because calls can execute `lambda` bodies or consume generator
expressions:

```py
if (lambda: sys.version_info >= (3, 12))():  # ok
    pass
if next(sys.platform == "linux" for _ in range(1)):  # ok
    pass

if (lambda: sys.platform)():  # ok
    pass
if next(sys.version_info for _ in range(1)):  # ok
    pass
```

The exemption also follows assignments and aliases, including when a named generator is consumed.

```py
platform = (lambda: sys.platform)()
if platform:  # ok
    pass

platforms = (sys.platform for _ in range(1))
alias = platforms
if next(alias):  # ok
    pass
```

## Deliberately exhaustive `if` statements

A common pattern is to have an `if` condition that is deliberately always true or false, so that the
user can assert exhaustiveness explicitly. We detect these cases and avoid emitting diagnostics on
them.

```py
import sys
from typing_extensions import assert_never

def f1(x: int | str):
    if isinstance(x, int):
        pass
    # always True, but no diagnostic emitted: the `else` block following only contains `raise` statements
    elif isinstance(x, str):
        pass
    else:
        raise AssertionError
        """Here's some documentation for why we raised `AssertionError` there"""
        
def f2(x: int | str):
    if isinstance(x, int):
        pass
    # always False, but no diagnostic emitted: the only nontrivial statmements in the block
    # are `raise` statements
    elif not isinstance(x, str):
        raise AssertionError
        pass
        ...
        pass

def f3(x: int | str):
    if isinstance(x, int):
        pass
    # always True, but no diagnostic emitted: the `else` block following only contains `assert` statements
    elif isinstance(x, str):
        pass
    else:
        assert False, "unreachable"

def f4(x: int | str):
    if isinstance(x, int):
        pass
    # always True, but no diagnostic emitted: the `else` block following only contains calls that return `Never`
    elif isinstance(x, str):
        pass
    else:
        assert_never(x)

def f5(x: int | str):
    if isinstance(x, int):
        pass
    # always True, but no diagnostic emitted: the `else` block following only contains calls that return `Never`
    elif isinstance(x, str):
        pass
    else:
        "Some documentation as a standalone string, weirdly"
        sys.exit("This should never happen??")

def f6(x: int):
    # always True, but no diagnostic emitted: the block inside the `if` only contains `raise` statements
    if not isinstance(x, int):
        raise TypeError

def f7(x: int | str):
    if isinstance(x, int):
        pass
    # always True, but no diagnostic emitted: the `else` block following only contains `raise` statements
    elif isinstance(x, str) and not isinstance(x, int):
        pass
    else:
        raise AssertionError

def f8(x: int | str):
    if isinstance(x, int):
        pass
    # always False, but no diagnostic emitted: the block only contains `raise` statements
    elif not isinstance(x, str) or isinstance(x, int):
        raise AssertionError

def f9(x: str):
    # always False, but no diagnostic emitted: the block only contains `raise` statements
    if isinstance(x, str) and not isinstance(x, str):
        raise AssertionError

def f10(x: str):
    # always False, but no diagnostic emitted: the block only contains `raise` statements
    if not (isinstance(x, str) and isinstance(x, str)):
        raise TypeError

def coinflip() -> bool:
    return True

def f11(x: str):
    # always True, but no diagnostic emitted: every control flow path can be easily determined
    # to end in a terminal statement
    if not isinstance(x, str):
        if coinflip():
            message = "seems bad"
            raise TypeError(message)
        else:
            assert False, "oh no"
```

We also avoid emitting the diagnostic if the exhaustiveness check just follows the `if` check, and
is not in an `else` branch:

```py
def g(x: int | str):
    if isinstance(x, int):
        return

    # always True, but no diagnostic emitted: the code following only contains `raise` statements
    if isinstance(x, str):
        return

    raise AssertionError

def g2(x: int | str):
    if isinstance(x, int):
        return
    # always True, but no diagnostic emitted: the code following only contains `assert` statements
    elif isinstance(x, str):
        return
    
    assert False, "unreachable"
```

This also works if the entire block is nested:

```py
def unrelated_condition() -> bool:
    return False

def h(x: int | str):
    if unrelated_condition():
        if isinstance(x, int):
            return

        # always True, but no diagnostic emitted: the code following only contains `raise` statements
        if isinstance(x, str):
            return

        raise AssertionError
    # do other things that aren't raises or assertions:
    x = 1
```

An assertion that always succeeds does not establish exhaustiveness, whether it appears in the
conditional body, an `else` block, or immediately after the statement:

```py
def successful_assertion_in_body(value: int):
    if value is None:  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        assert True

def successful_assertion_in_else(value: int):
    if value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        pass
    else:
        assert True

def successful_assertion_after_if(value: int):
    if value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        pass
    assert True
```

A nested conditional is only a defensive exit if its initial `if` body and every `elif` and `else`
body end in defensive exits. A body that falls through does not establish exhaustiveness.

```py
def nested_fallthrough(value: int, flag: bool):
    if value is None:  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        if flag:
            print(value)
        else:
            raise AssertionError

def nested_without_else(value: int, flag: bool):
    if value is None:  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        if flag:
            raise AssertionError
```

The first condition's type does not affect whether a later boolean condition is recognized as a
defensive check. Non-boolean conditions still produce the ordinary diagnostic, even when followed by
a defensive exit and the strict rule is enabled.

Note that in some cases we add secondary annotations to note that a later statement is inferred as
unreachable, but we do not do that here:

```py
def defensive_elif(items: list[int], value: int):
    if items:
        pass
    elif value is None:
        raise AssertionError

def predicate() -> bool:
    return False

def uncalled_function(flag: bool):
    if flag:
        return
    elif predicate:  # snapshot: redundant-condition
        return
    raise AssertionError
```

```snapshot
warning[redundant-condition]: Function `predicate` is always truthy
   --> src/mdtest_snippet.py:166:10
    |
166 |     elif predicate:  # snapshot: redundant-condition
    |          ^^^^^^^^^ Did you mean to call this function?
help: Replace with `predicate()`
    |
165 |         return
    -     elif predicate:  # snapshot: redundant-condition
166 +     elif predicate():  # snapshot: redundant-condition
167 |         return
    |
note: This is an unsafe fix and may change runtime behavior
```

## Defensive operands in ambiguous conditions

Type annotations are not enforced at runtime, and not all users run type checkers on their code.
Defensive runtime type checks are therefore common in well-written Python code.

In these examples, a caller could pass `None` despite the `int` annotation. We report no diagnostic
on the redundant condition because it can help reject that input: `value is not None` would be false
and lead to the `else` branch, while `value is None` would be true and enter the raising body:

```py
def defensive_else(value: int, enabled: bool):
    # ok: `value is not None` is always true, but the `else` branch
    # contains a defensive exit.
    if enabled and value is not None:
        print(value)
    else:
        raise TypeError

def defensive_body(value: int, enabled: bool):
    # ok: `value is None` is always false, but the `if` branch
    # contains a defensive exit.
    if enabled or value is None:
        raise TypeError
```

Negation reverses which branch an operand's truthiness contributes to. Defensive exits following an
early return also exempt the condition from being reported by either rule:

```py
def negated_defensive_body(value: int, enabled: bool):
    if not (enabled and value is not None):  # ok
        raise TypeError

def defensive_fallthrough(value: int, enabled: bool):
    if enabled and value is not None:  # ok
        return value
    raise TypeError
```

A defensive exit does not exempt an operand whose opposite truthiness would contribute to taking the
other branch. For example, a false result for `value is not None` below would skip the `raise`
rather than reach it:

```py
def nondefensive_operand(value: int, enabled: bool):
    if enabled and value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        raise TypeError

def negated_nondefensive_operand(value: int, enabled: bool):
    if not (enabled or value is None):  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        raise TypeError
```

Tests inside call arguments are independent of the enclosing condition's branches, so they do not
inherit its defensive-exit exemption:

```py
def accepts(value: bool) -> bool:
    return value

def independent_test(value: int):
    if accepts(not (value is None)):  # error: [redundant-condition-strict] "Condition `value is None` is always false"
        raise TypeError
```

## Implicit `else` branches

When an `if` body exits and the `if` statement has no explicit `else` branch, the following
statements act as an implicit `else`. Defensive checks in these implicit `else` branches are
recognised in the same way as defensive checks in explicit `else` branches. Ordinary fallthrough,
however, does not establish an implicit `else`.

For example, an unrelated assertion after an `if` does not suppress a redundant-condition diagnostic
when the `if` body ends in an ordinary call:

```py
def fallthrough(value: int, limit: int):
    if value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        print(value)
    assert limit > 0
```

The same applies to a final `elif` whose body falls through:

```py
def fallthrough_elif(value: int | str):
    if isinstance(value, int):
        return
    elif isinstance(value, str):  # error: [redundant-condition-strict] "Condition `isinstance(value, str)` is always true"
        print(value)
    raise TypeError
```

We recognize an implicit `else` when the preceding `if` or `elif` branch ends in a `return`,
`break`, `continue`, `raise`, a call returning `Never`, or a potentially failing assertion.

A `break` skips the rest of the loop body, so the statement following the `break` here acts as an
implicit `else`. We therefore do not emit a `redundant-condition-strict` diagnostic here, since the
branch is clearly marked as "deliberately unreachable" by the fact that it always raises:

```py
def break_after_valid_value(values: list[int]):
    for value in values:
        if isinstance(value, int):  # ok
            break
        raise TypeError("expected an integer")
```

A `continue` also skips the rest of the loop body, so the same exemption applies -- no
`redundant-condition-strict` diagnostic is emitted here:

```py
def continue_after_valid_value(values: list[int]):
    for value in values:
        if isinstance(value, int):  # ok
            continue
        raise TypeError("expected an integer")
```

Non-boolean conditions still produce `redundant-condition` when the truthy branch ends in `break` or
`continue`, even if the following statements raise, however:

```py
def non_boolean_break(values: list[tuple[int, int]]):
    for value in values:
        if value:  # error: [redundant-condition] "Object of type `tuple[int, int]` is always truthy"
            break
        raise TypeError("expected a nonempty tuple")

def non_boolean_continue(values: list[tuple[int, int]]):
    for value in values:
        if value:  # error: [redundant-condition] "Object of type `tuple[int, int]` is always truthy"
            continue
        raise TypeError("expected a nonempty tuple")
```

A nested `if` must have an explicit `else`, and every branch must end in one of the recognized
exits. These exits can be mixed within the nested conditional:

```py
from typing import Never

def stop() -> Never:
    raise RuntimeError

def nested_exits(value: int, choice: int, valid: bool):
    if value is not None:
        if choice == 0:
            return value
        elif choice == 1:
            raise ValueError
        elif choice == 2:
            stop()
        elif choice == 3:
            assert False
        else:
            assert valid
    raise TypeError
```

Potentially failing assertions count as exits even when they might succeed, because this heuristic
prioritises minimising false positives over catching every possible error. An assertion that always
succeeds does not count as an exit:

```py
def successful_assertion(value: int):
    if value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        assert True
    raise TypeError
```

A nested conditional that has a branch that falls through, or lacks an explicit `else`, does not
establish an implicit `else` after the outer `if`:

```py
def nested_fallthrough(value: int, flag: bool):
    if value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        if flag:
            return value
        else:
            print(value)
    raise TypeError

def nested_without_else(value: int, flag: bool):
    if value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        if flag:
            return value
    raise TypeError
```

An ordinary return in the implicit `else` is not a defensive exit, so it does not establish
exhaustiveness:

```py
def ordinary_return(value: int):
    if value is not None:  # error: [redundant-condition-strict] "Condition `value is not None` is always true"
        return value
    return 0
```

## Awaited defensive exits

Awaiting an async function that returns `Never` is a defensive exit, just like calling a synchronous
function that returns `Never`. Merely creating its coroutine does not exit the suite.

```py
from typing import Never

def stop() -> Never:
    raise TypeError

async def async_stop() -> Never:
    raise TypeError

def synchronous(value: int):
    if value is None:  # ok
        stop()

async def asynchronous(value: int):
    if value is None:  # ok
        await async_stop()

async def implicit_else(value: int):
    if value is not None:  # ok
        await async_stop()
    raise TypeError

async def not_awaited(value: int):
    if value is not None:  # error: [redundant-condition-strict]
        async_stop()  # error: [unused-coroutine]
    raise TypeError
```

## Dunder methods that return `NotImplemented`

In dunder methods, it is usually more idiomatic to `return NotImplemented` rather than `raise` if
you're writing code with defensive runtime checks. We support this pattern too:

```py
class Foo:
    def __add__(self, other: "Foo") -> "Foo":
        # ok, even though this is inferred as always `True`!
        if not isinstance(other, Foo):
            return NotImplemented
        return self
```

## Tests that include walrus expressions

Walrus expressions always have side effects, so an always-true walrus expression may not always be
redundant. Examples of this can be found in CPython's scripts, where deliberately true walrus
expressions are used to continue the boolean-expression chain:

- <https://github.com/python/cpython/blob/f74cdf80a120649e4c353430da8cbd1305c00993/Tools/peg_generator/pegen/grammar_parser.py#L152-L168>

It is arguably always possible to write this kind of code in a clearer, more obvious way, so we
still emit a diagnostic on code like this, even though it may be deliberate. However, we use the
`redundant-condition-strict` rule for these patterns, so that the rule that is enabled by default is
unopinionated:

```py
def coinflip1() -> bool:
    return True

def coinflip2() -> bool:
    return True

foo = ("foo",)

# the always-truthy item is a `tuple[Literal["bar"]]`,
# so this would normally trigger `redundant-condition`,
# but the presence of the walrus expression means we use
# the disabled-by-default error code.
if coinflip1() and (foo := ("bar",)) and coinflip2():  # error: [redundant-condition-strict]
    ...
```

Walruses in `lambda` defaults or eager comprehensions can run while the condition is evaluated.
These conditions also use the strict rule.

```py
def eager_walruses(items: list[int]):
    if ((lambda value=(saved := 1): value),):  # error: [redundant-condition-strict]
        pass
    if ([saved := item for item in items],):  # error: [redundant-condition-strict]
        pass
    if ({saved := item for item in items},):  # error: [redundant-condition-strict]
        pass
    if ({item: (saved := item) for item in items},):  # error: [redundant-condition-strict]
        pass
```

## Walrus expressions in called `lambda` functions and consumed generators

Calling a `lambda` or consuming a generator can evaluate a walrus in its body. The nonempty tuples
returned here are always truthy, but the assignments run when evaluating the conditions. These
conditions therefore use only the strict rule.

```py
if (lambda: (value := (1,)))():  # error: [redundant-condition-strict]
    pass
if next((value := (1,)) for _ in range(1)):  # error: [redundant-condition-strict]
    pass
if next((1,) for item in range(3) if (value := item > 0)):  # error: [redundant-condition-strict]
    pass
```
