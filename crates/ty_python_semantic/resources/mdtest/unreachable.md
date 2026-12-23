# Unreachable code

This document describes our approach to handling unreachable code. There are two aspects to this.
One is to detect and mark blocks of code that are unreachable. This is useful for notifying the
user, as it can often be indicative of an error. The second aspect of this is to make sure that we
do not emit (incorrect) diagnostics in unreachable code.

## Detecting unreachable code

ty reports `unreachable-after-terminal-statement` on the first statement after an unconditional exit
from a block. In an editor, ty grays out the entire unreachable region. It also grays out code that
is unreachable only under certain conditions, like platform-specific code.

### Terminal statements

Statements after a `return`, `raise`, `break`, or `continue` in the same block are unreachable.

```py
def f1():
    return
    print("unreachable")  # error: [unreachable-after-terminal-statement]

def f2():
    raise TypeError
    print("unreachable")  # snapshot: unreachable-after-terminal-statement
```

```snapshot
warning[unreachable-after-terminal-statement]: Code is unreachable
 --> src/mdtest_snippet.py:7:5
  |
6 |     raise TypeError
  |     --------------- Execution cannot continue past this statement
7 |     print("unreachable")  # snapshot: unreachable-after-terminal-statement
  |     ^^^^^^^^^^^^^^^^^^^^ This statement is unreachable
```

```py
def f3():
    while True:
        break
        print("unreachable")  # error: [unreachable-after-terminal-statement]
    print("reachable")  # ok

def f4():
    for _ in range(10):
        continue
        print("unreachable")  # error: [unreachable-after-terminal-statement]
```

An `if` statement can also prevent execution from continuing if every branch exits. We report only
the first unreachable statement in each block, even if another terminal statement follows.

```py
def f(flag: bool):
    if flag:
        return
        print("unreachable")  # ty: ignore[unreachable-after-terminal-statement]
    else:
        raise ValueError
    print("unreachable")  # snapshot: unreachable-after-terminal-statement
    return
    print("still unreachable")
```

```snapshot
warning[unreachable-after-terminal-statement]: Code is unreachable
  --> src/mdtest_snippet.py:24:5
   |
20 |         return
   |         ------ All branches have terminal statements
21 |         print("unreachable")  # ty: ignore[unreachable-after-terminal-statement]
22 |     else:
23 |         raise ValueError
   |         ---------------- Another branch exits here
24 |     print("unreachable")  # snapshot: unreachable-after-terminal-statement
   |     ^^^^^^^^^^^^^^^^^^^^ This statement is unreachable
```

Whether an `assert` raises depends on its condition. The `unreachable-after-terminal-statement` rule
doesn't evaluate that condition, even when it's the literal `False`.

```toml
[rules]
# Enabled to show how it interacts with `unreachable-after-terminal-statement`.
redundant-condition-strict = "error"
```

```py
def literal():
    # TODO: Report `redundant-condition` or `redundant-condition-strict` here.
    assert False
    print("unreachable")  # ok

def variable():
    not_true = False
    # TODO: Report `redundant-condition` or `redundant-condition-strict` here.
    assert not_true
    print("unreachable")  # ok
```

### Exhaustive `match` statements

An unguarded wildcard matches every remaining value. If every case returns, the statement after the
`match` is unreachable.

```py
def f(x):
    match x:
        case int():
            return
        case _:
            return
    print("unreachable")  # snapshot: unreachable-after-terminal-statement
```

```snapshot
warning[unreachable-after-terminal-statement]: Code is unreachable
 --> src/mdtest_snippet.py:7:5
  |
4 |             return
  |             ------ All branches have terminal statements
5 |         case _:
6 |             return
  |             ------ Another branch exits here
7 |     print("unreachable")  # snapshot: unreachable-after-terminal-statement
  |     ^^^^^^^^^^^^^^^^^^^^ This statement is unreachable
```

A guard on the wildcard can leave some values unmatched.

```py
def g(x):
    match x:
        case int():
            return
        case _ if x:
            return
    print("reachable")  # ok
```

