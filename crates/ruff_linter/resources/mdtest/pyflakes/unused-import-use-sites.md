# Imported names in expressions and control flow (`F401`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Expression uses

Reading, deleting, or assigning through an imported name counts as using that binding.

### Module name

```py
import fu

print(fu)
```

### Imported member

```py
from baz import fu

print(fu)
```

### Deletion

```py
import fu

del fu
```

### Relative package member

```py
from . import fu

assert fu
```

### Relative submodule member

```py
from .bar import fu

assert fu
```

### Parent package member

```py
from .. import fu

assert fu
```

### Aliased parent submodule member

```py
from ..bar import fu as baz

assert baz
```

### Chained attribute

```py
import fu

fu.bar.baz
```

### Slice of an attribute

```py
import fu

print(fu.bar[1:])
```

### Function call

```py
import fu

fu.bar()
```

### Assertion

```py
import fu

assert fu.bar
```

### Subscript

```py
import fu

fu.bar[1]
```

### Conjunction

```py
import fu

fu and False
```

### Disjunction

```py
import fu

fu or False
```

### Negation

```py
import fu

not fu.bar
```

### List element

```py
import fu

[fu]
```

### Tuple element

```py
import fu

(fu,)
```

### Dictionary key

```py
import fu

{fu: None}
```

### Dictionary value

```py
import fu

{1: fu}
```

### Attribute assignment

```py
import fu

fu.bar = 1
```

### Keyword argument

```py
import fu

fu.bar(stuff=fu)
```

### Assignment value

```py
import fu

bar = fu
```

### Augmented assignment value

```py
import fu

n = 0
n += fu
```

### Argument to exec

```py
import fu

exec("print(1)", fu.bar)
```

### Lambda body

```py
import fu

lambda: fu
```

### Slice step

```py
import fu

"meow"[::fu]
```

## Control flow

References in conditions, loop bodies, and exception-handling suites also use the import.

### If body

```py
import fu

if True:
    print(fu)
```

### If condition

```py
import fu

if fu:
    pass
```

### Elif condition

```py
import fu

if False:
    pass
elif fu:
    pass
```

### Else body

```py
import fu

if False:
    pass
else:
    print(fu)
```

### For body

```py
import fu

for bar in range(9):
    print(fu)
```

### For else suite

```py
import fu

for bar in range(10):
    pass
else:
    print(fu)
```

### Try body

```py
import fu

try:
    fu
except:
    pass
```

### Raised expression

```py
import fu

raise fu.bar
```

### Finally body

```py
import fu

try:
    pass
finally:
    fu
```

### Try before finally

```py
import fu

try:
    fu
finally:
    pass
```

### While body

```py
import fu

while 0:
    fu
```

### While condition

```py
import fu

while fu:
    pass
```

## Nested scopes and comprehensions

A reference in a nested scope or a comprehension can use the imported module.

### Function body

```py
import fu


def fun():
    print(fu)
```

### Return value

```py
import fu


def fun():
    return fu
```

### Class body

```py
import fu


class bar:
    bar = fu
```

### Base class

```py
import fu


class bar(object, fu.baz):
    pass
```

### Yield value

```py
import fu


def gen():
    yield fu
```

### Default argument

```py
import fu


def f(bar=fu):
    pass
```

### Comprehension element

```py
import fu

[fu for _ in range(1)]
```

### Comprehension filter

```py
import fu

[1 for _ in range(1) if fu]
```

### Generator element

```py
import fu

(fu for _ in range(1))
```

### Generator filter

```py
import fu

(1 for _ in range(1) if fu)
```
