# `str-format-mixed-placeholder-numbering` (`F525`)

```toml
target-version = "py315"
lint.select = ["F525"]
```

## Format strings

Automatic and manual positional numbering cannot be mixed, regardless of which form appears first.

```py
# snapshot: str-format-mixed-placeholder-numbering
"{} {1}".format(1, 2)
# error: [str-format-mixed-placeholder-numbering] "`.format` string mixes automatic and manual numbering"
"{0} {}".format(1, 2)
```

```snapshot
error[F525]: `.format` string mixes automatic and manual numbering
 --> src/mdtest_snippet.py:2:1
  |
2 | "{} {1}".format(1, 2)
  | ^^^^^^^^^^^^^^^^^^^^^
```
