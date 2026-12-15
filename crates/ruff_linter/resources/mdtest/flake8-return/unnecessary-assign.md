# `unnecessary-assign` (`RET504`)

```toml
lint.select = ["RET504"]
```

RET504 is suppressed only when the assigned name is read in an enclosing `finally` suite, which
runs after the `return`. Reads elsewhere (sibling branches, `except` handlers) don't run after the
`return`, so they don't keep the assignment alive.

## Variable read in the enclosing `finally`

```py
def f():
    out = ""
    try:
        out = foo()
        return out
    except Exception as e:
        out = str(e)
    finally:
        log(out)
```

A closure captured in `finally` reads the name from another scope:

```py
def f():
    try:
        x = foo()
        return x
    finally:
        def _cleanup():
            log(x)
        _cleanup()
```

Outer `finally` reads the name across a nested `try`:

```py
def f():
    x = ""
    try:
        try:
            x = foo()
            return x
        except:
            pass
    finally:
        log(x)
```

The outer `finally` runs after a `return` in an inner `finally`:

```py
def f():
    x = ""
    try:
        try:
            pass
        finally:
            x = foo()
            return x
    finally:
        log(x)
```

The `finally` also runs after a `return` in the `else` clause:

```py
def f():
    try:
        pass
    except Exception:
        pass
    else:
        x = compute()
        return x
    finally:
        log(x)
```

And after a `return` in an `except` handler:

```py
def f():
    try:
        pass
    except Exception:
        x = recover()
        return x
    finally:
        log(x)
```

The assignment may also come from a `with` body inside the `try`:

```py
def f():
    try:
        with open("f") as fh:
            x = fh.read()
        return x
    finally:
        log(x)
```

## Augmented assignment in `finally` reads the name

```py
def f():
    try:
        x = foo()
        return x
    finally:
        x += 1
```

```py
def f():
    try:
        x = foo()
        return x
    finally:
        if cond():
            x += 1
```

## `del` of the name in `finally`

Removing the assignment would leave the name unbound, so `del x` would raise `UnboundLocalError`:

```py
def f():
    try:
        x = foo()
        return x
    finally:
        del x
```

```py
def f():
    try:
        x = foo()
        return x
    finally:
        if cond():
            del x
```

## A read after a `finally` rebind still suppresses

A rebind in `finally` makes the assignment redundant, but distinguishing a rebind that kills the
value from a plain read needs control-flow analysis we don't do here. We conservatively treat the
later read as observing the assignment.

```py
def f():
    try:
        x = foo()
        return x
    finally:
        x = "done"
        log(x)
```

```py
def f():
    try:
        x = foo()
        return x
    finally:
        x: str = "done"
        log(x)
```

```py
def f():
    try:
        x = foo()
        return x
    finally:
        x, _ = ("done", 0)
        log(x)
```

```py
def f():
    try:
        x = foo()
        return x
    finally:
        if cond():
            x = "done"
        log(x)
```

## A read in an `except` handler fires

An `except` handler is an alternative path: if it runs, the `try` assignment never completed, so
removing the assignment doesn't change what the handler reads.

```py
def f():
    result = None
    try:
        result = compute()
        return result  # error: [unnecessary-assign]
    except Exception as e:
        log(result)
```

## `finally` doesn't read the name

```py
def f():
    try:
        x = foo()
        return x  # error: [unnecessary-assign]
    finally:
        log("done")
```

```py
def f():
    try:
        x = foo()
        return x  # error: [unnecessary-assign]
    finally:
        x = "done"
```

## Assignment and return both inside `finally`

```py
def f():
    try:
        pass
    finally:
        x = foo()
        return x  # error: [unnecessary-assign]
```

## `return` in an `except` handler with no later read

```py
def f():
    try:
        entry = fetch()
    except AlreadyExists:
        entry = lookup()
        result = to_dict(entry)
        return result  # error: [unnecessary-assign]
```

## Same name assigned and returned in sibling branches

Each branch's assignment is independently redundant. A later branch reusing the name doesn't
observe an earlier branch's value, so both fire.

```py
def f(cond):
    if cond:
        x = compute()
        return x  # error: [unnecessary-assign]
    else:
        x = other()
        return x  # error: [unnecessary-assign]
```

