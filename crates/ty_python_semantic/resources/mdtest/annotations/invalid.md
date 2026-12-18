# Tests for invalid types in type expressions

## Invalid types are rejected

Many types are illegal in the context of a type expression:

```py
import typing
from ty_extensions import AlwaysTruthy, AlwaysFalsy
from typing_extensions import Literal, Never

class A: ...

def _(
    a: type[int],
    b: AlwaysTruthy,
    c: AlwaysFalsy,
    d: Literal[True],
    e: Literal["bar"],
    f: Literal[b"foo"],
    g: tuple[int, str],
    h: Never,
    i: int,
    j: A,
):
    def foo(): ...
    def invalid(
        a_: a,  # error: [invalid-type-form] "Variable of type `type[int]` is not allowed in a parameter annotation"
        b_: b,  # error: [invalid-type-form]
        c_: c,  # error: [invalid-type-form]
        d_: d,  # error: [invalid-type-form]
        e_: e,  # error: [invalid-type-form]
        f_: f,  # error: [invalid-type-form]
        g_: g,  # error: [invalid-type-form]
        h_: h,  # error: [invalid-type-form]
        i_: typing,  # error: [invalid-type-form]
        j_: foo,  # error: [invalid-type-form]
        k_: i,  # error: [invalid-type-form] "Variable of type `int` is not allowed in a parameter annotation"
        l_: j,  # error: [invalid-type-form] "Variable of type `A` is not allowed in a parameter annotation"
    ):
        reveal_type(a_)  # revealed: Unknown
        reveal_type(b_)  # revealed: Unknown
        reveal_type(c_)  # revealed: Unknown
        reveal_type(d_)  # revealed: Unknown
        reveal_type(e_)  # revealed: Unknown
        reveal_type(f_)  # revealed: Unknown
        reveal_type(g_)  # revealed: Unknown
        reveal_type(h_)  # revealed: Unknown
        reveal_type(i_)  # revealed: Unknown
        reveal_type(j_)  # revealed: Unknown

# Inspired by the conformance test suite at
# https://github.com/python/typing/blob/d4f39b27a4a47aac8b6d4019e1b0b5b3156fabdc/conformance/tests/aliases_implicit.py#L88-L122
B = [x for x in range(42)]
C = {x for x in range(42)}
D = {x: y for x, y in enumerate(range(42))}
E = (x for x in range(42))

def _(
    b: B,  # error: [invalid-type-form]
    c: C,  # error: [invalid-type-form]
    d: D,  # error: [invalid-type-form]
    e: E,  # error: [invalid-type-form]
):
    reveal_type(b)  # revealed: Unknown
    reveal_type(c)  # revealed: Unknown
    reveal_type(d)  # revealed: Unknown
    reveal_type(e)  # revealed: Unknown
```

## Invalid AST nodes

```py
from typing import TypeVar

T = TypeVar("T")

def bar() -> None:
    return None

def outer_sync():  # `yield` from is only valid syntax inside a synchronous function
    def _(
        a: (yield from [1]),  # error: [invalid-type-form] "`yield from` expressions are not allowed in parameter annotations"
    ): ...

async def baz(): ...
async def outer_async():  # avoid unrelated syntax errors on `yield` and `await`
    def _(
        a: 1,  # error: [invalid-type-form] "Int literals are not allowed in this context in a parameter annotation"
        b: 2.3,  # error: [invalid-type-form] "Float literals are not allowed in parameter annotations"
        c: 4j,  # error: [invalid-type-form] "Complex literals are not allowed in parameter annotations"
        d: True,  # error: [invalid-type-form] "Boolean literals are not allowed in this context in a parameter annotation"
        # error: [unsupported-operator]
        # error: [invalid-type-form] "Bytes literals are not allowed in this context in a parameter annotation"
        e: int | b"foo",
        f: 1 and 2,  # error: [invalid-type-form] "Boolean operations are not allowed in parameter annotations"
        g: 1 or 2,  # error: [invalid-type-form] "Boolean operations are not allowed in parameter annotations"
        h: (foo := 1),  # error: [invalid-type-form] "Named expressions are not allowed in parameter annotations"
        i: not 1,  # error: [invalid-type-form] "Unary operations are not allowed in parameter annotations"
        j: lambda: 1,  # error: [invalid-type-form] "`lambda` expressions are not allowed in parameter annotations"
        k: 1 if True else 2,  # error: [invalid-type-form] "`if` expressions are not allowed in parameter annotations"
        l: await baz(),  # error: [invalid-type-form] "`await` expressions are not allowed in parameter annotations"
        m: (yield 1),  # error: [invalid-type-form] "`yield` expressions are not allowed in parameter annotations"
        n: 1 < 2,  # error: [invalid-type-form] "Comparison expressions are not allowed in parameter annotations"
        o: bar(),  # error: [invalid-type-form] "Function calls are not allowed in parameter annotations"
        # error: [unsupported-operator]
        # error: [invalid-type-form] "F-strings are not allowed in parameter annotations"
        p: int | f"foo",
        # error: [invalid-type-form] "Only simple names and dotted names can be subscripted in parameter annotations"
        q: [1, 2, 3][1:2],
        # error: [invalid-type-form] "Only simple names and dotted names can be subscripted in parameter annotations"
        r: list[T][int],
        # error: [invalid-type-form] "Only simple names and dotted names can be subscripted in parameter annotations"
        s: list[list[T][int]],
    ):
        reveal_type(a)  # revealed: Unknown
        reveal_type(b)  # revealed: Unknown
        reveal_type(c)  # revealed: Unknown
        reveal_type(d)  # revealed: Unknown
        reveal_type(e)  # revealed: int | Unknown
        reveal_type(f)  # revealed: Unknown
        reveal_type(g)  # revealed: Unknown
        reveal_type(h)  # revealed: Unknown
        reveal_type(i)  # revealed: Unknown
        reveal_type(j)  # revealed: Unknown
        reveal_type(k)  # revealed: Unknown
        reveal_type(l)  # revealed: Unknown
        reveal_type(m)  # revealed: Unknown
        reveal_type(n)  # revealed: Unknown
        reveal_type(o)  # revealed: Unknown
        reveal_type(p)  # revealed: int | Unknown
        reveal_type(q)  # revealed: Unknown

class Mat:
    def __init__(self, value: int):
        self.value = value

    def __matmul__(self, other) -> int:
        return 42

def invalid_binary_operators(
    a: "1" + "2",  # error: [invalid-type-form] "Invalid binary operator `+` in a parameter annotation"
    b: 3 - 5.0,  # error: [invalid-type-form] "Invalid binary operator `-` in a parameter annotation"
    c: 4 * -2,  # error: [invalid-type-form] "Invalid binary operator `*` in a parameter annotation"
    d: Mat(4) @ Mat(2),  # error: [invalid-type-form] "Invalid binary operator `@` in a parameter annotation"
    e: 10 / 2,  # error: [invalid-type-form] "Invalid binary operator `/` in a parameter annotation"
    f: 10 % 3,  # error: [invalid-type-form] "Invalid binary operator `%` in a parameter annotation"
    g: 2**-0.5,  # error: [invalid-type-form] "Invalid binary operator `**` in a parameter annotation"
    h: 10 // 3,  # error: [invalid-type-form] "Invalid binary operator `//` in a parameter annotation"
    i: 1 << 2,  # error: [invalid-type-form] "Invalid binary operator `<<` in a parameter annotation"
    j: 4 >> 42,  # error: [invalid-type-form] "Invalid binary operator `>>` in a parameter annotation"
    k: 5 ^ 3,  # error: [invalid-type-form] "Invalid binary operator `^` in a parameter annotation"
    # error: [invalid-type-form] "Int literals are not allowed in this context in a parameter annotation"
    # error: [invalid-type-form] "Int literals are not allowed in this context in a parameter annotation"
    l: 5 & 3,
    # error: [invalid-type-form] "Int literals are not allowed in this context in a parameter annotation"
    m: ~3,
):
    reveal_type(a)  # revealed: Unknown
    reveal_type(b)  # revealed: Unknown
    reveal_type(c)  # revealed: Unknown
    reveal_type(d)  # revealed: Unknown
    reveal_type(e)  # revealed: Unknown
    reveal_type(f)  # revealed: Unknown
    reveal_type(g)  # revealed: Unknown
    reveal_type(h)  # revealed: Unknown
    reveal_type(i)  # revealed: Unknown
    reveal_type(j)  # revealed: Unknown
    reveal_type(k)  # revealed: Unknown
    reveal_type(l)  # revealed: Unknown
    reveal_type(m)  # revealed: Unknown
