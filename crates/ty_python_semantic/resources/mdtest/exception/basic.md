# Exception Handling

## Single Exception

```py
import re

try:
    help()
except NameError as e:
    reveal_type(e)  # revealed: NameError

try:
    help()
except re.error as f:
    reveal_type(f)  # revealed: error
```

## Narrowing by earlier handlers

Each handler excludes exceptions caught by earlier handlers. An exception can inherit from both
`TypeError` and `ValueError`, but the first handler catches all such exceptions, so we can exclude
`TypeError` from the type of `exc` in the second handler.

```py
def foo(): ...

try:
    foo()
except TypeError:
    pass
except ValueError as exc:
    reveal_type(exc)  # revealed: ValueError & ~TypeError
except Exception as exc:
    reveal_type(exc)  # revealed: Exception & ~TypeError & ~ValueError
```

## Unknown exception class

Even when the exception class is unknown, the caught exception is an instance of `BaseException`. It
need not be an instance of `Exception`.

```toml
[rules]
unsound-assignment = "warn"
```

```py
from nonexistent_module import foo  # error: [import-not-found]

try:
    help()
except foo as e:
    reveal_type(foo)  # revealed: Unknown
    reveal_type(e)  # revealed: BaseException & Unknown
    caught: BaseException = e  # ok
    error: Exception = e  # error: [unsound-assignment]
```

## Multiple Exceptions in a Tuple

We exclude both classes caught by the first handler from each alternative in the second.
`AttributeError` and `OSError` are already disjoint, so `~OSError` only appears on the `TypeError`
alternative.

```py
EXCEPTIONS = (AttributeError, TypeError)

try:
    help()
except (RuntimeError, OSError) as e:
    reveal_type(e)  # revealed: RuntimeError | OSError
except EXCEPTIONS as f:
    reveal_type(f)  # revealed: (AttributeError & ~RuntimeError) | (TypeError & ~RuntimeError & ~OSError)
```

## Dynamic exception types

When an exception class is passed as an argument, the handler might catch only a subclass of the
annotated class. Later handlers can still catch other instances of the annotated class.

```py
def foo(
    x: type[AttributeError],
    y: tuple[type[OSError], type[RuntimeError]],
    z: tuple[type[BaseException], ...],
    zz: tuple[type[TypeError | RuntimeError], ...],
    zzz: type[BaseException] | tuple[type[BaseException], ...],
    v: type[ValueError] | tuple[type[ValueError], ...],
):
    try:
        help()
    except x as e:
        reveal_type(e)  # revealed: AttributeError
    except y as f:
        reveal_type(f)  # revealed: OSError | RuntimeError
    except z as g:
        reveal_type(g)  # revealed: BaseException
    except zz as h:
        reveal_type(h)  # revealed: TypeError | RuntimeError
    except zzz as i:
        reveal_type(i)  # revealed: BaseException
    except v as j:
        reveal_type(j)  # revealed: ValueError
```

## Previously narrowed tuple of exception classes

Checking that the tuple is nonempty preserves the type of the caught exception.

```py
def catch(classes: tuple[type[ValueError], ...]):
    assert classes
    try:
        help()
    except classes as exc:
        reveal_type(exc)  # revealed: ValueError
```

## Previously narrowed union of exception tuples

The caught exception can come from any tuple in the union.

```py
def catch(classes: tuple[type[ValueError], ...] | tuple[type[RuntimeError], ...]):
    assert classes
    try:
        help()
    except classes as exc:
        reveal_type(exc)  # revealed: ValueError | RuntimeError
```

## Aliases for exception classes and tuples

The caught type comes from the exception classes and tuple elements described by the alias.

```toml
[environment]
python-version = "3.12"
```

```py
from ty_extensions import AlwaysFalsy, Intersection, Not

type Errors = tuple[type[ValueError], ...]
type NonemptyErrors = Intersection[tuple[type[ValueError], ...], Not[AlwaysFalsy]]
type MixedErrors = type[ValueError] | tuple[type[RuntimeError], ...]

def catch(classes: NonemptyErrors, plain: Errors, mixed: MixedErrors):
    try:
        help()
    except classes as exc:
        reveal_type(exc)  # revealed: ValueError

    try:
        help()
    except plain as exc:
        reveal_type(exc)  # revealed: ValueError

    try:
        help()
    except mixed as exc:
        reveal_type(exc)  # revealed: ValueError | RuntimeError
```

