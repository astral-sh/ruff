# `repeated-keyword-argument` (`PLE1132`)

```toml
target-version = "py315"
lint.select = ["PLE1132"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Keyword argument collisions

Explicit keyword arguments and unpacked dictionaries are accepted when their keys are distinct.

```py
def func(a=10, b=20, c=30):
    pass


func(a=11, b=21, c=31)
func(b=11, a=21, c=31)
func(c=11, a=21, b=31)
func(a=11, b=31, **{"c": 41})
func(a=11, **{"b": 21}, **{"c": 41})
func(a=11, **{"b": 21, "c": 41})
func(**{"b": 21, "c": 41})
func(**{"a": 11}, **{"b": 21}, **{"c": 41})
func(**{"a": 11, "b": 21, "c": 41})
```

Ruff reports a dictionary key that repeats an explicit keyword argument.

```py
# snapshot: repeated-keyword-argument
func(a=11, c=31, **{"c": 41})
```

```snapshot
error[PLE1132]: Repeated keyword argument: `c`
  --> src/mdtest_snippet.py:15:21
   |
15 | func(a=11, c=31, **{"c": 41})
   |                     ^^^
```

Each conflicting key is reported separately when one dictionary repeats several keywords.

```py
# error: 21 [repeated-keyword-argument] "Repeated keyword argument: `c`"
# error: 30 [repeated-keyword-argument] "Repeated keyword argument: `a`"
func(a=11, c=31, **{"c": 41, "a": 51})
# error: 27 [repeated-keyword-argument] "Repeated keyword argument: `b`"
# error: 36 [repeated-keyword-argument] "Repeated keyword argument: `c`"
# error: 45 [repeated-keyword-argument] "Repeated keyword argument: `a`"
func(a=11, b=21, c=31, **{"b": 22, "c": 41, "a": 51})
```

A collision across two unpacked dictionaries is reported too.

```py
# snapshot: repeated-keyword-argument
func(a=11, b=21, **{"c": 31}, **{"c": 32})
```

```snapshot
error[PLE1132]: Repeated keyword argument: `c`
  --> src/mdtest_snippet.py:24:34
   |
24 | func(a=11, b=21, **{"c": 31}, **{"c": 32})
   |                                  ^^^
```

Repeated keys within a single unpacked dictionary are also reported.

```py
# snapshot: repeated-keyword-argument
func(a=11, b=21, **{"c": 31, "c": 32})
```

```snapshot
error[PLE1132]: Repeated keyword argument: `c`
  --> src/mdtest_snippet.py:26:30
   |
26 | func(a=11, b=21, **{"c": 31, "c": 32})
   |                              ^^^
```

A dictionary key can conflict with an explicit argument that follows it.

```py
# snapshot: repeated-keyword-argument
func(**{"a": 11}, a=21)
```

```snapshot
error[PLE1132]: Repeated keyword argument: `a`
  --> src/mdtest_snippet.py:28:9
   |
28 | func(**{"a": 11}, a=21)
   |         ^^^
```

Duplicate explicit keywords are a syntax error rather than a diagnostic from this rule.

```py
func(a=11, a=21)
```