```

## Error recovery upon encountering invalid AST nodes

Upon encountering an invalid-in-type-expression AST node, we try to avoid cascading diagnostics. For
example, in this snippet, we only report the the outer list literal is invalid, and ignore the fact
that there is also an invalid list literal inside the outer list literal node:

```py
# error: [invalid-type-form]
x: [[int]]
```

However, runtime errors inside invalid AST nodes are still reported -- these errors are more serious
than just "typing spec pedantry":

```py
# error: [invalid-type-form] "List literals are not allowed in this context in a type expression"
# error: [unresolved-reference] "Name `foo` used when not defined"
x: [[foo]]
```

But we avoid false-positive diagnostics regarding unresolved references inside string annotations if
we detect that the string annotation is an invalid type form. These diagnostics would just add
noise, since stringized annotations are never executed at runtime. The following snippet causes us
to emit `invalid-type-form`, but we ignore that `foo` is an "unresolved reference" inside the string
annotation:

```py
# error: [invalid-type-form] "List literals are not allowed in this context in a type expression"
x: "[[foo]]"
```

## Subscript of a name bound to `None`

ty accepts a parameter of type `None` as a bare annotation. In `n[int]`, we diagnose the subscript
because `None` takes no type arguments.

```py
def _(n: None):
    x: n  # ok
    y: n[int]  # error: [invalid-type-form] "Invalid subscript of object of type `None`"
```

## Invalid subscript operands in string annotations

Invalid subscript operands in string annotations must not be evaluated. In particular, lambda
defaults and functional `TypedDict` arguments should not produce cascading unresolved-reference
diagnostics, and assignment expressions should not cause a panic.

`runtime.py`:

```py
from typing_extensions import TypedDict

# error: [invalid-type-form] "Only simple names and dotted names can be subscripted in type expressions"
a: "(lambda value=missing: None)[int]"
# error: [invalid-type-form] "Only simple names and dotted names can be subscripted in type expressions"
b: "(lambda value=(name := int): None)[int]"
# error: [invalid-type-form] "Only simple names and dotted names can be subscripted in type expressions"
c: "TypedDict('T', {}, extra_items=missing)[int]"
```

The same error-recovery behavior applies to annotations in stub files:

`stub.pyi`:

```pyi
from typing_extensions import TypedDict

# error: [invalid-type-form] "Only simple names and dotted names can be subscripted in type expressions"
a: "(lambda value=missing: None)[int]"
# error: [invalid-type-form] "Only simple names and dotted names can be subscripted in type expressions"
b: "(lambda value=(name := int): None)[int]"
# error: [invalid-type-form] "Only simple names and dotted names can be subscripted in type expressions"
c: "TypedDict('T', {}, extra_items=missing)[int]"
```

## Invalid subscript arguments in string annotations

Even when a subscript's operand is a valid name, it might not be a generic type. We reject such
specializations without evaluating their arguments in string annotations. Unsupported `type[...]`
arguments are checked as type expressions while retaining their existing fallback type.

`runtime.py`:

```py
from typing import Any, Tuple

# error: [invalid-type-form] "Non-generic class `int` cannot be specialized"
a: "int[(name := missing)]"
# error: [invalid-type-form] "Non-generic class `int` cannot be specialized"
b: "type[int[(name := missing)]]"
# error: [invalid-type-form] "Named expressions are not allowed"
c: "type[(name := missing)]"
# error: [invalid-type-form] "Named expressions are not allowed"
d: "type[Any[(name := missing)]]"
# error: [invalid-type-form] "`lambda` expressions are not allowed"
e: "type[Tuple[lambda default=(name := missing): None]]"
# error: [invalid-type-form] "`lambda` expressions are not allowed"
f: "type[lambda default=(name := missing): None]"
```

Stub files use the same error recovery.

`stub.pyi`:

```pyi
from typing import Any, Tuple

# error: [invalid-type-form] "Non-generic class `int` cannot be specialized"
a: "int[(name := missing)]"
# error: [invalid-type-form] "Non-generic class `int` cannot be specialized"
b: "type[int[(name := missing)]]"
# error: [invalid-type-form] "Named expressions are not allowed"
c: "type[(name := missing)]"
# error: [invalid-type-form] "Named expressions are not allowed"
d: "type[Any[(name := missing)]]"
# error: [invalid-type-form] "`lambda` expressions are not allowed"
e: "type[Tuple[lambda default=(name := missing): None]]"
# error: [invalid-type-form] "`lambda` expressions are not allowed"
f: "type[lambda default=(name := missing): None]"
```

## Invalid subscript arguments in evaluated annotations

For annotations that are evaluated, we report invalid type arguments and errors encountered while
evaluating them.

```toml
[environment]
python-version = "3.13"
```

```py
# error: [invalid-type-form] "Non-generic class `int` cannot be specialized"
# error: [unresolved-reference] "Name `missing` used when not defined"
a: int[(name := missing)]

# error: [invalid-type-form] "Named expressions are not allowed"
# error: [unresolved-reference] "Name `other_missing` used when not defined"
b: type[(other := other_missing)]

# error: [invalid-type-form] "Function calls are not allowed"
# error: [unresolved-reference] "Name `missing_call` used when not defined"
c: type[missing_call()]
```

## Multiple starred expressions in a `tuple` specialization

```toml
[environment]
python-version = "3.11"
```

```py
from typing import TypeVarTuple, Unpack

Ts = TypeVarTuple("Ts")

def f(
    # snapshot: invalid-type-form
    x: tuple[*tuple[int, ...], *tuple[str, ...]],
    # snapshot: invalid-type-form
    x2: tuple[Unpack[tuple[int, ...]], Unpack[tuple[str, ...]]],
    y: tuple[*tuple[int, ...], str, int, *tuple[str, ...]],  # snapshot: invalid-type-form
    y2: tuple[Unpack[tuple[int, ...]], str, int, Unpack[tuple[str, ...]]],  # snapshot: invalid-type-form
    # Multiple unpacked elements are fine, as long as the unpacked elements are not variadic:
    z: tuple[*tuple[int, ...], *tuple[str]],
    z2: tuple[Unpack[tuple[int, ...]], Unpack[tuple[str]]],
):
    reveal_type(x)  # revealed: tuple[int | str, ...]
    reveal_type(x2)  # revealed: tuple[int | str, ...]
    reveal_type(y)  # revealed: tuple[str | int, ...]
    reveal_type(y2)  # revealed: tuple[str | int, ...]
    reveal_type(z)  # revealed: tuple[*tuple[int, ...], str]
    reveal_type(z2)  # revealed: tuple[*tuple[int, ...], str]
```

```snapshot
error[invalid-type-form]: Multiple unpacked variadic tuples are not allowed in a `tuple` specialization
 --> src/mdtest_snippet.py:7:8
  |
