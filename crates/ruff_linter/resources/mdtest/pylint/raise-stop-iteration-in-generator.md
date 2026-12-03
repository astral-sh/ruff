# `raise-stop-iteration-in-generator` (`PLR1708`)

```toml
target-version = "py315"
lint.select = ["PLR1708"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Generator termination

An ordinary function may raise `StopIteration`; the check applies to generators.

```py
def normal_function():
    raise StopIteration  # Not a generator, should not trigger


def normal_function_with_value():
    raise StopIteration("value")  # Not a generator, should not trigger
```

Generators can return, yield from another iterable, or raise a different exception.

```py
def generator_with_return():
    yield 1
    yield 2
    return "finished"  # This is the correct way


def generator_with_yield_from():
    yield from [1, 2, 3]


def generator_without_stop_iteration():
    yield 1
    yield 2
    # No explicit termination


def generator_with_other_exception():
    yield 1
    raise ValueError("something else")  # Different exception
```

Ruff reports an explicit `raise StopIteration` in a generator and recommends `return` instead.

```py
def generator_with_stop_iteration():
    yield 1
    yield 2
    # snapshot: raise-stop-iteration-in-generator
    raise StopIteration


def generator_with_stop_iteration_value():
    yield 1
    yield 2
    # snapshot: raise-stop-iteration-in-generator
    raise StopIteration("finished")
```

```snapshot
error[PLR1708]: Explicit `raise StopIteration` in generator
  --> src/mdtest_snippet.py:30:5
   |
30 |     raise StopIteration
   |     ^^^^^^^^^^^^^^^^^^^
help: Use `return` instead


error[PLR1708]: Explicit `raise StopIteration` in generator
  --> src/mdtest_snippet.py:37:5
   |
37 |     raise StopIteration("finished")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `return` instead
```

The exception may carry an expression or a value.

```py
def generator_with_stop_iteration_expr():
    yield 1
    yield 2
    # error: 5 [raise-stop-iteration-in-generator] "Explicit `raise StopIteration` in generator"
    raise StopIteration(1 + 2)


def async_generator_with_stop_iteration():
    yield 1
    yield 2
    # error: 5 [raise-stop-iteration-in-generator] "Explicit `raise StopIteration` in generator"
    raise StopIteration("async")
```

A nested generator is checked in its own function scope.

```py
def nested_generator():
    def inner_gen():
        yield 1
        # snapshot: raise-stop-iteration-in-generator
        raise StopIteration("inner")

    yield from inner_gen()
```

```snapshot
error[PLR1708]: Explicit `raise StopIteration` in generator
  --> src/mdtest_snippet.py:54:9
   |
54 |         raise StopIteration("inner")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `return` instead
```

Generator methods are checked too.

```py
def generator_in_class():
    class MyClass:
        def generator_method(self):
            yield 1
            # snapshot: raise-stop-iteration-in-generator
            raise StopIteration("method")

    return MyClass
```

```snapshot
error[PLR1708]: Explicit `raise StopIteration` in generator
  --> src/mdtest_snippet.py:62:13
   |
62 |             raise StopIteration("method")
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `return` instead
```

An explicit raise is also reported inside a `try` body or a conditional.

```py
def complex_generator():
    try:
        yield 1
        yield 2
        # error: 9 [raise-stop-iteration-in-generator] "Explicit `raise StopIteration` in generator"
        raise StopIteration("complex")
    except ValueError:
        yield 3
    finally:
        pass


def generator_with_conditional_stop_iteration(condition):
    yield 1
    if condition:
        # error: 9 [raise-stop-iteration-in-generator] "Explicit `raise StopIteration` in generator"
        raise StopIteration("conditional")
    yield 2
```

The same rule applies to a bare exception type and to raises inside loops.

```py
def generator_with_bare_stop_iteration():
    yield 1
    # error: 5 [raise-stop-iteration-in-generator] "Explicit `raise StopIteration` in generator"
    raise StopIteration


def generator_with_stop_iteration_in_loop():
    for i in range(5):
        yield i
        if i == 3:
            # error: 13 [raise-stop-iteration-in-generator] "Explicit `raise StopIteration` in generator"
            raise StopIteration("loop")
```

Raising a different builtin or custom exception is accepted.

```py
def generator_with_runtime_error():
    yield 1
    raise RuntimeError("not StopIteration")


def generator_with_custom_exception():
    yield 1
    raise CustomException("custom")


class CustomException(Exception):
    pass
```

A comprehension or a lambda inside a generator does not change the exception being checked.

```py
list_comp = [x for x in range(10)]


def generator_with_lambda():
    yield 1
    func = lambda x: x  # Just a regular lambda
    yield 2
```

Generator status does not propagate between nested functions
([#21162](https://github.com/astral-sh/ruff/issues/21162)).

```py
def foo():
    def g():
        yield 1

    raise StopIteration


def foo():
    def g():
        raise StopIteration

    yield 1
```

A class body executed in a generator can raise the exception in the generator’s context.

```py
def foo():
    yield 1

    class C:
        # snapshot: raise-stop-iteration-in-generator
        raise StopIteration

    yield C
```

```snapshot
error[PLR1708]: Explicit `raise StopIteration` in generator
   --> src/mdtest_snippet.py:131:9
    |
131 |         raise StopIteration
    |         ^^^^^^^^^^^^^^^^^^^
help: Use `return` instead
```

A yield expression in the exception argument itself makes the function a generator.

```py
def foo():
    # snapshot: raise-stop-iteration-in-generator
    raise StopIteration((yield 1))
```

```snapshot
error[PLR1708]: Explicit `raise StopIteration` in generator
   --> src/mdtest_snippet.py:136:5
    |
136 |     raise StopIteration((yield 1))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `return` instead
```
