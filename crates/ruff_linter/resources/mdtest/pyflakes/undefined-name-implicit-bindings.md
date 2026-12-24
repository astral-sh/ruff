# Implicit names and global bindings (`F821`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Names and implicit globals

Ruff reports unbound names and recognizes builtins and implicit module globals. `__module__` and
`__qualname__` are available in class bodies, but do not become globals in methods.

### Unbound name

```py
# snapshot: undefined-name
bar
```

```snapshot
error[F821]: Undefined name `bar`
 --> src/mdtest_snippet.py:2:1
  |
2 | bar
  | ^^^
```

### Builtin name

```py
range(10)
```

### WindowsError builtin

```py
WindowsError
```

### Module annotations dictionary

```py
__annotations__
```

### Warning registry

```py
__warningregistry__
```

### Module file path

```py
__file__
```

### Builtins module

```py
__builtins__
```

### Module name

```py
__name__
```

### `__module__`: at module scope

```py
# error: 1 [undefined-name] "Undefined name `__module__`"
__module__
```

### `__module__`: in a class body

```py
class Foo:
    __module__
```

### `__module__`: in a method

```py
class Foo:
    def bar(self):
        # error: 9 [undefined-name] "Undefined name `__module__`"
        __module__
```

### `__qualname__`: at module scope

```py
# error: 1 [undefined-name] "Undefined name `__qualname__`"
__qualname__
```

### `__qualname__`: in a class body

```py
class Foo:
    __qualname__
```

### `__qualname__`: in a method

```py
class Foo:
    def bar(self):
        # error: 9 [undefined-name] "Undefined name `__qualname__`"
        __qualname__
```

## Global declarations and later bindings

A global assignment can supply another function’s binding. A `global` declaration alone does not
define a name.

### Assignment before another function

```py
def a():
    global fu
    fu = 1


def b():
    fu
```

### Assignment after another function

```py
def c():
    bar


def b():
    global bar
    bar = 1
```

### Assignment in a nested function

Ruff does not yet discover global assignments inside nested functions.

```py
def c():
    # error: 5 [undefined-name] "Undefined name `bar`"
    bar


def d():
    def b():
        global bar
        bar = 1
```

### Multiple global assignments

```py
def a():
    global fu, bar
    fu = 1
    bar = 2


def b():
    fu
    bar
```

### Module-level global declaration

```py
global x


def foo():
    # error: 11 [undefined-name] "Undefined name `x`"
    print(x)
```

### Declaration of a different global

```py
def f1():
    # error: 5 [undefined-name] "Undefined name `s`"
    s


def f2():
    global m
```

### Global read in a nested function

```py
a = 1


def b():
    def c():
        a
```

### Later module binding

```py
class a:
    def b():
        fu


fu = 1
```

### Import after function definition

```py
def a():
    fu


import fu
```

### Assignment target

```py
fu = None
```

## Deleted names

An unconditional deletion can leave a name undefined. Conditional or loop deletions do not establish
that a later use is always unbound.

### Read after deletion

<!-- fmt:off -->

```py
# error: 15 [undefined-name] "Undefined name `a`"
a = 1; del a; a
```

<!-- fmt:on -->

### Deletion in a function

```py
a = 1


def f():
    global a
    del a


a
```

### Deleting an unbound name

```py
# snapshot: undefined-name
del a
```

```snapshot
error[F821]: Undefined name `a`
 --> src/mdtest_snippet.py:2:5
  |
2 | del a
  |     ^
```

### Conditional deletion

```py
context = None
test = True
if False:
    del test
assert test
```

### Deletion in an exception handler

```py
context = None
test = True
try:
    ...
except Exception:
    del test
else:
    assert test
```

### Deletion in a try else branch

```py
context = None
test = True
try:
    ...
except Exception:
    print(test)
else:
    del test
assert test
```

### Nested conditional deletion

```py
context = None
test = True
if False:
    with context():
        del test
assert test
```

### Deletion in a loop