7 |     x: tuple[*tuple[int, ...], *tuple[str, ...]],
  |        ^^^^^^----------------^^----------------^
  |              |                 |
  |              |                 Later unpacked variadic tuple
  |              First unpacked variadic tuple


error[invalid-type-form]: Multiple unpacked variadic tuples are not allowed in a `tuple` specialization
 --> src/mdtest_snippet.py:9:9
  |
9 |     x2: tuple[Unpack[tuple[int, ...]], Unpack[tuple[str, ...]]],
  |         ^^^^^^-----------------------^^-----------------------^
  |               |                        |
  |               |                        Later unpacked variadic tuple
  |               First unpacked variadic tuple


error[invalid-type-form]: Multiple unpacked variadic tuples are not allowed in a `tuple` specialization
  --> src/mdtest_snippet.py:10:8
   |
10 |     y: tuple[*tuple[int, ...], str, int, *tuple[str, ...]],  # snapshot: invalid-type-form
   |        ^^^^^^----------------^^^^^^^^^^^^----------------^
   |              |                           |
   |              |                           Later unpacked variadic tuple
   |              First unpacked variadic tuple


error[invalid-type-form]: Multiple unpacked variadic tuples are not allowed in a `tuple` specialization
  --> src/mdtest_snippet.py:11:9
   |
11 |     y2: tuple[Unpack[tuple[int, ...]], str, int, Unpack[tuple[str, ...]]],  # snapshot: invalid-type-form
   |         ^^^^^^-----------------------^^^^^^^^^^^^-----------------------^
   |               |                                  |
   |               |                                  Later unpacked variadic tuple
   |               First unpacked variadic tuple
```

```py
T1 = tuple[int, *Ts, str, *Ts]  # snapshot: invalid-type-form

def func3(t: tuple[*Ts]):
    t5: tuple[*tuple[str], *Ts]  # OK
    t6: tuple[*tuple[str, ...], *Ts]  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Multiple unpacked variadic tuples are not allowed in a `tuple` specialization
  --> src/mdtest_snippet.py:22:6
   |
22 | T1 = tuple[int, *Ts, str, *Ts]  # snapshot: invalid-type-form
   |      ^^^^^^^^^^^---^^^^^^^---^
   |                 |         |
   |                 |         Later unpacked variadic tuple
   |                 First unpacked variadic tuple


error[invalid-type-form]: Multiple unpacked variadic tuples are not allowed in a `tuple` specialization
  --> src/mdtest_snippet.py:26:9
   |
26 |     t6: tuple[*tuple[str, ...], *Ts]  # snapshot: invalid-type-form
   |         ^^^^^^----------------^^---^
   |               |                 |
   |               |                 Later unpacked variadic tuple
   |               First unpacked variadic tuple
```

## Ellipses in the wrong place in a `tuple` specialization

An ellipsis is only valid after a single, non-unpacked element type. Each misplaced ellipsis is
reported at its own location.

```toml
[environment]
python-version = "3.11"
```

```py
from typing import TypeVarTuple, Unpack

Ts = TypeVarTuple("Ts")

t1: tuple[int, ...]
# error: [invalid-type-form] "Invalid `tuple` specialization: `...` can only be used as the second element in a two-element `tuple` specialization"
t2: tuple[int, int, ...]
# error: [invalid-type-form] "Invalid `tuple` specialization: `...` can only be used as the second element in a two-element `tuple` specialization"
t3: tuple[...]
# error: [invalid-type-form] "Invalid `tuple` specialization: `...` can only be used as the second element in a two-element `tuple` specialization"
t4: tuple[..., int]
# error: [invalid-type-form] "Invalid `tuple` specialization: `...` can only be used as the second element in a two-element `tuple` specialization"
t5: tuple[int, ..., int]
# error: [invalid-type-form] "Invalid `tuple` specialization: `...` cannot be used after an unpacked element"
t6: tuple[*tuple[str], ...]
# error: [invalid-type-form] "Invalid `tuple` specialization: `...` cannot be used after an unpacked element"
t7: tuple[*tuple[str, ...], ...]

def invalid_typevartuple_ellipsis(
    # error: [invalid-type-form] "Invalid `tuple` specialization: `...` cannot be used after an unpacked element"
    starred: tuple[*Ts, ...],
    # error: [invalid-type-form] "Invalid `tuple` specialization: `...` cannot be used after an unpacked element"
    unpacked: tuple[Unpack[Ts], ...],
) -> None: ...
```

Multiple misplaced ellipses in an alias produce separate diagnostics, each highlighting only the
offending ellipsis:

```py
# snapshot: invalid-type-form
# snapshot: invalid-type-form
X = tuple[int, ..., ...]
y: X
```

```snapshot
error[invalid-type-form]: Invalid `tuple` specialization
  --> src/mdtest_snippet.py:27:16
   |
27 | X = tuple[int, ..., ...]
   |                ^^^ `...` can only be used as the second element in a two-element `tuple` specialization


error[invalid-type-form]: Invalid `tuple` specialization
  --> src/mdtest_snippet.py:27:21
   |
27 | X = tuple[int, ..., ...]
   |                     ^^^ `...` can only be used as the second element in a two-element `tuple` specialization
```

## Invalid AST nodes in string annotations

Invalid AST nodes should also be rejected when they appear in string annotations:

```py
def bar() -> None:
    return None

async def baz(): ...
async def outer_async():  # avoid unrelated syntax errors on `yield` and `await`
    def _(
        a: "1",  # error: [invalid-type-form] "Int literals are not allowed in this context in a parameter annotation"
        b: "2.3",  # error: [invalid-type-form] "Float literals are not allowed in parameter annotations"
        c: "4j",  # error: [invalid-type-form] "Complex literals are not allowed in parameter annotations"
        d: "True",  # error: [invalid-type-form] "Boolean literals are not allowed in this context in a parameter annotation"
        e: "1 and 2",  # error: [invalid-type-form] "Boolean operations are not allowed in parameter annotations"
        f: "1 or 2",  # error: [invalid-type-form] "Boolean operations are not allowed in parameter annotations"
        g: "(foo := 1)",  # error: [invalid-type-form] "Named expressions are not allowed in parameter annotations"
        h: "not 1",  # error: [invalid-type-form] "Unary operations are not allowed in parameter annotations"
        i: "lambda: 1",  # error: [invalid-type-form] "`lambda` expressions are not allowed in parameter annotations"
        j: "1 if True else 2",  # error: [invalid-type-form] "`if` expressions are not allowed in parameter annotations"
        k: "await baz()",  # error: [invalid-type-form] "`await` expressions are not allowed in parameter annotations"
        l: "(yield 1)",  # error: [invalid-type-form] "`yield` expressions are not allowed in parameter annotations"
        m: "1 < 2",  # error: [invalid-type-form] "Comparison expressions are not allowed in parameter annotations"
        n: "bar()",  # error: [invalid-type-form] "Function calls are not allowed in parameter annotations"
        # error: [invalid-type-form] "Only simple names and dotted names can be subscripted in parameter annotations"
        o: "[1, 2, 3][1:2]",
        # error: [invalid-type-form] "Only simple names, dotted names and subscripts can be used in parameter annotations"
        p: list[int].append,
        # error: [invalid-type-form] "Only simple names, dotted names and subscripts can be used in parameter annotations"
        q: list[list[int].append],
    ):
        reveal_type(a)  # revealed: Unknown
        reveal_type(b)  # revealed: Unknown
        reveal_type(c)  # revealed: Unknown
        reveal_type(d)  # revealed: Unknown
        reveal_type(e)  # revealed: Unknown
        reveal_type(f)  # revealed: Unknown
        reveal_type(g)  # revealed: Unknown
        reveal_type(h)  # revealed: Unknown
        reveal_type(i)  # revealed: Unknown
        reveal_type(j)  # revealed: Unknown
        reveal_type(k)  # revealed: Unknown
        reveal_type(l)  # revealed: Unknown
        reveal_type(m)  # revealed: Unknown
        reveal_type(n)  # revealed: Unknown
        reveal_type(o)  # revealed: Unknown
        reveal_type(p)  # revealed: Unknown
        reveal_type(q)  # revealed: list[Unknown]