## Negated dynamic type aliases

A negated alias of `Any` behaves like `Any` in both single and tuple exception handlers.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any
from ty_extensions import Not

type Dynamic = Any

def catch_negated_alias(exc: Not[Dynamic]) -> None:
    try:
        raise ValueError
    except exc as single:
        reveal_type(single)  # revealed: BaseException & Any

    try:
        raise ValueError
    except (exc,) as tuple_element:
        reveal_type(tuple_element)  # revealed: BaseException & Any
```

## Exception-class expressions

Exception-class expressions can produce intersections, gradual refinements, or unions. Positive
class-object constraints project into the caught instance type; unmappable positive constraints and
exact-class negatives do not exclude valid subclass instances.

```py
from typing import Any
from ty_extensions import Intersection

class FirstError(Exception): ...
class SecondError(Exception): ...

def catch_intersection(exc: Intersection[type[FirstError], type[SecondError]]) -> None:
    try:
        help()
    except exc as caught:
        reveal_type(caught)  # revealed: FirstError & SecondError

def catch_proper_subclass(exc: Any) -> None:
    if exc != ValueError and issubclass(exc, ValueError):
        reveal_type(exc)  # revealed: Any & type[ValueError] & ~<class 'ValueError'>
        try:
            help()
        except exc as caught:
            reveal_type(caught)  # revealed: Any & ValueError

try:
    help()
except ZeroDivisionError and ValueError as caught:
    reveal_type(caught)  # revealed: ZeroDivisionError | ValueError
```

We do not emit an `invalid-exception-caught` if a class is caught that has `Any` or `Unknown` in its
MRO, as the dynamic element in the MRO could materialize to some subclass of `BaseException`:

```py
from compat import BASE_EXCEPTION_CLASS  # error: [import-not-found] "Cannot resolve imported module `compat`"

class Error(BASE_EXCEPTION_CLASS): ...

try:
    help()
except Error as err:
    reveal_type(err)  # revealed: BaseException & Error
```

## Exception with no captured type

```py
try:
    {}.get("foo")
except TypeError:
    pass
```

## Exception which catches typevar

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, TypeVar

E = TypeVar("E", bound=Exception)

def silence[T: type[BaseException]](
    func: Callable[[], None],
    exception_type: T,
):
    try:
        func()
    except exception_type as e:
        reveal_type(e)  # revealed: T'instance@silence

def silence2[T: (type[ValueError], type[TypeError])](func: Callable[[], None], exception_type: T):
    try:
        func()
    except exception_type as e:
        reveal_type(e)  # revealed: T'instance@silence2

def silence3(func: Callable[[], None], exception_types: type[E] | tuple[type[E], ...]):
    try:
        func()
    except exception_types as e:
        reveal_type(e)  # revealed: E@silence3

def silence4[T: type[BaseException] | tuple[type[BaseException], ...]](
    func: Callable[[], None],
    exception_types: T,
):
    try:
        func()
    except exception_types as e:
        # TODO: Should reveal something more like `T'instance@silence4`.
        reveal_type(e)  # revealed: BaseException
```

## Invalid exception handlers

```py
try:
    raise Exception
# snapshot: invalid-exception-caught
except 3 as e:
    reveal_type(e)  # revealed: BaseException & Unknown
```

```snapshot
error[invalid-exception-caught]: Invalid object caught in an exception handler
 --> src/mdtest_snippet.py:4:8
  |
4 | except 3 as e:
  |        ^ Object has type `Literal[3]`
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses
```

```py
try:
    raise Exception
# snapshot: invalid-exception-caught
except (ValueError, OSError, "foo", b"bar") as e:
    reveal_type(e)  # revealed: ValueError | OSError | (BaseException & Unknown)
```

```snapshot
error[invalid-exception-caught]: Invalid tuple caught in an exception handler
 --> src/mdtest_snippet.py:9:8
  |
