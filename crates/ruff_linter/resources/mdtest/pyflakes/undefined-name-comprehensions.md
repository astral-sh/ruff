# Names in comprehensions and loops (`F821`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Comprehension and generator bindings

A comprehension’s target is available inside that comprehension, but does not escape it. A nested
generator cannot use another generator’s target outside its scope.

### List comprehension binding

```py
[a for a in range(10) if a]
```

### Comprehension name outside its scope

```py
[a for a in range(10)]
# error: 1 [undefined-name] "Undefined name `a`"
a
```

### Generator binding

```py
(a for a in [1, 2, 3] if a)
```

### Nested generator binding

```py
(b for b in (a for a in [1, 2, 3] if a) if b)
```

### Outer name in the inner filter

```py
# error: 38 [undefined-name] "Undefined name `b`"
(b for b in (a for a in [1, 2, 3] if b) if b)
```

### Inner name in the outer filter

```py
# error: 44 [undefined-name] "Undefined name `a`"
(b for b in (a for a in [1, 2, 3] if a) if a)
```

## Class comprehensions

The first iterator can use a class-body binding; the element, filter, and later iterators resolve in
the comprehension’s scope.

### First iterator in generator and list expressions

```py
class A:
    T = range(10)

    Z = (x for x in T)
    L = [x for x in T]
    B = dict((i, str(i)) for i in T)
```

### First iterator in set and dictionary comprehensions

```py
class A:
    T = range(10)

    X = {x for x in T}
    Y = {x: x for x in T}
```

### Element and later iterators

```py
class A:
    T = 1

    # In each case, `T` is undefined. Only the first `iter` uses the class scope.
    # snapshot: undefined-name
    X = (T for x in range(10))
    # error: 34 [undefined-name] "Undefined name `T`"
    Y = [x for x in range(10) if T]
    # error: 40 [undefined-name] "Undefined name `T`"
    Z = [x for x in range(10) for y in T]
```

```snapshot
error[F821]: Undefined name `T`
 --> src/mdtest_snippet.py:6:10
  |
6 |     X = (T for x in range(10))
  |          ^
```

### Nested class comprehension iterator

```py
class A:
    T = range(10)

    Z = (x for x in (a for a in T))
```

## Lambdas and loop iterators

A lambda can capture a comprehension target. An unbound name remains an error, including in the
expression evaluated before a loop target is bound.

### Comprehension name inside a lambda

```py
{lambda: id(x) for x in range(10)}
```

### Generator name inside a lambda

```py
any(lambda: id(x) for x in range(10))
```

### Unbound name inside a comprehension lambda

```py
# error: 13 [undefined-name] "Undefined name `y`"
{lambda: id(y) for x in range(10)}
```

### Unbound name inside a generator lambda

```py
# error: 16 [undefined-name] "Undefined name `y`"
any(lambda: id(y) for x in range(10))
```

### For statement

```py
# error: 16 [undefined-name] "Undefined name `i`"
for i in range(i):
    print(i)
```

### List comprehension

```py
# error: 20 [undefined-name] "Undefined name `i`"
[42 for i in range(i)]
```

### Generator expression

```py
# error: 20 [undefined-name] "Undefined name `i`"
(42 for i in range(i))
```
