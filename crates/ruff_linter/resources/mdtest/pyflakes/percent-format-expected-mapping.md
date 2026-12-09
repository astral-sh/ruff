# `percent-format-expected-mapping` (`F502`)

```toml
target-version = "py315"
lint.select = ["F502"]
```

## Format operands

Named percent-format placeholders accept mappings, including a dictionary with unpacked entries.

```py
dog = {"bob": "bob"}

"%(bob)s" % dog
"%(bob)s" % {"bob": "bob"}
"%(bob)s" % {**{"bob": "bob"}}
```

Sequence and set displays cannot supply a named placeholder.

```py
# snapshot: percent-format-expected-mapping
"%(bob)s" % ["bob"]
# error: [percent-format-expected-mapping] "`%`-format string expected mapping but got sequence"
"%(bob)s" % ("bob",)
# error: [percent-format-expected-mapping] "`%`-format string expected mapping but got sequence"
"%(bob)s" % {"bob"}
# error: [percent-format-expected-mapping] "`%`-format string expected mapping but got sequence"
"%(bob)s" % [*["bob"]]
```

```snapshot
error[F502]: `%`-format string expected mapping but got sequence
 --> src/mdtest_snippet.py:7:1
  |
7 | "%(bob)s" % ["bob"]
  | ^^^^^^^^^^^^^^^^^^^
```

A dictionary comprehension is accepted, but list, generator, and set comprehensions are reported.

```py
"%(bob)s" % {"bob": "bob" for _ in range(1)}
# error: [percent-format-expected-mapping] "`%`-format string expected mapping but got sequence"
"%(bob)s" % ["bob" for _ in range(1)]
# error: [percent-format-expected-mapping] "`%`-format string expected mapping but got sequence"
"%(bob)s" % ("bob" for _ in range(1))
# error: [percent-format-expected-mapping] "`%`-format string expected mapping but got sequence"
"%(bob)s" % {"bob" for _ in range(1)}
```
