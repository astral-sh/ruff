# Unknown argument diagnostics

If a non-union callable is called with a parameter that doesn't match any parameter from the
signature, we add a subdiagnostic showing where the callable was defined. We don't do this for
unions as we currently emit a separate diagnostic for each element of the union; having a
sub-diagnostic for each element would probably be too verbose for it to be worth it.

`module.py`:

```py
def f(a, b, c=42): ...
def g(a, b): ...

class Foo:
    def method(self, a, b): ...
```

`main.py`:

```py
from module import f, g, Foo

f(a=1, b=2, c=3, d=42)  # snapshot: unknown-argument

def coinflip() -> bool:
    return True

h = f if coinflip() else g

# snapshot: unknown-argument
# snapshot: unknown-argument
h(a=1, b=2, d=42)

Foo().method(a=1, b=2, c=3)  # snapshot: unknown-argument
```

```snapshot
error[unknown-argument]: Argument `d` does not match any known parameter of function `f`
 --> src/main.py:3:18
  |
3 | f(a=1, b=2, c=3, d=42)  # snapshot: unknown-argument
  |                  ^^^^
info: Function signature here
 --> src/module.py:1:5
  |
1 | def f(a, b, c=42): ...
  |     ^^^^^^^^^^^^^


error[unknown-argument]: Argument `d` does not match any known parameter of function `f`
  --> src/main.py:12:13
   |
12 | h(a=1, b=2, d=42)
   |             ^^^^
info: Union variant `def f(a, b, c=42) -> Unknown` is incompatible with this call site
info: Attempted to call union type `(def f(a, b, c=42) -> Unknown) | (def g(a, b) -> Unknown)`


error[unknown-argument]: Argument `d` does not match any known parameter of function `g`
  --> src/main.py:12:13
   |
12 | h(a=1, b=2, d=42)
   |             ^^^^
info: Union variant `def g(a, b) -> Unknown` is incompatible with this call site
info: Attempted to call union type `(def f(a, b, c=42) -> Unknown) | (def g(a, b) -> Unknown)`


error[unknown-argument]: Argument `c` does not match any known parameter of bound method `Foo.method`
  --> src/main.py:14:24
   |
14 | Foo().method(a=1, b=2, c=3)  # snapshot: unknown-argument
   |                        ^^^
info: Method signature here
 --> src/module.py:5:9
  |
5 |     def method(self, a, b): ...
  |         ^^^^^^^^^^^^^^^^^^
```