### Nested exits

We highlight the entire first unreachable statement and at most three exits across all branches,
including nested branches.

```py
def parse(parts: list[str]):
    match parts:
        case [value]:
            try:
                number = int(value)
            except ValueError:
                return None
            else:
                return number
        case []:
            raise ValueError("Missing value")
        case _:
            raise ValueError("Too many values")
    # snapshot: unreachable-after-terminal-statement
    print(
        "unreachable",
    )
```

```snapshot
warning[unreachable-after-terminal-statement]: Code is unreachable
  --> src/mdtest_snippet.py:15:5
   |
 7 |                   return None
   |                   ----------- All branches have terminal statements
 8 |               else:
 9 |                   return number
   |                   ------------- Another branch exits here
10 |           case []:
11 |               raise ValueError("Missing value")
   |               --------------------------------- Another branch exits here
12 |           case _:
13 |               raise ValueError("Too many values")
14 |       # snapshot: unreachable-after-terminal-statement
15 | /     print(
16 | |         "unreachable",
17 | |     )
   | |_____^ This statement is unreachable
```

### Exception handlers

An exception handler can let execution continue after a `return` if evaluating the return value can
raise. Returning a literal cannot raise, so the handler in `constant` provides no path to the
following `print`.

```py
def parse(value: str):
    try:
        return int(value)
    except ValueError:
        pass
    print("invalid integer")  # ok

def constant():
    try:
        return 1
    except ValueError:
        pass
    print("unreachable")  # snapshot: unreachable-after-terminal-statement
```

```snapshot
warning[unreachable-after-terminal-statement]: Code is unreachable
  --> src/mdtest_snippet.py:13:5
   |
10 |         return 1
   |         -------- Execution cannot continue past this statement
11 |     except ValueError:
12 |         pass
13 |     print("unreachable")  # snapshot: unreachable-after-terminal-statement
   |     ^^^^^^^^^^^^^^^^^^^^ This statement is unreachable
info: No exception can escape the `try` block, so no `except` clause can run
```

### Exits in `finally`

A terminal statement in `finally` overrides any pending return from the `try` block.

```py
def f():
    try:
        return 1
    finally:
        raise RuntimeError
    print("unreachable")  # snapshot: unreachable-after-terminal-statement
```

```snapshot
warning[unreachable-after-terminal-statement]: Code is unreachable
 --> src/mdtest_snippet.py:6:5
  |
4 |     finally:
  |     ------- This `finally` block always runs
5 |         raise RuntimeError
  |         ------------------ Execution cannot continue past this statement
6 |     print("unreachable")  # snapshot: unreachable-after-terminal-statement
  |     ^^^^^^^^^^^^^^^^^^^^ This statement is unreachable
```

### Defensive exits

Like `redundant-condition` and `redundant-condition-strict`, we use the last nontrivial statement to
decide whether the whole block is deliberately unreachable. If someone adds a new command and
forgets to return an exit code, the `AssertionError` will identify that command. Exempting only the
`raise` would still leave a warning on the assignment that builds its message.

```py
import os
import shlex

def main(argv: list[str]) -> int:
    match argv:
        case ["echo", *args]:
            print(*args)
            return 0
        case ["pwd"]:
            print(os.getcwd())
            return 0
        case _:
            return 2

    message = f"Missing exit code for command {shlex.join(argv)!r}"  # ok
    raise AssertionError(message)
```

We treat `return NotImplemented` as a defensive fallback. Both functions below already return from
every branch, but we only warn about the fallback `return 0`.

```py
class Version:
    def __init__(self, major: int, minor: int):
        self.parts = (major, minor)

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Version):
            return self.parts == other.parts
        else:
            return False
        return NotImplemented  # ok

def exit_code(success: bool) -> int:
    if success:
        return 0
    else:
        return 1
    return 0  # error: [unreachable-after-terminal-statement]
```

### Empty generators

We allow the unreachable `yield` here because it makes `empty` a generator function.

```py
def empty():
    return
    yield  # ok
```