The same holds when the branches are `try` arms without a `finally`:

```py
def f():
    try:
        x = compute()
        return x  # error: [unnecessary-assign]
    except Exception:
        x = fallback()
        return x  # error: [unnecessary-assign]
```

## Assignment and return patterns

```toml
target-version = "py315"
lint.select = ["RET504"]
```

### Assignments and nearby uses

A value assigned immediately before returning it has an unsafe fix that inlines the value.

```py
def x():
    a = 1
    return a  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `a` before `return` statement
 --> src/mdtest_snippet.py:3:12
  |
3 |     return a  # snapshot: unnecessary-assign
  |            ^
help: Remove unnecessary assignment
  |
1 | def x():
  -     a = 1
  -     return a  # snapshot: unnecessary-assign
2 +     return 1
3 | def x(y):
  |
note: This is an unsafe fix and may change runtime behavior
```

An intervening read or conditional use keeps the assignment necessary.

```py
def x(y):
    a = 1
    print(a)
    return a

def x():
    a = 1
    if y:
        return a
    a = a + 2
    print(a)
    return a
```

Mutating the assigned object or calling the assigned function prevents inlining.

```py
def x():
    a = {}
    a["b"] = 2
    return a

def x():
    a = []
    a.append(2)
    return a

def x():
    a = lambda x: x
    a()
    return a
```

Unpacking assignments are accepted.

```py
def x():
    b, a = [1, 2]
    return a
```

The value can be updated and read across loop iterations.

```py
def x():
    val = ""
    for i in range(5):
        val = val + str(i)
    return val

def x():
    val = ""
    i = 5
    while i:
        val = val + str(i)
        i = i - x
    return val
```

An intervening function call may have side effects, even when it does not directly use the returned name.

```py
def x():
    a = 1
    print(f"a={a}")
    return a

def x():
    a = 1
    b = 2
    print(b)
    return a

def x():
    a = 1
    print()
    return a
```

A single assignment from a call can be inlined too.

```py
def get_queryset():
    queryset = Model.filter(a=1)
    return queryset  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `queryset` before `return` statement
  --> src/mdtest_snippet.py:63:12
   |
63 |     return queryset  # snapshot: unnecessary-assign
   |            ^^^^^^^^
help: Remove unnecessary assignment
   |
61 | def get_queryset():
   -     queryset = Model.filter(a=1)
   -     return queryset  # snapshot: unnecessary-assign
62 +     return Model.filter(a=1)
63 | def str_to_bool(val):
   |
note: This is an unsafe fix and may change runtime behavior
```

A function argument can be returned directly without diagnosing its earlier conditional use.

```py
def str_to_bool(val):
    if isinstance(val, bool):
        return val
    val = val.strip().lower()
    if val in ("1", "true", "yes"):
        return True

    return False
```

Reassigning that argument immediately before returning it is reported.

```py
def str_to_bool(val):
    if isinstance(val, bool):
        return val
    val = 1
    return val  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `val` before `return` statement
  --> src/mdtest_snippet.py:76:12
   |
76 |     return val  # snapshot: unnecessary-assign
   |            ^^^
help: Remove unnecessary assignment
   |
74 |         return val
   -     val = 1
   -     return val  # snapshot: unnecessary-assign
75 +     return 1
76 | def str_to_bool(val):
   |
note: This is an unsafe fix and may change runtime behavior
```

Returning the original argument without reassigning it is accepted.

```py
def str_to_bool(val):
    if isinstance(val, bool):
        return some_obj
    return val
```

An assignment inside a `with` can be replaced by a return inside that body.

```py
def foo():
    with open("foo.txt", "r") as f:
        x = f.read()
    return x  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `x` before `return` statement
  --> src/mdtest_snippet.py:84:12
   |
84 |     return x  # snapshot: unnecessary-assign
   |            ^
help: Remove unnecessary assignment
   |
82 |     with open("foo.txt", "r") as f:
   -         x = f.read()
   -     return x  # snapshot: unnecessary-assign
83 +         return f.read()
84 | def foo():
   |
note: This is an unsafe fix and may change runtime behavior
```

An intervening use inside or outside the `with` makes the assignment necessary.