9 | except (ValueError, OSError, "foo", b"bar") as e:
  |        ^^^^^^^^^^^^^^^^^^^^^^-----^^------^
  |                              |      |
  |                              |      Invalid element of type `Literal[b"bar"]`
  |                              Invalid element of type `Literal["foo"]`
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses
```

```py
def foo(
    x: type[str],
    y: tuple[type[OSError], type[RuntimeError], int],
    z: tuple[type[str], ...],
):
    try:
        help()
    # snapshot: invalid-exception-caught
    except x as e:
        reveal_type(e)  # revealed: BaseException & Unknown
    # snapshot: invalid-exception-caught
    except y as f:
        reveal_type(f)  # revealed: OSError | RuntimeError | (BaseException & Unknown)
    # snapshot: invalid-exception-caught
    except z as g:
        reveal_type(g)  # revealed: BaseException & Unknown
```

```snapshot
error[invalid-exception-caught]: Invalid object caught in an exception handler
  --> src/mdtest_snippet.py:19:12
   |
19 |     except x as e:
   |            ^ Object has type `type[str]`
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses

error[invalid-exception-caught]: Invalid tuple caught in an exception handler
  --> src/mdtest_snippet.py:22:12
   |
22 |     except y as f:
   |            ^ Object has type `tuple[type[OSError], type[RuntimeError], int]`
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses

error[invalid-exception-caught]: Invalid tuple caught in an exception handler
  --> src/mdtest_snippet.py:25:12
   |
25 |     except z as g:
   |            ^ Object has type `tuple[type[str], ...]`
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses
```

```py
try:
    {}.get("foo")
# snapshot: invalid-exception-caught
except int:
    pass
```

```snapshot
error[invalid-exception-caught]: Invalid object caught in an exception handler
  --> src/mdtest_snippet.py:30:8
   |
30 | except int:
   |        ^^^ Object has type `<class 'int'>`
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses
```

## Object raised is not an exception

```py
try:
    raise AttributeError()  # fine
except:
    pass

try:
    raise FloatingPointError  # fine
except:
    pass

try:
    raise 1  # error: [invalid-raise]
except:
    pass

try:
    raise int  # error: [invalid-raise]
except:
    pass

def _(e: Exception | type[Exception]):
    raise e  # fine

def _(e: Exception | type[Exception] | None):
    raise e  # error: [invalid-raise]
```

## Exception cause is not an exception

```py
def _():
    try:
        raise EOFError() from GeneratorExit  # fine
    except:
        pass

def _():
    try:
        raise StopIteration from MemoryError()  # fine
    except:
        pass

def _():
    try:
        raise BufferError() from None  # fine
    except:
        pass

def _():
    try:
        raise ZeroDivisionError from False  # error: [invalid-raise]
    except:
        pass

def _():
    try:
        raise SystemExit from bool()  # error: [invalid-raise]
    except:
        pass

def _():
    try:
        raise
    except KeyboardInterrupt as e:  # fine
        reveal_type(e)  # revealed: KeyboardInterrupt
        raise LookupError from e  # fine

def _():
    try:
        raise
    except int as e:  # error: [invalid-exception-caught]
        reveal_type(e)  # revealed: BaseException & Unknown
        raise KeyError from e

def _(e: Exception | type[Exception]):
    raise ModuleNotFoundError from e  # fine

def _(e: Exception | type[Exception] | None):
    raise IndexError from e  # fine

def _(e: int | None):
    raise IndexError from e  # error: [invalid-raise]
```

## The caught exception is cleared at the end of the except clause

```py
e = None
reveal_type(e)  # revealed: None

try:
    raise ValueError()
except ValueError as e:
    reveal_type(e)  # revealed: ValueError
# error: [unresolved-reference]
reveal_type(e)  # revealed: Unknown

e = None

def cond() -> bool:
    return True

try:
    if cond():
        raise ValueError()
except ValueError as e:
    reveal_type(e)  # revealed: ValueError
# error: [possibly-unresolved-reference]
reveal_type(e)  # revealed: None

def f(x: type[Exception]):
    e = None
    try:
        raise x
    except ValueError as e:
        pass
    except:
        pass
    # error: [possibly-unresolved-reference]
    reveal_type(e)  # revealed: None