```py
def test():
    foo = "bar"
    while False:
        del foo
    assert foo
```

### Reassignment in a loop condition

```py
def _worker():
    o = True
    while o is not True:
        del o
        o = False
```

### Nested loop deletion

```py
context = None


def _worker():
    o = True
    while o is not True:
        while True:
            with context():
                del o
        o = False
```

### Deleting the caught exception

```py
try:
    pass
except Exception as exc:
    del exc
```

### Name assigned in an exception handler

```py
try:
    raise ValueError("ve")
except ValueError as exc:
    e = exc
e
```

## Repeated deletion

Deleting a name a second time is reported because the first deletion removed its binding.

```py
def f():
    x = 1
    del x
    # snapshot: undefined-name
    del x
```

```snapshot
error[F821]: Undefined name `x`
 --> src/mdtest_snippet.py:5:9
  |
5 |     del x
  |         ^
```

## Exception handlers

An explicit `NameError` handler exempts a missing-name probe. Bare or broader handlers do not
receive that exemption.

### Explicit NameError handler

```py
try:
    socket_map
except NameError:
    socket_map = {}
```

### NameError in an exception tuple

```py
try:
    _memoryview.contiguous
except (NameError, AttributeError):
    raise RuntimeError("Python >= 3.3 is required")
```

### Bare exception handler

```py
try:
    # error: 5 [undefined-name] "Undefined name `socket_map`"
    socket_map
except:
    socket_map = {}
```

### Broad exception handler

```py
try:
    # error: 5 [undefined-name] "Undefined name `socket_map`"
    socket_map
except Exception:
    socket_map = {}
```

### Try else after a shadowing handler

A try statement’s `else` branch can still read the name assigned in its body.

```py
def f():
    try:
        x = 3
    except ImportError as x:
        print(x)
    else:
        print(x)
```

### If else after a shadowing handler

An `else` branch can use the loop variable even when another branch catches an exception with the
same name.

```py
def f():
    list = [1, 2, 3]

    for e in list:
        if e % 2 == 0:
            try:
                pass
            except Exception as e:
                print(e)
        else:
            print(e)
```

### Deletion after a shadowing handler

Deleting a name that was bound in the same scope before a shadowing exception handler matches
ordinary reads of that name. A second deletion or subsequent read after the deletion is still
reported as undefined.

```py
e = None
try:
    0 / 1
except Exception as e:
    print(e)
del e
# error: 5 [undefined-name] "Undefined name `e`"
del e
# error: 7 [undefined-name] "Undefined name `e`"
print(e)
```

Deleting in a `try` `else` branch or through an explicit `global` or `nonlocal` binding in the same
scope is also accepted.

```py
def try_else():
    try:
        x = 3
    except ImportError as x:
        print(x)
    else:
        del x


g = None


def delete_global():
    global g
    try:
        pass
    except Exception as g:
        print(g)
    del g


def outer():
    n = None

    def inner():
        nonlocal n
        try:
            pass
        except Exception as n:
            print(n)
        del n

    inner()
```

### Deletion after a handler without a local binding

Deleting the exception target is reported when there was no live binding in the same scope before
the handler, including when the shadowed binding lives in an enclosing scope or was only annotated.

```py
try:
    pass
except Exception as unbound_e:
    print(unbound_e)
# error: 5 [undefined-name] "Undefined name `unbound_e`"
del unbound_e


outer_e = None


def shadows_module():
    try:
        pass
    except Exception as outer_e:
        print(outer_e)
    # error: 9 [undefined-name] "Undefined name `outer_e`"
    del outer_e


deleted_e = None
del deleted_e
try:
    pass
except Exception as deleted_e:
    print(deleted_e)
# error: 5 [undefined-name] "Undefined name `deleted_e`"
del deleted_e


def annotated_only():
    ann_e: int
    try:
        pass
    except Exception as ann_e:
        print(ann_e)
    # error: 9 [undefined-name] "Undefined name `ann_e`"
    del ann_e
```
