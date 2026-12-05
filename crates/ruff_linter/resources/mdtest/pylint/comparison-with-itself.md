# `comparison-with-itself` (`PLR0124`)

```toml
target-version = "py315"
lint.select = ["PLR0124"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Equivalent operands

Comparing a name with itself is reported across equality and ordering operators.

```py
# snapshot: comparison-with-itself
foo == foo

# error: 1 [comparison-with-itself] "Name compared with itself, consider replacing `foo != foo`"
foo != foo

# error: 1 [comparison-with-itself] "Name compared with itself, consider replacing `foo > foo`"
foo > foo

# snapshot: comparison-with-itself
foo >= foo

# error: 1 [comparison-with-itself] "Name compared with itself, consider replacing `foo < foo`"
foo < foo

# error: 1 [comparison-with-itself] "Name compared with itself, consider replacing `foo <= foo`"
foo <= foo
```

```snapshot
error[PLR0124]: Name compared with itself, consider replacing `foo == foo`
 --> src/mdtest_snippet.py:2:1
  |
2 | foo == foo
  | ^^^


error[PLR0124]: Name compared with itself, consider replacing `foo >= foo`
  --> src/mdtest_snippet.py:11:1
   |
11 | foo >= foo
   | ^^^
```

Identity and membership comparisons are reported too.

```py
# error: 1 [comparison-with-itself] "Name compared with itself, consider replacing `foo is foo`"
foo is foo

# snapshot: comparison-with-itself
foo is not foo

# error: 1 [comparison-with-itself] "Name compared with itself, consider replacing `foo in foo`"
foo in foo

# snapshot: comparison-with-itself
foo not in foo
```

```snapshot
error[PLR0124]: Name compared with itself, consider replacing `foo is not foo`
  --> src/mdtest_snippet.py:22:1
   |
22 | foo is not foo
   | ^^^


error[PLR0124]: Name compared with itself, consider replacing `foo not in foo`
  --> src/mdtest_snippet.py:28:1
   |
28 | foo not in foo
   | ^^^
```

Ruff recognizes repeated `id` and `len` calls with the same single argument.

```py
# snapshot: comparison-with-itself
id(foo) == id(foo)

# snapshot: comparison-with-itself
len(foo) == len(foo)
```

```snapshot
error[PLR0124]: Name compared with itself, consider replacing `id(foo) == id(foo)`
  --> src/mdtest_snippet.py:30:1
   |
30 | id(foo) == id(foo)
   | ^^^^^^^


error[PLR0124]: Name compared with itself, consider replacing `len(foo) == len(foo)`
  --> src/mdtest_snippet.py:33:1
   |
33 | len(foo) == len(foo)
   | ^^^^^^^^
```

Different operands and equal literal constants do not trigger this rule.

```py
"foo" == "foo"  # This is flagged by `comparison-of-constant` instead.

foo == "foo"

foo == bar

foo != bar

foo > bar

foo >= bar

foo < bar

foo <= bar

foo is bar

foo is not bar

foo in bar

foo not in bar
```

Different calls or arguments are accepted, as are `id` calls with extra arguments.

```py
x(foo) == y(foo)

id(foo) == id(bar)

id(foo, bar) == id(foo, bar)

id(foo, bar=1) == id(foo, bar=1)
```