```

Even if we break out of a retry loop from inside the handler, Python clears `exc` before control
reaches the `raise`.

```py
def read_number() -> int:
    attempts = 3
    while attempts:
        try:
            return int(input())
        except ValueError as exc:
            attempts -= 1
            if not attempts:
                break
    # error: [unresolved-reference]
    raise exc
```

## Special-cased diagnostics for `NotImplemented`

```py
try:
    # snapshot: invalid-raise
    # snapshot: invalid-raise
    raise NotImplemented from NotImplemented
# snapshot: invalid-exception-caught
except NotImplemented:
    pass
# snapshot: invalid-exception-caught
except (TypeError, NotImplemented):
    pass
```

```snapshot
error[invalid-raise]: Cannot raise `NotImplemented`
 --> src/mdtest_snippet.py:4:11
  |
4 |     raise NotImplemented from NotImplemented
  |           ^^^^^^^^^^^^^^ Did you mean `NotImplementedError`?
info: Can only raise an instance or subclass of `BaseException`
help: Use `NotImplementedError` instead
  |
3 |     # snapshot: invalid-raise
  -     raise NotImplemented from NotImplemented
4 +     raise NotImplementedError from NotImplemented
5 | # snapshot: invalid-exception-caught
  |
note: This is an unsafe fix and may change runtime behavior

error[invalid-raise]: Cannot use `NotImplemented` as an exception cause
 --> src/mdtest_snippet.py:4:31
  |
4 |     raise NotImplemented from NotImplemented
  |                               ^^^^^^^^^^^^^^ Did you mean `NotImplementedError`?
help: Use `NotImplementedError` instead
info: An exception cause must be an instance of `BaseException`, subclass of `BaseException`, or `None`
  |
3 |     # snapshot: invalid-raise
  -     raise NotImplemented from NotImplemented
4 +     raise NotImplemented from NotImplementedError
5 | # snapshot: invalid-exception-caught
  |
note: This is an unsafe fix and may change runtime behavior

error[invalid-exception-caught]: Cannot catch `NotImplemented` in an exception handler
 --> src/mdtest_snippet.py:6:8
  |
6 | except NotImplemented:
  |        ^^^^^^^^^^^^^^ Did you mean `NotImplementedError`?
help: Use `NotImplementedError` instead
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses
  |
5 | # snapshot: invalid-exception-caught
  - except NotImplemented:
6 + except NotImplementedError:
7 |     pass
  |
note: This is an unsafe fix and may change runtime behavior

error[invalid-exception-caught]: Invalid tuple caught in an exception handler
 --> src/mdtest_snippet.py:9:8
  |
9 | except (TypeError, NotImplemented):
  |        ^^^^^^^^^^^^--------------^
  |                    |
  |                    Invalid element of type `NotImplementedType`
  |                    Did you mean `NotImplementedError`?
help: Use `NotImplementedError` instead
info: Can only catch a subclass of `BaseException` or tuple of `BaseException` subclasses
   |
8  | # snapshot: invalid-exception-caught
   - except (TypeError, NotImplemented):
9  + except (TypeError, NotImplementedError):
10 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Forward reference to a class defined in a later handler

This is a regression test for a panic found by the ty fuzzer.

The first handler catches every `ErrorGroup`, so we can exclude it from the type of `exc` even
though inference is cyclic. Resolving the annotation on `last_error` requires us to infer the
definition of `WrappedError`, which uses `exc`. Narrowing `exc` in turn requires us to resolve the
base of `ErrorGroup`, which refers back to `WrappedError`.

```toml
[environment]
python-version = "3.11"
```

```py
last_error: "WrappedError | None" = None

class Wrapper(Exception):
    def __init_subclass__(cls, *, cause: Exception) -> None: ...

class ErrorGroup(ExceptionGroup["WrappedError"]): ...

try:
    raise ValueError()
except ErrorGroup:
    raise
except Exception as exc:
    class WrappedError(Wrapper, cause=exc): ...
    last_error = WrappedError()
    reveal_type(exc)  # revealed: Exception & ~ErrorGroup
```