### Syntax errors in terminal statements

The `return` still exits the function even though its expression contains an invalid `await`.

```py
async def fetch() -> int:
    return 42

def f():
    return await fetch()  # error: [invalid-syntax] "`await` outside of an asynchronous function"
    print("unreachable")  # error: [unreachable-after-terminal-statement]
```

Both branches appear to exit, but the `continue` has no enclosing loop. We report the misplaced
`continue` without also warning about the statement after the `if`.

```py
def g(flag: bool):
    if flag:
        continue  # error: [invalid-syntax] "`continue` outside loop"
    else:
        return
    print("after the if")  # ok
```

### Infinite loops

When a loop's condition is always true and there's no reachable `break`, `redundant-condition` or
`redundant-condition-strict` can flag the condition and point to the unreachable statement after the
loop. We don't also report `unreachable-after-terminal-statement` on that statement.

```toml
[rules]
# Enabled to show how it interacts with `unreachable-after-terminal-statement`.
redundant-condition-strict = "error"
```

```py
def variable():
    always = True
    while always:  # error: [redundant-condition-strict]
        pass
    print("unreachable")  # ok

def literal():
    while True:
        pass

    # TODO: we should mark this as unreachable
    print("unreachable")
```

### Statically known branches

The `unreachable-after-terminal-statement` rule skips whole branches, which may be deliberately
disabled.

```toml
[rules]
# Enabled to show how it interacts with `unreachable-after-terminal-statement`.
redundant-condition-strict = "error"
```

```py
def f1():
    if 2 + 3 > 10:  # error: [redundant-condition-strict]
        print("unreachable")  # ok

    if False:
        print("unreachable")  # ok
        print("still unreachable")  # ok
```

When a branch that exits is always taken, a future rule should flag the unreachable code after the
`if` statement. Detecting these cases requires evaluating the conditions.

```py
def f2():
    if True:
        return

    # TODO: we should mark this as unreachable
    print("unreachable")

def f3():
    if False:
        return
    elif True:
        return
    else:
        pass

    # TODO: we should mark this as unreachable
    print("unreachable")
```

### `Never` / `NoReturn`

If a function is annotated with a return type of `Never` or `NoReturn`, we can consider the rest of
the block after the call unreachable. This requires type inference, so we don't report
`unreachable-after-terminal-statement`.

```py
from typing_extensions import NoReturn

def always_raises() -> NoReturn:
    raise Exception()

def f():
    always_raises()

    # TODO: we should mark this as unreachable
    print("unreachable")
```

### Reading an unchanged parameter after nested branches

Both inner branches end in a call that never returns. The read of `y` must see the merged conditions
even though neither branch assigns to `y`.

```py
from typing_extensions import Never

def stop() -> Never:
    raise RuntimeError

def f(x: int, y: str):
    if isinstance(x, str):
        if x:
            stop()
        else:
            stop()
        reveal_type(y)  # revealed: Never
        assert y
```

### Testing an uninhabited value in nested branches

Inside the `isinstance` branch, `v` has type `Never`. Neither outcome of the test of `v` is
possible. If `x` was `None`, the only path to the return assigns an integer to `x`.

```py
def f(x: int | None, v: int, verbose: bool) -> int:
    if x is None:
        if isinstance(v, str):
            if v:
                if verbose:
                    print("text")
        else:
            x = 1
    return x
```

### Short-circuit conditions around a call returning `Never`

A branch that leaves `x` unchanged must not make the final return reachable. The string assigned to
`message` is truthy, so the condition always evaluates `sys.exit`.

```py
import sys

def f(x: int | None, flag: bool) -> int:
    if x is not None:
        return x
    if flag:
        pass
    if (message := "missing") and sys.exit(message):
        pass
    return x
```

Merging the alternatives of an `elif` must also preserve the earlier call to `stop`.

