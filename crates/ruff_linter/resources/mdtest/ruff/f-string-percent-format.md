# `f-string-percent-format` (`RUF073`)

```toml
target-version = "py315"
lint.select = ["RUF073"]
lint.preview = true
```

## Percent formatting of f-strings

Using the `%` formatting operator on an f-string is reported.

```py
name = "world"
banana = "banana"

# snapshot: f-string-percent-format
f"{banana}" % banana  # RUF073
```

```snapshot
error[RUF073]: `%` operator used on an f-string
 --> src/mdtest_snippet.py:5:1
  |
5 | f"{banana}" % banana  # RUF073
  | ^^^^^^^^^^^^^^^^^^^^
```

The same check applies whether or not the f-string interpolates a value or contains `%`
placeholders.

```py
# error: 1 [f-string-percent-format] "`%` operator used on an f-string"
f"hello %s" % "world"  # RUF073
# error: 1 [f-string-percent-format] "`%` operator used on an f-string"
f"hello %s %s" % (1, 2)  # RUF073
# error: 1 [f-string-percent-format] "`%` operator used on an f-string"
f"{name} %s" % "extra"  # RUF073
# error: 1 [f-string-percent-format] "`%` operator used on an f-string"
f"no placeholders" % banana  # RUF073
# error: 1 [f-string-percent-format] "`%` operator used on an f-string"
f"{'nested'} %s" % 42  # RUF073
```

Percent formatting ordinary strings and bytes is accepted.

```py
"hello %s" % "world"
"%s %s" % (1, 2)
"hello %s" % name
b"hello %s" % (name,)
```

F-strings without the `%` operator are accepted.

```py
f"hello {name}"
f"{banana}"
```

Numeric modulo is unrelated to string formatting.

```py
42 % 10
x = 100 % 3
```
