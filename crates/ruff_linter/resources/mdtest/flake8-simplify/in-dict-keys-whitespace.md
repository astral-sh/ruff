# `in-dict-keys` (`SIM118`) fix whitespace

```toml
target-version = "py315"
lint.select = ["SIM118"]
```

## Removing a continued `.keys()` call

The iterator spans several lines. Removing `.keys()` preserves the indentation of its former line.

<!-- fmt:off -->

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7200
# snapshot: in-dict-keys
for key in (
    self.experiment.surveys[0]
        .stations[0]
        .keys()
):
    continue
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
 --> src/mdtest_snippet.py:3:5
  |
3 |   for key in (
  |  _____^
4 | |     self.experiment.surveys[0]
5 | |         .stations[0]
6 | |         .keys()
7 | | ):
  | |_^
help: Remove `.keys()`
  |
5 |         .stations[0]
  -         .keys()
6 +         
7 | ):
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