```py
from typing_extensions import Never

def stop() -> Never:
    raise RuntimeError

def g(x: int | None, verbose: bool) -> int:
    if x is None:
        if stop():
            pass
        elif (message := "") and verbose:
            print(message)
    else:
        x = 1
    return x

def h(x: int | None, verbose: bool) -> int:
    if x is None:
        if verbose and stop():
            pass
        elif (message := "") and verbose:
            print(message)
    else:
        x = 1
    # When verbose is false, the condition skips stop() and x can still be None.
    return x  # error: [invalid-explicit-return]
```

### Calls to unions of functions returning `Never`

In the example below, either function raises an exception, so calling the selected function makes
the rest of the body unreachable. The enclosing function cannot implicitly return `None`, even
though the two possible callees have different signatures.

```py
from typing_extensions import Never

def fail_with_message(message: str = "") -> Never:
    raise RuntimeError(message)

def fail_with_code(code: int = 1) -> Never:
    raise RuntimeError(code)

def run(use_message: bool) -> int:
    fail = fail_with_message if use_message else fail_with_code
    fail()
    reveal_type(use_message)  # revealed: Never
```

### Python version and platform checks

It is common to have code that is specific to a certain Python version or platform. This case is
special because whether or not the code is reachable depends on externally configured constants. And
if we are checking for a set of parameters that makes one of these branches unreachable, that is
likely not something that the user wants to be warned about, because there are probably other sets
of parameters that make the branch reachable.

#### `sys.version_info` branches

Consider the following example. If we check with a Python version lower than 3.11, the import
statement is unreachable. If we check with a Python version equal to or greater than 3.11, the
import statement is definitely reachable. We should not emit any diagnostics in either case.

##### Checking with Python version 3.10

```toml
[environment]
python-version = "3.10"
```

```py
import sys

if sys.version_info >= (3, 11):
    from typing import Self
```

##### Checking with Python version 3.12

```toml
[environment]
python-version = "3.12"
```

```py
import sys

if sys.version_info >= (3, 11):
    from typing import Self
```

#### `sys.platform` branches

The problem is even more pronounced with `sys.platform` branches, since we don't necessarily have
the platform information available.

##### Checking with platform `win32`

```toml
[environment]
python-platform = "win32"
```

```py
import sys

if sys.platform == "win32":
    sys.getwindowsversion()
```

##### Checking with platform `linux`

```toml
[environment]
python-platform = "linux"
```

```py
import sys

if sys.platform == "win32":
    sys.getwindowsversion()
```

##### Checking with platform set to `all`

```toml
[environment]
python-platform = "all"
```

If `python-platform` is set to `all`, we treat the platform as unspecified. This means that we do
not infer a literal type like `Literal["win32"]` for `sys.platform`, but instead fall back to
`LiteralString` (the `typeshed` annotation for `sys.platform`). This means that we cannot statically
determine the truthiness of a branch like `sys.platform == "win32"`.

See <https://github.com/astral-sh/ruff/issues/16983#issuecomment-2777146188> for a plan on how this
could be improved.

```py
import sys

if sys.platform == "win32":
    # TODO: we should not emit an error here
    # error: [possibly-missing-attribute]
    sys.getwindowsversion()
```

## No (incorrect) diagnostics in unreachable code

```toml
[environment]
python-version = "3.10"
```

In this section, we demonstrate that we do not emit (incorrect) diagnostics in unreachable sections
of code.

It could be argued that no diagnostics at all should be emitted in unreachable code. The reasoning
is that any issues inside the unreachable section would not cause problems at runtime. And type
checking the unreachable code under the assumption that it *is* reachable might lead to false
positives (see the "Global constants" example below).

On the other hand, it could be argued that code like `1 + "a"` is incorrect, no matter if it is
reachable or not. Some developers like to use things like early `return` statements while debugging,
and for this use case, it is helpful to still see some diagnostics in unreachable sections.

ty can warn that a statement is unreachable while suppressing diagnostics about the expressions
within it. For example, we suppress the error for `1 + "a"` in an unreachable branch.

### Use of variables in unreachable code

Using `x` in an unreachable statement causes no additional diagnostic.