```py
def foo():
    with open("foo.txt", "r") as f:
        x = f.read()
        print(x)
    return x

def foo():
    with open("foo.txt", "r") as f:
        x = f.read()
    print(x)
    return x

```

### Reassignments before returning

The final assignment can be inlined even when its value reads the previous binding.

```py
def x():
    formatted = _USER_AGENT_FORMATTER.format(format_string, **values)
    # clean up after any blank components
    formatted = formatted.replace("()", "").replace("  ", " ").strip()
    return formatted  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `formatted` before `return` statement
 --> src/mdtest_snippet.py:5:12
  |
5 |     return formatted  # snapshot: unnecessary-assign
  |            ^^^^^^^^^
help: Remove unnecessary assignment
  |
3 |     # clean up after any blank components
  -     formatted = formatted.replace("()", "").replace("  ", " ").strip()
  -     return formatted  # snapshot: unnecessary-assign
4 +     return formatted.replace("()", "").replace("  ", " ").strip()
5 | def get_queryset():
  |
note: This is an unsafe fix and may change runtime behavior
```

The same applies when successive calls refine a query.

```py
def get_queryset():
    queryset = Model.filter(a=1)
    queryset = queryset.filter(c=3)
    return queryset  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `queryset` before `return` statement
 --> src/mdtest_snippet.py:9:12
  |
9 |     return queryset  # snapshot: unnecessary-assign
  |            ^^^^^^^^
help: Remove unnecessary assignment
  |
7 |     queryset = Model.filter(a=1)
  -     queryset = queryset.filter(c=3)
  -     return queryset  # snapshot: unnecessary-assign
8 +     return queryset.filter(c=3)
  |
note: This is an unsafe fix and may change runtime behavior
```

### Comments on the assignment

The fix preserves a comment attached to the assignment.

```py
def foo():
    a = 1  # Comment
    return a  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `a` before `return` statement
 --> src/mdtest_snippet.py:3:12
  |
3 |     return a  # snapshot: unnecessary-assign
  |            ^
help: Remove unnecessary assignment
  |
1 | def foo():
  -     a = 1  # Comment
  -     return a  # snapshot: unnecessary-assign
2 +     return 1  # Comment
  |
note: This is an unsafe fix and may change runtime behavior
```

### Assignments across branches and loops

A value assigned on multiple paths cannot be replaced by one return expression.

```py
def get_bar_if_exists(obj):
    result = ""
    if hasattr(obj, "bar"):
        result = str(obj.bar)
    return result
```