```

## Invalid Collection based AST nodes

```toml
[environment]
python-version = "3.12"
```

```py
def _(
    a: {1: 2},  # error: [invalid-type-form] "Dict literals are not allowed in parameter annotations"
    b: {1, 2},  # error: [invalid-type-form] "Set literals are not allowed in parameter annotations"
    c: {k: v for k, v in [(1, 2)]},  # error: [invalid-type-form] "Dict comprehensions are not allowed in parameter annotations"
    d: [k for k in [1, 2]],  # error: [invalid-type-form] "List comprehensions are not allowed in parameter annotations"
    e: {k for k in [1, 2]},  # error: [invalid-type-form] "Set comprehensions are not allowed in parameter annotations"
    f: (k for k in [1, 2]),  # error: [invalid-type-form] "Generator expressions are not allowed in parameter annotations"
    # error: [invalid-type-form] "List literals are not allowed in this context in a parameter annotation"
    g: [int, str],
    # error: [invalid-type-form] "Tuple literals are not allowed in this context in a parameter annotation: Did you mean `tuple[int, str]`?"
    h: (int, str),
    i: (),  # error: [invalid-type-form] "Tuple literals are not allowed in this context in a parameter annotation: Did you mean `tuple[()]`?"
):
    reveal_type(a)  # revealed: Unknown
    reveal_type(b)  # revealed: Unknown
    reveal_type(c)  # revealed: Unknown
    reveal_type(d)  # revealed: Unknown
    reveal_type(e)  # revealed: Unknown
    reveal_type(f)  # revealed: Unknown
    reveal_type(g)  # revealed: Unknown
    reveal_type(h)  # revealed: Unknown
    reveal_type(i)  # revealed: Unknown

# error: [invalid-type-form] "List literals are not allowed in this context in a type expression: Did you mean `list[int]`?"
class name_0[name_2: [int]]:
    pass

# error: [invalid-type-form] "List literals are not allowed in this context in a type expression"
class name_4[name_1: [{}]]:
    pass
```

## Diagnostics for common errors

### Module-literal used when you meant to use a class from that module

It's pretty common in Python to accidentally use a module-literal type in a type expression when you
*meant* to use a class by the same name that comes from that module. We emit a nice subdiagnostic
for this case:

`foo.py`:

```py
import datetime

def f(x: datetime): ...  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Module `datetime` is not valid in a parameter annotation
 --> src/foo.py:3:10
  |
3 | def f(x: datetime): ...  # snapshot: invalid-type-form
  |          ^^^^^^^^ Did you mean to use the module's member `datetime.datetime`?
help: Replace with `datetime.datetime`
  |
2 |
  - def f(x: datetime): ...  # snapshot: invalid-type-form
3 + def f(x: datetime.datetime): ...  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior
```

When a module name is subscripted, we still mention the class but don't offer a fix. Even a generic
class might not accept the supplied type arguments. Here, `datetime.datetime` takes no type
arguments and `array.array` takes only one.

`subscripted.py`:

```py
import array
import datetime

x: datetime[int]  # snapshot: invalid-type-form
y: array[int, str]  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Module `datetime` is not valid in a type expression
 --> src/subscripted.py:4:4
  |
4 | x: datetime[int]  # snapshot: invalid-type-form
  |    ^^^^^^^^
info: `datetime.datetime` is valid as a type, but may not be valid in this location


error[invalid-type-form]: Module `array` is not valid in a type expression
 --> src/subscripted.py:5:4
  |
5 | y: array[int, str]  # snapshot: invalid-type-form
  |    ^^^^^
info: `array.array` is valid as a type, but may not be valid in this location
```

We also suggest the class when the user annotates with a submodule imported using `from`.

`PIL/Image.py`:

```py
class Image: ...
```

`bar.py`:

```py
from PIL import Image

def g(x: Image): ...  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Module `PIL.Image` is not valid in a parameter annotation
 --> src/bar.py:3:10
  |
3 | def g(x: Image): ...  # snapshot: invalid-type-form
  |          ^^^^^ Did you mean to use the module's member `Image.Image`?
help: Replace with `Image.Image`
  |
2 |
  - def g(x: Image): ...  # snapshot: invalid-type-form
3 + def g(x: Image.Image): ...  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior
```

If `Image` could refer to either the module or the class, we still mention `Image.Image`. Appending
`.Image` would break the annotation when the class is imported, so we don't offer a fix.

`conditional.py`:

```py
def _(use_module: bool):
    if use_module:
        from PIL import Image
    else:
        from PIL.Image import Image

    x: Image  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Module `PIL.Image` is not valid in a type expression
 --> src/conditional.py:7:8
  |
7 |     x: Image  # snapshot: invalid-type-form
  |        ^^^^^ Has type `<module 'PIL.Image'> | <class 'Image'>`
help: `PIL.Image.Image` is available and valid as a type
```

### Collection literals used as type expressions

Collection literals are not valid type expressions. When the intended collection type is clear, we
suggest a subscripted builtin and offer an unsafe fix when that builtin is available.

#### List literals

A list literal with one element suggests a `list` annotation. We offer a fix in both parameter and
return annotations.

```py
def _(
    x: [int],  # snapshot: invalid-type-form
) -> [int]:  # snapshot: invalid-type-form
    return x
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:2:8
  |
2 |     x: [int],  # snapshot: invalid-type-form
  |        ^^^^^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `list[...]`
  |
1 | def _(
  -     x: [int],  # snapshot: invalid-type-form
2 +     x: list[int],  # snapshot: invalid-type-form
3 | ) -> [int]:  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: List literals are not allowed in this context in a return type annotation
 --> src/mdtest_snippet.py:3:6
  |
3 | ) -> [int]:  # snapshot: invalid-type-form
  |      ^^^^^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `list[...]`
  |
2 |     x: [int],  # snapshot: invalid-type-form
  - ) -> [int]:  # snapshot: invalid-type-form
3 + ) -> list[int]:  # snapshot: invalid-type-form
4 |     return x
  |
note: This is an unsafe fix and may change runtime behavior
```

A list literal with several elements is ambiguous, so we do not suggest a replacement.

```py
def _(
    x: [int, str],  # snapshot: invalid-type-form
) -> [int, str]:  # snapshot: invalid-type-form
    return x
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:6:8
  |
6 |     x: [int, str],  # snapshot: invalid-type-form
  |        ^^^^^^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: List literals are not allowed in this context in a return type annotation
 --> src/mdtest_snippet.py:7:6
  |
7 | ) -> [int, str]:  # snapshot: invalid-type-form
  |      ^^^^^^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Tuple literals

An empty tuple literal suggests `tuple[()]`, the type of an empty tuple.

```py
def _(
    x: (),  # snapshot: invalid-type-form
) -> ():  # snapshot: invalid-type-form
    return x
```

```snapshot
error[invalid-type-form]: Tuple literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:2:8
  |
2 |     x: (),  # snapshot: invalid-type-form
  |        ^^ Did you mean `tuple[()]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