```py
def f():
    x = 1
    return

    print(x)  # error: [unreachable-after-terminal-statement]
```

### Use of variable in nested function

This is a regression test for a behavior that previously caused problems when the public type still
referred to the end-of-scope, which would result in an unresolved-reference error here since the end
of the scope is unreachable.

```py
def outer():
    x = 1

    def inner():
        reveal_type(x)  # revealed: Literal[1]
    while True:
        pass
```

### Global constants

```py
from typing import Literal

FEATURE_X_ACTIVATED: Literal[False] = False

if FEATURE_X_ACTIVATED:
    def feature_x():
        print("Performing 'X'")

def f():
    if FEATURE_X_ACTIVATED:
        # Type checking this particular section as if it were reachable would
        # lead to a false positive, so we should not emit diagnostics here.

        feature_x()
```

### Exhaustive check of syntactic constructs

We include some more examples here to make sure that silencing of diagnostics works for
syntactically different cases. To test this, we use `ExceptionGroup`, which is only available in
Python 3.11 and later. We have set the Python version to 3.10 for this whole section, to have
`match` statements available, but not `ExceptionGroup`.

To start, we make sure that we do not emit a diagnostic in this simple case:

```py
import sys

if sys.version_info >= (3, 11):
    ExceptionGroup  # no error here
```

Similarly, if we negate the logic, we also emit no error:

```py
if sys.version_info < (3, 11):
    pass
else:
    ExceptionGroup  # no error here
```

This also works for more complex `if`-`elif`-`else` chains:

```py
if sys.version_info >= (3, 13):
    ExceptionGroup  # no error here
elif sys.version_info >= (3, 12):
    ExceptionGroup  # no error here
elif sys.version_info >= (3, 11):
    ExceptionGroup  # no error here
elif sys.version_info >= (3, 10):
    pass
else:
    # This branch is also unreachable, because the previous `elif` branch is always true
    ExceptionGroup  # no error here
```

And for nested `if` statements:

```py
def _(flag: bool):
    if flag:
        if sys.version_info >= (3, 11):
            ExceptionGroup  # no error here
        else:
            pass

        if sys.version_info < (3, 11):
            pass
        else:
            ExceptionGroup  # no error here
```

The same works for ternary expressions:

```py
class ExceptionGroupPolyfill: ...

MyExceptionGroup1 = ExceptionGroup if sys.version_info >= (3, 11) else ExceptionGroupPolyfill
MyExceptionGroup1 = ExceptionGroupPolyfill if sys.version_info < (3, 11) else ExceptionGroup
```

Due to short-circuiting, this also works for Boolean operators:

```py
sys.version_info >= (3, 11) and ExceptionGroup
sys.version_info < (3, 11) or ExceptionGroup
```

And in `match` statements:

```py
reveal_type(sys.version_info.minor)  # revealed: Literal[10]

match sys.version_info.minor:
    case 13:
        ExceptionGroup
    case 12:
        ExceptionGroup
    case 11:
        ExceptionGroup
    case _:
        pass
```

Terminal statements can also lead to unreachable code:

```py
def f():
    if sys.version_info < (3, 11):
        raise RuntimeError("this code only works for Python 3.11+")

    ExceptionGroup
```

Similarly, assertions with statically-known falsy conditions can lead to unreachable code:

```py
def f():
    assert sys.version_info > (3, 11)

    ExceptionGroup
```

Finally, not that anyone would ever use it, but it also works for `while` loops:

```py
while sys.version_info >= (3, 11):
    ExceptionGroup
```

### Infinite loops

We also do not emit diagnostics in unreachable code after an infinite loop:

```py
def f():
    while True:
        pass

    ExceptionGroup  # no error here
```

### Silencing errors for actually unknown symbols

We currently also silence diagnostics for symbols that are not actually defined anywhere. It is
conceivable that this could be improved, but is not a priority for now.

```py
if False:
    does_not_exist

def f():
    return
    does_not_exist  # error: [unreachable-after-terminal-statement]
```

### Attributes

