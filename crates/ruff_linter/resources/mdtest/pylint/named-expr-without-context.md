# `named-expr-without-context` (`PLW0131`)

```toml
target-version = "py315"
lint.select = ["PLW0131"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Standalone assignment expressions

Ruff reports assignment expressions used as standalone statements, including inside a conditional or class body.

```py
# snapshot: named-expr-without-context
(a := 42)
if True:
    # error: 6 [named-expr-without-context] "Named expression used without context"
    (b := 1)


class Foo:
    # error: 6 [named-expr-without-context] "Named expression used without context"
    (c := 1)
```

```snapshot
error[PLW0131]: Named expression used without context
 --> src/mdtest_snippet.py:2:2
  |
2 | (a := 42)
  |  ^^^^^^^
```

An assignment expression used by a condition, comparison, or assignment is accepted.

```py
if a := 42:
    print("Success")

a = 0
while (a := a + 1) < 10:
    print("Correct")

a = (b := 1)
```
