# `type-check-without-type-error` (`TRY004`)

```toml
target-version = "py315"
lint.select = ["TRY004"]
```

## Type-check branches

We report an exception other than `TypeError` raised after a failed `isinstance` check,
including when the check uses a tuple of types.

```py
def incorrect_basic(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # snapshot: type-check-without-type-error
        raise Exception("...")

def incorrect_multiple_type_check(some_arg):
    if isinstance(some_arg, (int, str)):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")
```

```snapshot
error[TRY004]: Prefer `TypeError` exception for invalid type
 --> src/mdtest_snippet.py:6:9
  |
6 |         raise Exception("...")
  |         ^^^^^^^^^^^^^^^^^^^^^^
```

`issubclass` and `callable` checks are recognized too.

```py
class MyClass:
    pass

def incorrect_with_issubclass(some_arg):
    if issubclass(some_arg, MyClass):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_with_callable(some_arg):
    if callable(some_arg):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")
```

Other builtin exception classes are reported after a failed type check. Raising a class directly is checked as well.

```py
def incorrect_ArithmeticError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise ArithmeticError("...")

def incorrect_AssertionError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise AssertionError("...")

def incorrect_AttributeError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise AttributeError("...")

def incorrect_BufferError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # snapshot: type-check-without-type-error
        raise BufferError
```

```snapshot
error[TRY004]: Prefer `TypeError` exception for invalid type
  --> src/mdtest_snippet.py:56:9
   |
56 |         raise BufferError
   |         ^^^^^^^^^^^^^^^^^
```

Exception classes such as `EOFError`, `ImportError`, and `LookupError` are not substitutes for `TypeError`.

```py
def incorrect_EOFError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise EOFError("...")

def incorrect_ImportError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise ImportError("...")

def incorrect_LookupError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise LookupError("...")
```

A multiline raise statement is highlighted in full.

```py
def incorrect_MemoryError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:

        # snapshot: type-check-without-type-error
        raise MemoryError(
            "..."
        )
```

```snapshot
error[TRY004]: Prefer `TypeError` exception for invalid type
  --> src/mdtest_snippet.py:83:9
   |
83 | /         raise MemoryError(
84 | |             "..."
85 | |         )
   | |_________^
```

The same check applies to the remaining builtin exception classes.

```py
def incorrect_NameError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise NameError("...")

def incorrect_ReferenceError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise ReferenceError("...")

def incorrect_RuntimeError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise RuntimeError("...")

def incorrect_SyntaxError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise SyntaxError("...")

def incorrect_SystemError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise SystemError("...")

def incorrect_ValueError(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise ValueError("...")
```

Negation, conjunction, and disjunction are analyzed for `isinstance` checks.

```py
def incorrect_not_operator_isinstance(some_arg):
    if not isinstance(some_arg):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_and_operator_isinstance(arg1, arg2):
    if isinstance(some_arg) and isinstance(arg2):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_or_operator_isinstance(arg1, arg2):
    if isinstance(some_arg) or isinstance(arg2):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_multiple_operators_isinstance(arg1, arg2, arg3):
    if not isinstance(arg1) and isinstance(arg2) or isinstance(arg3):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")
```

The same boolean operators are analyzed for `callable` checks.

```py
def incorrect_not_operator_callable(some_arg):
    if not callable(some_arg):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_and_operator_callable(arg1, arg2):
    if callable(some_arg) and callable(arg2):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_or_operator_callable(arg1, arg2):
    if callable(some_arg) or callable(arg2):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_multiple_operators_callable(arg1, arg2, arg3):
    if not callable(arg1) and callable(arg2) or callable(arg3):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")
```

They are also analyzed for `issubclass` checks.

```py
def incorrect_not_operator_issubclass(some_arg):
    if not issubclass(some_arg):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_and_operator_issubclass(arg1, arg2):
    if issubclass(some_arg) and issubclass(arg2):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_or_operator_issubclass(arg1, arg2):
    if issubclass(some_arg) or issubclass(arg2):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def incorrect_multiple_operators_issubclass(arg1, arg2, arg3):
    if not issubclass(arg1) and issubclass(arg2) or issubclass(arg3):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")
```

