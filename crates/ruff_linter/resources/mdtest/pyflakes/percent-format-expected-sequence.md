# `percent-format-expected-sequence` (`F503`)

```toml
target-version = "py315"
lint.select = ["F503"]
```

## Format operands

A single positional placeholder accepts any of these operands.

```py
dog = {"bob": "bob"}

"%s" % dog
"%s" % {"bob": "bob"}
"%s" % {**{"bob": "bob"}}
"%s" % ["bob"]
"%s" % ("bob",)
"%s" % {"bob"}
"%s" % [*["bob"]]
"%s" % {"bob": "bob" for _ in range(1)}
"%s" % ["bob" for _ in range(1)]
"%s" % ("bob" for _ in range(1))
"%s" % {"bob" for _ in range(1)}
```

For multiple placeholders, Ruff reports dictionary displays and comprehensions. It does not infer
the type of `dog` or report the other operand forms under this rule.

```py
"%s %s" % dog
# snapshot: percent-format-expected-sequence
"%s %s" % {"bob": "bob"}
# error: [percent-format-expected-sequence] "`%`-format string expected sequence but got mapping"
"%s %s" % {**{"bob": "bob"}}
"%s %s" % ["bob"]
"%s %s" % ("bob",)
"%s %s" % {"bob"}
"%s %s" % [*["bob"]]
# error: [percent-format-expected-sequence] "`%`-format string expected sequence but got mapping"
"%s %s" % {"bob": "bob" for _ in range(1)}
"%s %s" % ["bob" for _ in range(1)]
"%s %s" % ("bob" for _ in range(1))
"%s %s" % {"bob" for _ in range(1)}
```

```snapshot
error[F503]: `%`-format string expected sequence but got mapping
  --> src/mdtest_snippet.py:16:1
   |
16 | "%s %s" % {"bob": "bob"}
   | ^^^^^^^^^^^^^^^^^^^^^^^^
```