1 | def _(
  -     x: (),  # snapshot: invalid-type-form
2 +     x: tuple[()],  # snapshot: invalid-type-form
3 | ) -> ():  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Tuple literals are not allowed in this context in a return type annotation
 --> src/mdtest_snippet.py:3:6
  |
3 | ) -> ():  # snapshot: invalid-type-form
  |      ^^ Did you mean `tuple[()]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
2 |     x: (),  # snapshot: invalid-type-form
  - ) -> ():  # snapshot: invalid-type-form
3 + ) -> tuple[()]:  # snapshot: invalid-type-form
4 |     return x
  |
note: This is an unsafe fix and may change runtime behavior
```

A tuple literal with one element suggests a fixed-length tuple with one element.

```py
def _(
    x: (int,),  # snapshot: invalid-type-form
) -> (int,):  # snapshot: invalid-type-form
    return x
```

```snapshot
error[invalid-type-form]: Tuple literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:6:8
  |
6 |     x: (int,),  # snapshot: invalid-type-form
  |        ^^^^^^ Did you mean `tuple[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
5 | def _(
  -     x: (int,),  # snapshot: invalid-type-form
6 +     x: tuple[int],  # snapshot: invalid-type-form
7 | ) -> (int,):  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Tuple literals are not allowed in this context in a return type annotation
 --> src/mdtest_snippet.py:7:6
  |
7 | ) -> (int,):  # snapshot: invalid-type-form
  |      ^^^^^^ Did you mean `tuple[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
6 |     x: (int,),  # snapshot: invalid-type-form
  - ) -> (int,):  # snapshot: invalid-type-form
7 + ) -> tuple[int]:  # snapshot: invalid-type-form
8 |     return x
  |
note: This is an unsafe fix and may change runtime behavior
```

A tuple literal with several elements suggests a fixed-length tuple with the corresponding element
types.

```py
def _(
    x: (int, str),  # snapshot: invalid-type-form
) -> (int, str):  # snapshot: invalid-type-form
    return x
```

```snapshot
error[invalid-type-form]: Tuple literals are not allowed in this context in a parameter annotation
  --> src/mdtest_snippet.py:10:8
   |
10 |     x: (int, str),  # snapshot: invalid-type-form
   |        ^^^^^^^^^^ Did you mean `tuple[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
   |
9  | def _(
   -     x: (int, str),  # snapshot: invalid-type-form
10 +     x: tuple[int, str],  # snapshot: invalid-type-form
11 | ) -> (int, str):  # snapshot: invalid-type-form
   |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Tuple literals are not allowed in this context in a return type annotation
  --> src/mdtest_snippet.py:11:6
   |
11 | ) -> (int, str):  # snapshot: invalid-type-form
   |      ^^^^^^^^^^ Did you mean `tuple[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
   |
10 |     x: (int, str),  # snapshot: invalid-type-form
   - ) -> (int, str):  # snapshot: invalid-type-form
11 + ) -> tuple[int, str]:  # snapshot: invalid-type-form
12 |     return x
   |
note: This is an unsafe fix and may change runtime behavior
```

#### Dict and set literals

A dictionary literal with one entry suggests `dict[Key, Value]`, and a set literal with one element
suggests `set[Element]`.

```py
def _(
    x: {int: str},  # snapshot: invalid-type-form
    y: {str},  # snapshot: invalid-type-form
): ...
```

