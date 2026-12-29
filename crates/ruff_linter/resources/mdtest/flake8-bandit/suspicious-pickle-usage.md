# `suspicious-pickle-usage` (`S301`)

```toml
target-version = "py315"
lint.select = ["S301"]
```

## Calls

Calling a pickle deserializer is reported.

```py
import pickle

# snapshot: suspicious-pickle-usage
pickle.loads()
```

```snapshot
error[S301]: `pickle` and modules that wrap it can be unsafe when used to deserialize untrusted data, possible security issue
 --> src/mdtest_snippet.py:4:1
  |
4 | pickle.loads()
  | ^^^^^^^^^^^^^^
```

## Callback references

Stable accepts a reference to a pickle deserializer passed as a callback; preview reports it.

```py
import pickle

# https://github.com/astral-sh/ruff/issues/15522
# snapshot(preview): suspicious-pickle-usage
map(pickle.load, [])
```

```snapshot
error[S301]: `pickle` and modules that wrap it can be unsafe when used to deserialize untrusted data, possible security issue
 --> src/mdtest_snippet.py:5:5
  |
5 | map(pickle.load, [])
  |     ^^^^^^^^^^^
```

## References in preview

```toml
target-version = "py315"
lint.select = ["S301"]
lint.preview = true
```

Preview also reports references assigned to names.

```py
import pickle

# error: 7 [suspicious-pickle-usage]
foo = pickle.load
```