More complicated conditional updates also keep the assignment necessary. See
[flake8-return#47](https://github.com/afonasev/flake8-return/issues/47).

```py
def user_agent_username(username=None):
    if not username:
        return ""

    username = username.replace(" ", "_")  # Avoid spaces or %20.
    try:
        username.encode("ascii")  # just test, but not actually use it
    except UnicodeEncodeError:
        username = quote(username.encode("utf-8"))
    else:
        # % is legal in the default $wgLegalTitleChars
        # This is so that ops know the real pywikibot will not
        # allow a useragent in the username to allow through a hand-coded
        # percent-encoded value.
        if "%" in username:
            username = quote(username)
    return username
```

Changes inside exception handlers or loops can determine the returned value. See
[flake8-return#116](https://github.com/afonasev/flake8-return/issues/116) and
[flake8-return#66](https://github.com/afonasev/flake8-return/issues/66).

```py
def no_exception_loop():
    success = False
    for _ in range(10):
        try:
            success = True
        except Exception:
            print("exception")
    return success
```

```py
def no_exception():
    success = False
    try:
        success = True
    except Exception:
        print("exception")
    return success
```

```py
def exception():
    success = True
    try:
        print("raising")
        raise Exception
    except Exception:
        success = False
    return success
```

```py
def close(self):
    any_failed = False
    for task in self.tasks:
        try:
            task()
        except BaseException:
            any_failed = True
            report(traceback.format_exc())
    return any_failed
```

Several conditional refinements of the same queryset are accepted.

```py
def get_queryset(option_1, option_2):
    queryset: Any = None
    queryset = queryset.filter(a=1)
    if option_1:
        queryset = queryset.annotate(b=Value(2))
    if option_2:
        queryset = queryset.filter(c=3)
    return queryset
```

### Attributes, globals, and default arguments

An attribute write may have side effects, so the prior attribute value must remain available. The class also supplies the module binding used by the following examples.

```py
class X:
    def x(self):
        a = self.property
        self.property = None
        return a
```

A global assignment changes the module binding even when its value is immediately returned.

```py
def global_assignment():
    global X
    X = 1
    return X
```

A nested function's default argument reads the value before the outer function returns it.

```py
def default():
    y = 1

    def f(x=y) -> X:
        return x

    return y
```

### Nonlocal assignments

A nonlocal assignment updates an enclosing scope.

```py
def nonlocal_assignment():
    X = 1

    def inner():
        nonlocal X
        X = 1
        return X
```

### Values used before returning

Writing the value into another object before returning it keeps the assignment necessary.

```py
def resolve_from_url(self, url: str) -> dict:
    local_match = self.local_scope_re.match(url)
    if local_match:
        schema = get_schema(name=local_match.group(1))
        self.store[url] = schema
        return schema
    raise NotImplementedError(...)
```

The same applies to storing the value in a module-level dictionary.

```py
my_dict = {}

def my_func():
    foo = calculate_foo()
    my_dict["foo_result"] = foo
    return foo

```

A decorator can also use the assigned value before it is returned.

```py
def decorator() -> Flask:
    app = Flask(__name__)

    @app.route("/hello")
    def hello() -> str:
        """Hello endpoint."""
        return "Hello, World!"

    return app
```

### Function and class definitions

A defined function or class is a binding, rather than an assignment that can be inlined into the return. Conditional combinations of definitions and assignments are accepted too.

```py
def function_assignment(x):
    def f():
        ...

    return f
```

```py
def class_assignment(x):
    class Foo:
        ...

    return Foo
```

```py
def mixed_function_assignment(x):
    if x:

        def f():
            ...

    else:
        f = 42

    return f
```

```py
def mixed_class_assignment(x):
    if x:

        class Foo:
            ...

    else:
        Foo = 42

    return Foo
```

### Suppressed exceptions

An assignment inside `contextlib.suppress` need not execute successfully, so Ruff keeps values that may have been assigned earlier.

```py
import contextlib

def foo():
    x = 2
    with contextlib.suppress(Exception):
        x = x + 1
    return x
```

```py
def foo(data):
    with open("in.txt") as file_out, contextlib.suppress(IOError):
        file_out.write(data)
        data = 10
    return data
```

```py
def foo(data):
    with open("in.txt") as file_out:
        file_out.write(data)
        with contextlib.suppress(IOError):
            data = 10
    return data
```

```py
def foo():
    y = 1
    if y > 0:
        with contextlib.suppress(Exception):
            y = 2
        return y
```

An unrelated suppressed assignment does not prevent Ruff from inlining a later value. The return-line comment is removed by the unsafe fix.

```py
def foo():
    y = 1
    x = 2
    with contextlib.suppress(Exception):
        x = 1
    y = y + 2
    return y  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `y` before `return` statement
  --> src/mdtest_snippet.py:31:12
   |
31 |     return y  # snapshot: unnecessary-assign
   |            ^
help: Remove unnecessary assignment
   |
29 |         x = 1
   -     y = y + 2
   -     return y  # snapshot: unnecessary-assign
30 +     return y + 2
   |
note: This is an unsafe fix and may change runtime behavior
```

### Annotated bindings

Without a separate annotation, the assignment can be inlined even when it occurs in a branch.
See [ruff#10732](https://github.com/astral-sh/ruff/issues/10732).

```py
def func(a: dict[str, int]) -> list[dict[str, int]]:
    if "services" in a:
        services = a["services"]
        return services  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `services` before `return` statement
 --> src/mdtest_snippet.py:4:16
  |
4 |         return services  # snapshot: unnecessary-assign
  |                ^^^^^^^^
help: Remove unnecessary assignment
  |
2 |     if "services" in a:
  -         services = a["services"]
  -         return services  # snapshot: unnecessary-assign
3 +         return a["services"]
4 | def func(a: dict[str, int]) -> list[dict[str, int]]:
  |
note: This is an unsafe fix and may change runtime behavior
```

An earlier annotation prevents the later assignment from being inlined. See
[ruff#10732](https://github.com/astral-sh/ruff/issues/10732).

```py
def func(a: dict[str, int]) -> list[dict[str, int]]:
    services: list[dict[str, int]]
    if "services" in a:
        services = a["services"]
        return services
```

### Values captured by nested functions

A nested function may read the assigned value after the outer function returns, including through
decorators and nested `with` suites. See [ruff#14052](https://github.com/astral-sh/ruff/issues/14052).

```py
def outer() -> list[object]:
    @register
    async def inner() -> None:
        print(layout)

    layout = [...]
    return layout
```

```py
def outer() -> list[object]:
    with open("") as f:
        async def inner() -> None:
            print(layout)

    layout = [...]
    return layout
```

```py
def outer() -> list[object]:
    def inner():
        with open("") as f:
            async def inner_inner() -> None:
                print(layout)

    layout = [...]
    return layout
```

### Parenthesized assignments

The fix removes parentheses around the assignment target, including a comment between them.
See [ruff#18411](https://github.com/astral-sh/ruff/issues/18411).

<!-- fmt:off -->

```py
def f():
    (#=
    x) = 1
    return x  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `x` before `return` statement
 --> src/mdtest_snippet.py:4:12
  |
4 |     return x  # snapshot: unnecessary-assign
  |            ^
help: Remove unnecessary assignment
  |
1 | def f():
  -     (#=
  -     x) = 1
  -     return x  # snapshot: unnecessary-assign
2 +     return 1
3 | def f():
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Parentheses and their original indentation around the assigned value are preserved.

<!-- fmt:off -->

```py
def f():
    x = (1
              )
    return x  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `x` before `return` statement
 --> src/mdtest_snippet.py:8:12
  |
8 |     return x  # snapshot: unnecessary-assign
  |            ^
help: Remove unnecessary assignment
  |
5 | def f():
  -     x = (1
6 +     return (1
7 |               )
  -     return x  # snapshot: unnecessary-assign
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

### Spacing around the assignment operator

The unsafe fix preserves the return expression when either side of `=` lacks a space, and removes the comment on the return statement.

<!-- fmt:off -->

```py
def foo():
    a = 1
    b=a
    return b  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `b` before `return` statement
 --> src/mdtest_snippet.py:4:12
  |
4 |     return b  # snapshot: unnecessary-assign
  |            ^
help: Remove unnecessary assignment
  |
2 |     a = 1
  -     b=a
  -     return b  # snapshot: unnecessary-assign
3 +     return a
4 | def foo():
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
def foo():
    a = 1
    b =a
    return b  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `b` before `return` statement
 --> src/mdtest_snippet.py:8:12
  |
8 |     return b  # snapshot: unnecessary-assign
  |            ^
help: Remove unnecessary assignment
  |
6 |     a = 1
  -     b =a
  -     return b  # snapshot: unnecessary-assign
7 +     return a
8 | def foo():
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
def foo():
    a = 1
    b= a
    return b  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `b` before `return` statement
  --> src/mdtest_snippet.py:12:12
   |
12 |     return b  # snapshot: unnecessary-assign
   |            ^
help: Remove unnecessary assignment
   |
10 |     a = 1
   -     b= a
   -     return b  # snapshot: unnecessary-assign
11 +     return a
12 | def mavko_debari(P_kbar):
   |
note: This is an unsafe fix and may change runtime behavior
```

When no space follows `=`, the fix inserts one after `return` and leaves the expression's
spacing unchanged. See [ruff#7098](https://github.com/astral-sh/ruff/issues/7098).

```py
def mavko_debari(P_kbar):
    D=0.4853881 + 3.6006116*P - 0.0117368*(P-1.3822)**2
    return D  # snapshot: unnecessary-assign
```

```snapshot
error[RET504]: Unnecessary assignment to `D` before `return` statement
  --> src/mdtest_snippet.py:15:12
   |
15 |     return D  # snapshot: unnecessary-assign
   |            ^
help: Remove unnecessary assignment
   |
13 | def mavko_debari(P_kbar):
   -     D=0.4853881 + 3.6006116*P - 0.0117368*(P-1.3822)**2
   -     return D  # snapshot: unnecessary-assign
14 +     return 0.4853881 + 3.6006116*P - 0.0117368*(P-1.3822)**2
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
