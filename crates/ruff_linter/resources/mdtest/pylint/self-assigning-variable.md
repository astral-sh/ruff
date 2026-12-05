# `self-assigning-variable` (`PLW0127`)

```toml
target-version = "py315"
lint.select = ["PLW0127"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Assignment target and value pairs

Ruff reports assigning a variable to itself.

```py
foo = 1
bar = 2
baz = 3

# snapshot: self-assigning-variable
foo = foo
# error: 1 [self-assigning-variable] "Self-assignment of variable `bar`"
bar = bar
```

```snapshot
error[PLW0127]: Self-assignment of variable `foo`
 --> src/mdtest_snippet.py:6:1
  |
6 | foo = foo
  | ^^^
```

Each matching target/value pair in tuple destructuring is checked.

```py
# error: 1 [self-assigning-variable] "Self-assignment of variable `foo`"
# snapshot: self-assigning-variable
foo, bar = foo, bar
# error: 1 [self-assigning-variable] "Self-assignment of variable `bar`"
# error: 6 [self-assigning-variable] "Self-assignment of variable `foo`"
bar, foo = bar, foo
# error: 2 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `bar`"
(foo, bar) = (foo, bar)
# error: 2 [self-assigning-variable] "Self-assignment of variable `bar`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `foo`"
(bar, foo) = (bar, foo)
```

```snapshot
error[PLW0127]: Self-assignment of variable `bar`
  --> src/mdtest_snippet.py:11:6
   |
11 | foo, bar = foo, bar
   |      ^^^
```

The comparison follows corresponding positions in nested tuples.

```py
# error: 1 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `bar`"
# snapshot: self-assigning-variable
foo, (bar, baz) = foo, (bar, baz)
# error: 1 [self-assigning-variable] "Self-assignment of variable `bar`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 12 [self-assigning-variable] "Self-assignment of variable `baz`"
bar, (foo, baz) = bar, (foo, baz)
# error: 2 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `bar`"
# error: 13 [self-assigning-variable] "Self-assignment of variable `baz`"
(foo, bar), baz = (foo, bar), baz
# error: 2 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 8 [self-assigning-variable] "Self-assignment of variable `bar`"
# error: 13 [self-assigning-variable] "Self-assignment of variable `baz`"
(foo, (bar, baz)) = (foo, (bar, baz))
```

```snapshot
error[PLW0127]: Self-assignment of variable `baz`
  --> src/mdtest_snippet.py:24:12
   |
24 | foo, (bar, baz) = foo, (bar, baz)
   |            ^^^
```

Only the self-assigned part of a partially matching tuple is reported.

```py
# snapshot: self-assigning-variable
foo, bar = foo, 1
# error: 1 [self-assigning-variable] "Self-assignment of variable `bar`"
bar, foo = bar, 1
# error: 2 [self-assigning-variable] "Self-assignment of variable `foo`"
(foo, bar) = (foo, 1)
# error: 2 [self-assigning-variable] "Self-assignment of variable `bar`"
(bar, foo) = (bar, 1)
```

```snapshot
error[PLW0127]: Self-assignment of variable `foo`
  --> src/mdtest_snippet.py:38:1
   |
38 | foo, bar = foo, 1
   | ^^^
```

Partial matches inside nested tuples are checked recursively.

```py
# error: 1 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `bar`"
foo, (bar, baz) = foo, (bar, 1)
# error: 1 [self-assigning-variable] "Self-assignment of variable `bar`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `foo`"
bar, (foo, baz) = bar, (foo, 1)
# error: 2 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `bar`"
(foo, bar), baz = (foo, bar), 1
# error: 2 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 8 [self-assigning-variable] "Self-assignment of variable `bar`"
(foo, (bar, baz)) = (foo, (bar, 1))
```

Annotated assignments are checked too.

```py
# snapshot: self-assigning-variable
foo: int = foo
# error: 1 [self-assigning-variable] "Self-assignment of variable `bar`"
bar: int = bar
```

```snapshot
error[PLW0127]: Self-assignment of variable `foo`
  --> src/mdtest_snippet.py:58:1
   |
58 | foo: int = foo
   | ^^^
```

The rule also checks matching targets in chained assignments.

```py
# snapshot: self-assigning-variable
foo = foo = bar
# snapshot: self-assigning-variable
# error: 7 [self-assigning-variable] "Self-assignment of variable `bar`"
(foo, bar) = (foo, bar) = baz
# error: 2 [self-assigning-variable] "Self-assignment of variable `foo`"
# error: 7 [self-assigning-variable] "Self-assignment of variable `bar`"
(foo, bar) = baz = (foo, bar) = 1
```

```snapshot
error[PLW0127]: Self-assignment of variable `foo`
  --> src/mdtest_snippet.py:62:1
   |
62 | foo = foo = bar
   | ^^^


error[PLW0127]: Self-assignment of variable `foo`
  --> src/mdtest_snippet.py:65:2
   |
65 | (foo, bar) = (foo, bar) = baz
   |  ^^^
```

Assignments from a different variable or value, including swapped tuple elements, are accepted.

```py
foo = bar
bar = foo
foo, bar = bar, foo
foo, bar = bar, foo
(foo, bar) = (bar, foo)
foo, bar = bar, 1
bar, foo = foo, 1
foo: int = bar
bar: int = 1
```

A class-body assignment can bind a name from the enclosing module rather than assign the class
binding to itself.

```py
class Foo:
    foo = foo
    bar = bar
```