Type checks in `elif` chains and in multiple branches are recognized.

```py
def incorrect_multi_conditional(arg1, arg2):
    if isinstance(arg1, int):
        pass
    elif isinstance(arg2, int):
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")

def multiple_is_instance_checks(some_arg):
    if isinstance(some_arg, str):
        pass
    elif isinstance(some_arg, int):
        pass
    else:
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise Exception("...")
```

Custom exceptions, mixed value/type conditions, and an explicit `TypeError` are accepted.

```py
class MyCustomTypeValidation(Exception):
    pass

def correct_custom_exception(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        raise MyCustomTypeValidation("...")  # that's correct, because it's not vanilla

def correct_complex_conditional(val):
    if val is not None and (not isinstance(val, int) or val < 0):
        raise ValueError(...)  # fine if this is not a TypeError

def correct_multi_conditional(some_arg):
    if some_arg == 3:
        pass
    elif isinstance(some_arg, int):
        pass
    else:
        raise Exception("...")  # fine if this is not a TypeError

def correct_should_ignore(some_arg):
    if isinstance(some_arg, int):
        pass
    else:
        raise TypeError("...")
```

A raise in the checked body is inspected as well; raising `TypeError` there is accepted.

```py
def check_body(some_args):
    if isinstance(some_args, int):
        # snapshot: type-check-without-type-error
        raise ValueError("...")

def check_body_correct(some_args):
    if isinstance(some_args, int):
        raise TypeError("...") # correct
```

```snapshot
error[TRY004]: Prefer `TypeError` exception for invalid type
   --> src/mdtest_snippet.py:252:9
    |
252 |         raise ValueError("...")
    |         ^^^^^^^^^^^^^^^^^^^^^^^
```

Only the type-check branch is diagnosed when later branches validate values.

```py
def multiple_elifs(some_args):
    if not isinstance(some_args, int):
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise ValueError("...")
    elif some_args < 3:
        raise ValueError("...")  # this is ok
    elif some_args > 10:
        raise ValueError("...")  # this is ok if we don't simplify
    else:
        pass

def multiple_ifs(some_args):
    if not isinstance(some_args, int):
        # error: 9 [type-check-without-type-error] "Prefer `TypeError` exception for invalid type"
        raise ValueError("...")
    else:
        if some_args < 3:
            raise ValueError("...")  # this is ok
        else:
            if some_args > 10:
                raise ValueError("...")  # this is ok if we don't simplify
            else:
                pass
```

An `else` after a chain of type checks is diagnosed.

```py
def else_body(obj):
    if isinstance(obj, datetime.timedelta):
        return "TimeDelta"
    elif isinstance(obj, relativedelta.relativedelta):
        return "RelativeDelta"
    elif isinstance(obj, CronExpression):
        return "CronExpression"
    else:
        # snapshot: type-check-without-type-error
        raise Exception(f"Unknown object type: {obj.__class__.__name__}")
```

```snapshot
error[TRY004]: Prefer `TypeError` exception for invalid type
   --> src/mdtest_snippet.py:289:9
    |
289 |         raise Exception(f"Unknown object type: {obj.__class__.__name__}")
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A raise following a nested early return, break, or continue may describe a value error rather than a type error.

```py
def early_return():
    if isinstance(this, some_type):
        if x in this:
            return

        raise ValueError(f"{this} has a problem")  # this is ok

def early_break():
    for x in this:
        if isinstance(this, some_type):
            if x in this:
                break

            raise ValueError(f"{this} has a problem")  # this is ok

def early_continue():
    for x in this:
        if isinstance(this, some_type):
            if x in this:
                continue

            raise ValueError(f"{this} has a problem")  # this is ok

def early_return_else():
    if isinstance(this, some_type):
        pass
    else:
        if x in this:
            return

        raise ValueError(f"{this} has a problem")  # this is ok

```