```snapshot
error[invalid-type-form]: Dict literals are not allowed in parameter annotations
 --> src/mdtest_snippet.py:2:8
  |
2 |     x: {int: str},  # snapshot: invalid-type-form
  |        ^^^^^^^^^^ Did you mean `dict[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `dict[...]`
  |
1 | def _(
  -     x: {int: str},  # snapshot: invalid-type-form
2 +     x: dict[int, str],  # snapshot: invalid-type-form
3 |     y: {str},  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Set literals are not allowed in parameter annotations
 --> src/mdtest_snippet.py:3:8
  |
3 |     y: {str},  # snapshot: invalid-type-form
  |        ^^^^^ Did you mean `set[str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `set[...]`
  |
2 |     x: {int: str},  # snapshot: invalid-type-form
  -     y: {str},  # snapshot: invalid-type-form
3 +     y: set[str],  # snapshot: invalid-type-form
4 | ): ...
  |
note: This is an unsafe fix and may change runtime behavior
```

#### Parenthesized collection elements

Rewriting a tuple literal preserves parentheses around its first and last elements, including nested
parentheses and parentheses around the entire tuple.

```py
# fmt: off
first: ((int), str)  # snapshot: invalid-type-form
last: (int, (str))  # snapshot: invalid-type-form
single: (((int)),)  # snapshot: invalid-type-form
outer: (((int), (str)))  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:2:8
  |
2 | first: ((int), str)  # snapshot: invalid-type-form
  |        ^^^^^^^^^^^^ Did you mean `tuple[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
1 | # fmt: off
  - first: ((int), str)  # snapshot: invalid-type-form
2 + first: tuple[(int), str]  # snapshot: invalid-type-form
3 | last: (int, (str))  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:3:7
  |
3 | last: (int, (str))  # snapshot: invalid-type-form
  |       ^^^^^^^^^^^^ Did you mean `tuple[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
2 | first: ((int), str)  # snapshot: invalid-type-form
  - last: (int, (str))  # snapshot: invalid-type-form
3 + last: tuple[int, (str)]  # snapshot: invalid-type-form
4 | single: (((int)),)  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:4:9
  |
4 | single: (((int)),)  # snapshot: invalid-type-form
  |         ^^^^^^^^^^ Did you mean `tuple[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
3 | last: (int, (str))  # snapshot: invalid-type-form
  - single: (((int)),)  # snapshot: invalid-type-form
4 + single: tuple[((int))]  # snapshot: invalid-type-form
5 | outer: (((int), (str)))  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:5:9
  |
5 | outer: (((int), (str)))  # snapshot: invalid-type-form
  |         ^^^^^^^^^^^^^^ Did you mean `tuple[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `tuple[...]`
  |
4 | single: (((int)),)  # snapshot: invalid-type-form
  - outer: (((int), (str)))  # snapshot: invalid-type-form
5 + outer: (tuple[(int), (str)])  # snapshot: invalid-type-form
6 | # fmt: off
  |
note: This is an unsafe fix and may change runtime behavior
```

Dictionary keys and values, set elements, and list elements also retain their parentheses.

```py
# fmt: off
key: {(int): str}  # snapshot: invalid-type-form
value: {int: ((str)),}  # snapshot: invalid-type-form
items: {((int)),}  # snapshot: invalid-type-form
values: [((int))]  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Dict literals are not allowed in type expressions
 --> src/mdtest_snippet.py:7:6
  |
7 | key: {(int): str}  # snapshot: invalid-type-form
  |      ^^^^^^^^^^^^ Did you mean `dict[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `dict[...]`
  |
6 | # fmt: off
  - key: {(int): str}  # snapshot: invalid-type-form
7 + key: dict[(int), str]  # snapshot: invalid-type-form
8 | value: {int: ((str)),}  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Dict literals are not allowed in type expressions
 --> src/mdtest_snippet.py:8:8
  |
8 | value: {int: ((str)),}  # snapshot: invalid-type-form
  |        ^^^^^^^^^^^^^^^ Did you mean `dict[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `dict[...]`
  |
7 | key: {(int): str}  # snapshot: invalid-type-form
  - value: {int: ((str)),}  # snapshot: invalid-type-form
8 + value: dict[int, ((str))]  # snapshot: invalid-type-form
9 | items: {((int)),}  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/mdtest_snippet.py:9:8
  |
9 | items: {((int)),}  # snapshot: invalid-type-form
  |        ^^^^^^^^^^ Did you mean `set[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `set[...]`
   |
8  | value: {int: ((str)),}  # snapshot: invalid-type-form
   - items: {((int)),}  # snapshot: invalid-type-form
9  + items: set[((int))]  # snapshot: invalid-type-form
10 | values: [((int))]  # snapshot: invalid-type-form
   |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: List literals are not allowed in this context in a type expression
  --> src/mdtest_snippet.py:10:9
   |
10 | values: [((int))]  # snapshot: invalid-type-form
   |         ^^^^^^^^^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `list[...]`
   |
9  | items: {((int)),}  # snapshot: invalid-type-form
   - values: [((int))]  # snapshot: invalid-type-form
10 + values: list[((int))]  # snapshot: invalid-type-form
   |
note: This is an unsafe fix and may change runtime behavior
```

#### Required parentheses in collection elements

Some expressions require parentheses inside a subscript. Although `yield` expressions are not valid
type expressions, the fix preserves their parentheses to avoid introducing a syntax error.

```py
def generator():
    yielded_key: {(yield int): str}  # snapshot: invalid-type-form
    yielded_value: {int: (yield str)}  # snapshot: invalid-type-form
    yielded_element: {(yield int)}  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Dict literals are not allowed in type expressions
 --> src/mdtest_snippet.py:2:18
  |
2 |     yielded_key: {(yield int): str}  # snapshot: invalid-type-form
  |                  ^^^^^^^^^^^^^^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `dict[...]`
  |
1 | def generator():
  -     yielded_key: {(yield int): str}  # snapshot: invalid-type-form
2 +     yielded_key: dict[(yield int), str]  # snapshot: invalid-type-form
3 |     yielded_value: {int: (yield str)}  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Dict literals are not allowed in type expressions
 --> src/mdtest_snippet.py:3:20
  |
3 |     yielded_value: {int: (yield str)}  # snapshot: invalid-type-form
  |                    ^^^^^^^^^^^^^^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `dict[...]`
  |
2 |     yielded_key: {(yield int): str}  # snapshot: invalid-type-form
  -     yielded_value: {int: (yield str)}  # snapshot: invalid-type-form
3 +     yielded_value: dict[int, (yield str)]  # snapshot: invalid-type-form
4 |     yielded_element: {(yield int)}  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/mdtest_snippet.py:4:22
  |
4 |     yielded_element: {(yield int)}  # snapshot: invalid-type-form
  |                      ^^^^^^^^^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `set[...]`
  |
3 |     yielded_value: {int: (yield str)}  # snapshot: invalid-type-form
  -     yielded_element: {(yield int)}  # snapshot: invalid-type-form
4 +     yielded_element: set[(yield int)]  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior
```

#### Collection literal fixes require Python 3.9 or later

Builtin collection types cannot be subscripted on Python 3.8, so their literals do not receive fixes
that would introduce unsupported subscripts.

```toml
[environment]
python-version = "3.8"
```

```py
as_list: [int]  # snapshot: invalid-type-form
as_tuple: (int,)  # snapshot: invalid-type-form
as_dict: {str: int}  # snapshot: invalid-type-form
as_set: {int}  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:1:10
  |
1 | as_list: [int]  # snapshot: invalid-type-form
  |          ^^^^^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:2:11
  |
2 | as_tuple: (int,)  # snapshot: invalid-type-form
  |           ^^^^^^ Did you mean `tuple[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Dict literals are not allowed in type expressions
 --> src/mdtest_snippet.py:3:10
  |
3 | as_dict: {str: int}  # snapshot: invalid-type-form
  |          ^^^^^^^^^^ Did you mean `dict[str, int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/mdtest_snippet.py:4:9
  |
4 | as_set: {int}  # snapshot: invalid-type-form
  |         ^^^^^ Did you mean `set[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Collection literal fixes are omitted for starred elements

Starred subscripts are unavailable before Python 3.11, so starred collection elements cannot be
rewritten into subscripts when targeting Python 3.10.

```toml
[environment]
python-version = "3.10"
```

```py
types = (int, str)

as_list: [*types]  # snapshot: invalid-type-form
as_tuple: (*types,)  # snapshot: invalid-type-form
as_set: {*types}  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:3:10
  |
3 | as_list: [*types]  # snapshot: invalid-type-form
  |          ^^^^^^^^ Did you mean `list[tuple[Unknown, ...]]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:4:11
  |
4 | as_tuple: (*types,)  # snapshot: invalid-type-form
  |           ^^^^^^^^^ Did you mean `tuple[tuple[Unknown, ...]]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/mdtest_snippet.py:5:9
  |
5 | as_set: {*types}  # snapshot: invalid-type-form
  |         ^^^^^^^^ Did you mean `set[tuple[Unknown, ...]]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Collection literal fixes are omitted for multiline annotations

Multiline collection literals can contain comments that would be removed by replacing their
delimiters, so we do not offer an autofix.

`list.py`:

```py
values: [  # snapshot: invalid-type-form
    # The element must not be discarded.
    int,
]
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a type expression
 --> src/list.py:1:9
  |
1 |   values: [  # snapshot: invalid-type-form
  |  _________^
2 | |     # The element must not be discarded.
3 | |     int,
4 | | ]
  | |_^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

The same restriction applies to tuple literals.

`tuple.py`:

```py
value: (  # snapshot: invalid-type-form
    # The first type remains documented.
    int,
    str,  # The final type remains documented.
)
```

```snapshot
error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/tuple.py:1:8
  |
1 |   value: (  # snapshot: invalid-type-form
  |  ________^
2 | |     # The first type remains documented.
3 | |     int,
4 | |     str,  # The final type remains documented.
5 | | )
  | |_^ Did you mean `tuple[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

A dictionary literal may have comments around its key, colon, value, or trailing comma.

`dict.py`:

```py
mapping: {  # snapshot: invalid-type-form
    # The key remains documented.
    str:  # The separator remains documented.
    # The value remains documented.
    int,  # The trailing comma remains documented.
}
```

```snapshot
error[invalid-type-form]: Dict literals are not allowed in type expressions
 --> src/dict.py:1:10
  |
1 |   mapping: {  # snapshot: invalid-type-form
  |  __________^
2 | |     # The key remains documented.
3 | |     str:  # The separator remains documented.
4 | |     # The value remains documented.
5 | |     int,  # The trailing comma remains documented.
6 | | }
  | |_^ Did you mean `dict[str, int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

Set literals can likewise contain comments around their element.

`set.py`:

```py
items: {  # snapshot: invalid-type-form
    # The element remains documented.
    int,  # The trailing comma remains documented.
}
```

```snapshot
error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/set.py:1:8
  |
1 |   items: {  # snapshot: invalid-type-form
  |  ________^
2 | |     # The element remains documented.
3 | |     int,  # The trailing comma remains documented.
4 | | }
  | |_^ Did you mean `set[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Class attributes do not shadow collection builtins in method bodies

A class attribute named `set` is not visible when resolving names in a method body, so it does not
prevent an annotation from being rewritten with the builtin `set`.

```py
class Container:
    set = 42

    def check(self):
        value: {int}  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/mdtest_snippet.py:5:16
  |
5 |         value: {int}  # snapshot: invalid-type-form
  |                ^^^^^ Did you mean `set[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `set[...]`
  |
4 |     def check(self):
  -         value: {int}  # snapshot: invalid-type-form
5 +         value: set[int]  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior
```

#### Class attributes in nested annotation scopes

A generic type alias can access attributes of its enclosing class through its type-parameter scope.
A class attribute named `list` therefore shadows the builtin in the alias's value.

```toml
[environment]
python-version = "3.12"
```

```py
class C:
    list = 42

    type Alias[T] = [int]  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a type alias definition
 --> src/mdtest_snippet.py:4:21
  |
4 |     type Alias[T] = [int]  # snapshot: invalid-type-form
  |                     ^^^^^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Collection literal fixes with project-level builtin overrides

A project-level `__builtins__.pyi` can replace `list` while leaving the standard `set` builtin
available. We suppress only the fix that would reference the overridden builtin.

```py
overridden: [int]  # snapshot: invalid-type-form
standard: {int}  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:1:13
  |
1 | overridden: [int]  # snapshot: invalid-type-form
  |             ^^^^^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/mdtest_snippet.py:2:11
  |
2 | standard: {int}  # snapshot: invalid-type-form
  |           ^^^^^ Did you mean `set[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Replace with `set[...]`
  |
1 | overridden: [int]  # snapshot: invalid-type-form
  - standard: {int}  # snapshot: invalid-type-form
2 + standard: set[int]  # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior
```

`__builtins__.pyi`:

```pyi
list: object
```

#### Collection literal fixes are omitted in string annotations

Collection literals parsed from quoted annotations do not have source ranges that can be rewritten
directly, so their diagnostics do not offer collection-literal fixes.

```py
quoted_list: "[int]"  # snapshot: invalid-type-form
quoted_tuple: "(int, str)"  # snapshot: invalid-type-form
quoted_dict: "{int: str}"  # snapshot: invalid-type-form
quoted_set: "{int}"  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:1:15
  |
1 | quoted_list: "[int]"  # snapshot: invalid-type-form
  |               ^^^^^ Did you mean `list[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Tuple literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:2:16
  |
2 | quoted_tuple: "(int, str)"  # snapshot: invalid-type-form
  |                ^^^^^^^^^^ Did you mean `tuple[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Dict literals are not allowed in type expressions
 --> src/mdtest_snippet.py:3:15
  |
3 | quoted_dict: "{int: str}"  # snapshot: invalid-type-form
  |               ^^^^^^^^^^ Did you mean `dict[int, str]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Set literals are not allowed in type expressions
 --> src/mdtest_snippet.py:4:14
  |
4 | quoted_set: "{int}"  # snapshot: invalid-type-form
  |              ^^^^^ Did you mean `set[int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Recursive type aliases in collection hints

Collection suggestions preserve the name of a recursive alias, including when it appears in a union.
Quoted annotations receive the same suggestions.

```py
Tree = tuple[int, "Tree | None"]

def consume(
    trees: "[Tree]",  # snapshot: invalid-type-form
    pair: "(Tree, int)",  # snapshot: invalid-type-form
    mapping: "{str: Tree}",  # snapshot: invalid-type-form
    roots: "{Tree | None}",  # snapshot: invalid-type-form
): ...
```

```snapshot
error[invalid-type-form]: List literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:4:13
  |
4 |     trees: "[Tree]",  # snapshot: invalid-type-form
  |             ^^^^^^ Did you mean `list[Tree]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Tuple literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:5:12
  |
5 |     pair: "(Tree, int)",  # snapshot: invalid-type-form
  |            ^^^^^^^^^^^ Did you mean `tuple[Tree, int]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Dict literals are not allowed in parameter annotations
 --> src/mdtest_snippet.py:6:15
  |
6 |     mapping: "{str: Tree}",  # snapshot: invalid-type-form
  |               ^^^^^^^^^^^ Did you mean `dict[str, Tree]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions


error[invalid-type-form]: Set literals are not allowed in parameter annotations
 --> src/mdtest_snippet.py:7:13
  |
7 |     roots: "{Tree | None}",  # snapshot: invalid-type-form
  |             ^^^^^^^^^^^^^ Did you mean `set[Tree | None]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

### A method shadows a builtin type in a parameter annotation

The annotation on `values` can see names defined earlier in the class body, so `dict` refers to the
`Settings.dict` method.

```py
class Settings:
    def dict(self): ...

    # snapshot: invalid-type-form
    def update(self, values: dict): ...

    # snapshot: invalid-type-form
    def update_subscripted(self, values: dict[str, int]): ...
```

```snapshot
error[invalid-type-form]: Function `dict` is not valid in a parameter annotation
 --> src/mdtest_snippet.py:5:30
  |
2 |     def dict(self): ...
  |         ---- Function defined here
3 |
4 |     # snapshot: invalid-type-form
5 |     def update(self, values: dict): ...
  |                              ^^^^ Not valid as a type


error[invalid-type-form]: Function `dict` is not valid in a parameter annotation
 --> src/mdtest_snippet.py:8:42
  |
8 |     def update_subscripted(self, values: dict[str, int]): ...
  |                                          ^^^^ Not valid as a type
  |
 ::: src/mdtest_snippet.py:2:9
  |
2 |     def dict(self): ...
  |         ---- Function defined here
```

### Special-cased diagnostic for `callable` used in a type expression

```py
# snapshot: invalid-type-form
# snapshot: invalid-type-form
def decorator(fn: callable) -> callable:
    return fn
```

```snapshot
error[invalid-type-form]: Function `callable` is not valid in a parameter annotation
 --> src/mdtest_snippet.py:3:19
  |
3 | def decorator(fn: callable) -> callable:
  |                   ^^^^^^^^ Did you mean `collections.abc.Callable`?


error[invalid-type-form]: Function `callable` is not valid in a return type annotation
 --> src/mdtest_snippet.py:3:32
  |
3 | def decorator(fn: callable) -> callable:
  |                                ^^^^^^^^ Did you mean `collections.abc.Callable`?
```

The same special case also leads to improved diagnostics when `callable` is subscripted:

```py
def f(x: callable[[int], str]): ...  # snapshot: invalid-type-form
```

```snapshot
error[invalid-type-form]: Function `callable` is not valid in a parameter annotation
 --> src/mdtest_snippet.py:5:10
  |
5 | def f(x: callable[[int], str]): ...  # snapshot: invalid-type-form
  |          ^^^^^^^^ Did you mean `collections.abc.Callable`?
```

### AST nodes that are only valid inside `Literal`

An annotation such as `x: 42` is invalid. To restrict `x` to the value `42`, a user must write
`x: Literal[42]` instead. The same applies to bytes and boolean literals. We offer an unsafe fix
that wraps these values in `Literal[...]`, importing `Literal` if needed. We also offer this fix for
a string that cannot be parsed as a forward annotation.

```toml
[environment]
python-version = "3.8"
```

#### Literal values

`Literal` can be imported from `typing` starting with Python 3.8.

```py
def bad(
    # snapshot: invalid-type-form
    a: 42,
    # snapshot: invalid-type-form
    b: b"42",
    # snapshot: invalid-type-form
    c: True,
    # snapshot: invalid-syntax-in-forward-annotation
    d: "invalid syntax",
): ...
```

```snapshot
error[invalid-type-form]: Int literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:3:8
  |
3 |     a: 42,
  |        ^^ Did you mean `typing.Literal[42]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 + from typing import Literal
2 | def bad(
3 |     # snapshot: invalid-type-form
  -     a: 42,
4 +     a: Literal[42],
5 |     # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Bytes literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:5:8
  |
5 |     b: b"42",
  |        ^^^^^ Did you mean `typing.Literal[b"42"]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 + from typing import Literal
2 | def bad(
3 |     # snapshot: invalid-type-form
4 |     a: 42,
5 |     # snapshot: invalid-type-form
  -     b: b"42",
6 +     b: Literal[b"42"],
7 |     # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Boolean literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:7:8
  |
7 |     c: True,
  |        ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 + from typing import Literal
2 | def bad(
--------------------------------------------------------------------------------
7 |     # snapshot: invalid-type-form
  -     c: True,
8 +     c: Literal[True],
9 |     # snapshot: invalid-syntax-in-forward-annotation
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/mdtest_snippet.py:9:17
  |
9 |     d: "invalid syntax",
  |         --------^^^^^^
  |                 |
  |                 Unexpected token at the end of an expression
help: Did you mean `typing.Literal["invalid syntax"]`?
help: Wrap in `Literal[...]`
   |
1  + from typing import Literal
2  | def bad(
--------------------------------------------------------------------------------
9  |     # snapshot: invalid-syntax-in-forward-annotation
   -     d: "invalid syntax",
10 +     d: Literal["invalid syntax"],
11 | ): ...
   |
note: This is an unsafe fix and may change runtime behavior
```

#### Preserving literal syntax

The fix preserves numeric spelling, bytes escapes, and string delimiters. It also works inside
forward annotations:

```py
def bad(
    # snapshot: invalid-type-form
    integer: (0x_FF),
    # snapshot: invalid-type-form
    data: b"\x41",
    # snapshot: invalid-type-form
    quoted: "False",
    # snapshot: invalid-syntax-in-forward-annotation
    string: """can't parse this""",
): ...
```

```snapshot
error[invalid-type-form]: Int literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:3:15
  |
3 |     integer: (0x_FF),
  |               ^^^^^ Did you mean `typing.Literal[255]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 + from typing import Literal
2 | def bad(
3 |     # snapshot: invalid-type-form
  -     integer: (0x_FF),
4 +     integer: (Literal[0x_FF]),
5 |     # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Bytes literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:5:11
  |
5 |     data: b"\x41",
  |           ^^^^^^^ Did you mean `typing.Literal[b"A"]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 + from typing import Literal
2 | def bad(
3 |     # snapshot: invalid-type-form
4 |     integer: (0x_FF),
5 |     # snapshot: invalid-type-form
  -     data: b"\x41",
6 +     data: Literal[b"\x41"],
7 |     # snapshot: invalid-type-form
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-type-form]: Boolean literals are not allowed in this context in a parameter annotation
 --> src/mdtest_snippet.py:7:14
  |
7 |     quoted: "False",
  |              ^^^^^ Did you mean `typing.Literal[False]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 + from typing import Literal
2 | def bad(
--------------------------------------------------------------------------------
7 |     # snapshot: invalid-type-form
  -     quoted: "False",
8 +     quoted: "Literal[False]",
9 |     # snapshot: invalid-syntax-in-forward-annotation
  |
note: This is an unsafe fix and may change runtime behavior


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/mdtest_snippet.py:9:19
  |
9 |     string: """can't parse this""",
  |                ---^^^^^^^^^^^^^
  |                   |
  |                   missing closing quote in string literal
help: Did you mean `typing.Literal["can't parse this"]`?
help: Wrap in `Literal[...]`
   |
1  + from typing import Literal
2  | def bad(
--------------------------------------------------------------------------------
9  |     # snapshot: invalid-syntax-in-forward-annotation
   -     string: """can't parse this""",
10 +     string: Literal["""can't parse this"""],
11 | ): ...
   |
note: This is an unsafe fix and may change runtime behavior
```

#### Reusing imports

Existing aliases for `Literal` or its module are reused in the replacement.

`member.py`:

```py
from typing import Literal as L

# snapshot: invalid-type-form
value: True
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/member.py:4:8
  |
4 | value: True
  |        ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
3 | # snapshot: invalid-type-form
  - value: True
4 + value: L[True]
  |
note: This is an unsafe fix and may change runtime behavior
```

`module.py`:

```py
import typing as t

# snapshot: invalid-type-form
value: 42
```

```snapshot
error[invalid-type-form]: Int literals are not allowed in this context in a type expression
 --> src/module.py:4:8
  |
4 | value: 42
  |        ^^ Did you mean `typing.Literal[42]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
3 | # snapshot: invalid-type-form
  - value: 42
4 + value: t.Literal[42]
  |
note: This is an unsafe fix and may change runtime behavior
```

#### Shadowed import names

When `Literal` is shadowed, the fix uses a qualified import:

```py
def qualified(Literal: int):
    # snapshot: invalid-type-form
    value: True
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:3:12
  |
3 |     value: True
  |            ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 + import typing
2 | def qualified(Literal: int):
3 |     # snapshot: invalid-type-form
  -     value: True
4 +     value: typing.Literal[True]
5 | def unavailable(Literal: int, typing: int):
  |
note: This is an unsafe fix and may change runtime behavior
```

If both names are occupied, no fix is offered:

```py
def unavailable(Literal: int, typing: int):
    # snapshot: invalid-type-form
    value: False
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:6:12
  |
6 |     value: False
  |            ^^^^^ Did you mean `typing.Literal[False]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Python 3.7 without dependency metadata

`Literal` is unavailable in `typing` on Python 3.7. The presence of `typing_extensions` stubs in our
vendored typeshed stubs for the stdlib do not, on their own, justify an autofix that would add an
import from `typing_extensions` -- the package may not be available at runtime:

```toml
[environment]
python-version = "3.7"
```

```py
# snapshot: invalid-type-form
value: True
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/mdtest_snippet.py:2:8
  |
2 | value: True
  |        ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Python 3.7 with a declared backport dependency

If `typing_extensions` is declared as a direct dependency, present in `site-packages`, and the
installed version exports a `Literal` symbol, the fix will import `Literal` from `typing_extensions`
on Python 3.7.

```toml
[environment]
python-version = "3.7"
python = "/.venv"

[dependency-metadata]
projects = [{ path = "/src", dependencies = ["extensions"] }]

[dependency-metadata.distributions]
extensions = { name = "typing-extensions" }

[dependency-metadata.module-owners]
typing_extensions = ["extensions"]
```

##### Available runtime export

The installed version of `typing_extensions` provides `Literal`, so the fix can import it:

`/.venv/<path-to-site-packages>/typing_extensions.py`:

```py
Literal = object()
```

`main.py`:

```py
# snapshot: invalid-type-form
value: True
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/main.py:2:8
  |
2 | value: True
  |        ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
  |
1 | # snapshot: invalid-type-form
  - value: True
2 + from typing_extensions import Literal
3 + value: Literal[True]
  |
note: This is an unsafe fix and may change runtime behavior
```

##### Missing runtime export

If the installed version of `typing_extensions` does not expose `Literal`, we don't offer the
autofix even if `Literal` exists in typeshed's stdlib stub for `typing_extensions`:

`/.venv/<path-to-site-packages>/typing_extensions.py`:

```py
```

`main.py`:

```py
# snapshot: invalid-type-form
value: True
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/main.py:2:8
  |
2 | value: True
  |        ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

##### Missing runtime module

`typing_extensions` must be present in `site-packages` as well as declared as a direct dependency
for the autofix to be offered:

`/.venv/<path-to-site-packages>/unrelated.py`:

```py
```

`main.py`:

```py
# snapshot: invalid-type-form
value: True
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/main.py:2:8
  |
2 | value: True
  |        ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

#### Python 3.7 with an indirect backport dependency

It's not sufficient for `typing_extensions` to be installed into `site-packages`. If the project
does not declare a direct dependency on `typing_extensions`, no autofix will be offered. A parent
project's declared dependencies do not apply to a nested project.

```toml
[environment]
python-version = "3.7"
python = "/.venv"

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
Literal = object()
```

`member/main.py`:

```py
# snapshot: invalid-type-form
value: True
```

```snapshot
error[invalid-type-form]: Boolean literals are not allowed in this context in a type expression
 --> src/member/main.py:2:8
  |
2 | value: True
  |        ^^^^ Did you mean `typing.Literal[True]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```