When attribute expressions appear in unreachable code, we should not emit `missing-attribute`
diagnostics:

```py
import sys
import builtins

if sys.version_info >= (3, 11):
    builtins.ExceptionGroup
```

### Imports

When import statements appear in unreachable code, we should not emit `import-not-found`
diagnostics:

```py
import sys

if sys.version_info >= (3, 11):
    from builtins import ExceptionGroup

    import builtins.ExceptionGroup

    # See https://docs.python.org/3/whatsnew/3.11.html#new-modules

    import tomllib

    import wsgiref.types
```

### Nested scopes

When we have nested scopes inside the unreachable section, we should not emit diagnostics either:

```py
if False:
    x = 1

    def f():
        print(x)

    class C:
        def __init__(self):
            print(x)
```

This also applies to deferred annotations on Python 3.14+, which are resolved from the perspective
of the end of the scope, which may not be part of the unreachable section.

```toml
[environment]
python-version = "3.14"
```

```py
from typing import TYPE_CHECKING

class NonCallable:
    pass

if not TYPE_CHECKING:
    def _(non_callable: NonCallable):
        non_callable()

if False:
    def _(non_callable: NonCallable):
        non_callable()
```

### Type annotations

Silencing of diagnostics also works for type annotations, even if they are stringified:

```py
import sys
import typing

if sys.version_info >= (3, 11):
    from typing import Self

    class C:
        def name_expr(self) -> Self:
            return self

        def name_expr_stringified(self) -> "Self":
            return self

        def attribute_expr(self) -> typing.Self:
            return self

        def attribute_expr_stringified(self) -> "typing.Self":
            return self
```

### Unreachable uses of symbols in type annotations and class bases

We suppress diagnostics about the use of `C` in unreachable type annotations and class bases.

```py
def _():
    class C:
        class Inner: ...

    return

    c1: C = C()  # error: [unreachable-after-terminal-statement]
    c2: C.Inner = C.Inner()
    c3: tuple[C, C] = (C(), C())
    c4: tuple[C.Inner, C.Inner] = (C.Inner(), C.Inner())

    class Sub(C): ...
```

### Suppressing errors within unreachable statements

We silence all diagnostics in unreachable code except `unreachable-after-terminal-statement` and
`revealed-type`.

```py
if False:
    1 + "a"

def f():
    return

    1 / 0  # error: [unreachable-after-terminal-statement]
```

### Conflicting type information

We also support cases where type information for symbols conflicts between mutually exclusive
branches:

```py
import sys

if sys.version_info >= (3, 11):
    x: int = 1
else:
    x: str = "a"

if sys.version_info >= (3, 11):
    other: int = x
else:
    other: str = x
```

This is also supported for function calls, attribute accesses, etc.:

```py
from typing import Literal

if False:
    def f(x: int): ...
    def g(*, a: int, b: int): ...

    class C:
        x: int = 1

    class D:
        def __call__(self):
            pass

    number: Literal[1] = 1
else:
    def f(x: str): ...
    def g(*, a: int): ...

    class C:
        x: str = "a"

    class D: ...
    number: Literal[0] = 0

if False:
    f(2)

    g(a=2, b=3)

    C.x = 2

    d: D = D()
    d()

    1 / number
```

## `Never`-inferred variables in type expressions

We offer a helpful subdiagnostic if a variable in a type expression is inferred as having type
`Never`, since this almost certainly resulted in the definition of the type being inferred by ty as
being unreachable:

`module.py`:

```py
raise RuntimeError

class AwesomeAPI: ...  # error: [unreachable-after-terminal-statement]
```

`main.py`:

```py
import module

# snapshot: invalid-type-form
def f(x: module.AwesomeAPI): ...
```

```snapshot
error[invalid-type-form]: Variable of type `Never` is not allowed in a parameter annotation
 --> src/main.py:4:10
  |
4 | def f(x: module.AwesomeAPI): ...
  |          ^^^^^^^^^^^^^^^^^
help: The variable may have been inferred as `Never` because its definition was inferred as being unreachable
```
