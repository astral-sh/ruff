# `if-else-block-instead-of-dict-get` (`SIM401`)

```toml
target-version = "py315"
lint.select = ["SIM401"]
```

## Dictionary lookups with a fallback

An `if` that checks for a dictionary key and assigns either the indexed value or a fallback can be
replaced with `dict.get`. Both forms of the key check receive unsafe fixes.

```py
a_dict = {}

# snapshot: if-else-block-instead-of-dict-get
if key in a_dict:
    var = a_dict[key]
else:
    var = "default1"

# snapshot: if-else-block-instead-of-dict-get
if key not in a_dict:
    var = "default2"
else:
    var = a_dict[key]
```

```snapshot
error[SIM401]: Use `var = a_dict.get(key, "default1")` instead of an `if` block
 --> src/mdtest_snippet.py:4:1
  |
4 | / if key in a_dict:
5 | |     var = a_dict[key]
6 | | else:
7 | |     var = "default1"
  | |____________________^
help: Replace with `var = a_dict.get(key, "default1")`
  |
3 | # snapshot: if-else-block-instead-of-dict-get
  - if key in a_dict:
  -     var = a_dict[key]
  - else:
  -     var = "default1"
4 + var = a_dict.get(key, "default1")
5 |
  |
note: This is an unsafe fix and may change runtime behavior

error[SIM401]: Use `var = a_dict.get(key, "default2")` instead of an `if` block
  --> src/mdtest_snippet.py:10:1
   |
10 | / if key not in a_dict:
11 | |     var = "default2"
12 | | else:
13 | |     var = a_dict[key]
   | |_____________________^
help: Replace with `var = a_dict.get(key, "default2")`
   |
9  | # snapshot: if-else-block-instead-of-dict-get
   - if key not in a_dict:
   -     var = "default2"
   - else:
   -     var = a_dict[key]
10 + var = a_dict.get(key, "default2")
11 | # OK (default contains effect)
   |
note: This is an unsafe fix and may change runtime behavior
```

A fallback with possible effects is not suggested. A subscript used as the key can still be
rewritten, while a nested mapping whose type is not known to be a dictionary is left unchanged.

```py
# OK (default contains effect)
if key in a_dict:
    var = a_dict[key]
else:
    var = val1 + val2

# snapshot: if-else-block-instead-of-dict-get
if keys[idx] in a_dict:
    var = a_dict[keys[idx]]
else:
    var = "default"

dicts = {"key": a_dict}

# SIM401 (complex expression in dict)
if key in dicts[idx]:
    var = dicts[idx][key]
else:
    var = "default"
```

```snapshot
error[SIM401]: Use `var = a_dict.get(keys[idx], "default")` instead of an `if` block
  --> src/mdtest_snippet.py:21:1
   |
21 | / if keys[idx] in a_dict:
22 | |     var = a_dict[keys[idx]]
23 | | else:
24 | |     var = "default"
   | |___________________^
help: Replace with `var = a_dict.get(keys[idx], "default")`
   |
20 | # snapshot: if-else-block-instead-of-dict-get
   - if keys[idx] in a_dict:
   -     var = a_dict[keys[idx]]
   - else:
   -     var = "default"
21 + var = a_dict.get(keys[idx], "default")
22 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The assignment target may be a subscript. The maximum allowed replacement length also accounts for
non-ASCII text.

```py
# snapshot: if-else-block-instead-of-dict-get
if key in a_dict:
    vars[idx] = a_dict[key]
else:
    vars[idx] = "defaultß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789"
```

```snapshot
error[SIM401]: Use `vars[idx] = a_dict.get(key, "defaultß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789")` instead of an `if` block
  --> src/mdtest_snippet.py:34:1
   |
34 | / if key in a_dict:
35 | |     vars[idx] = a_dict[key]
36 | | else:
37 | |     vars[idx] = "defaultß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789"
   | |___________________________________________________________________________^
help: Replace with `vars[idx] = a_dict.get(key, "defaultß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789")`
   |
33 | # snapshot: if-else-block-instead-of-dict-get
   - if key in a_dict:
   -     vars[idx] = a_dict[key]
   - else:
   -     vars[idx] = "defaultß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789"
34 + vars[idx] = a_dict.get(key, "defaultß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789")
35 | if foo():
   |
note: This is an unsafe fix and may change runtime behavior
```

A matching inner `if` is reported inside an outer `else`.

```py
if foo():
    pass
else:
    # snapshot: if-else-block-instead-of-dict-get
    if key in a_dict:
        vars[idx] = a_dict[key]
    else:
        vars[idx] = "default"
```

```snapshot
error[SIM401]: Use `vars[idx] = a_dict.get(key, "default")` instead of an `if` block
  --> src/mdtest_snippet.py:42:5
   |
42 | /     if key in a_dict:
43 | |         vars[idx] = a_dict[key]
44 | |     else:
45 | |         vars[idx] = "default"
   | |_____________________________^
help: Replace with `vars[idx] = a_dict.get(key, "default")`
   |
41 |     # snapshot: if-else-block-instead-of-dict-get
   -     if key in a_dict:
   -         vars[idx] = a_dict[key]
   -     else:
   -         vars[idx] = "default"
42 +     vars[idx] = a_dict.get(key, "default")
43 | # OK (too long)
   |
note: This is an unsafe fix and may change runtime behavior
```

A replacement that is too long, a negated membership expression that does not use `not in`,
mismatched dictionaries or keys, and different assignment targets are not rewritten.

```py
# OK (too long)
if key in a_dict:
    vars[idx] = a_dict[key]
else:
    vars[idx] = "defaultß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß9💣2ℝ6789ß"

# OK (false negative)
if not key in a_dict:
    var = "default"
else:
    var = a_dict[key]

# OK (different dict)
if key in a_dict:
    var = other_dict[key]
else:
    var = "default"

# OK (different key)
if key in a_dict:
    var = a_dict[other_key]
else:
    var = "default"

# OK (different var)
if key in a_dict:
    var = a_dict[key]
else:
    other_var = "default"
```

Additional statements in either branch and defaults with possible effects prevent the rewrite. An
`elif` is also left unchanged.

```py
# OK (extra vars in body)
if key in a_dict:
    var = a_dict[key]
    var2 = value2
else:
    var = "default"

# OK (extra vars in orelse)
if key in a_dict:
    var = a_dict[key]
else:
    var2 = value2
    var = "default"

# OK (complex default value)
if key in a_dict:
    var = a_dict[key]
else:
    var = foo()

# OK (complex default value)
if key in a_dict:
    var = a_dict[key]
else:
    var = a_dict["fallback"]

# OK (false negative for elif)
if foo():
    pass
elif key in a_dict:
    vars[idx] = a_dict[key]
else:
    vars[idx] = "default"
```

Implementing dictionary-like methods does not make a custom class a known dictionary.

```py
class NotADictionary:
    def __init__(self):
        self._dict = {}

    def __getitem__(self, key):
        return self._dict[key]

    def __setitem__(self, key, value):
        self._dict[key] = value

    def __iter__(self):
        return self._dict.__iter__()


not_dict = NotADictionary()
not_dict["key"] = "value"

# OK (type `NotADictionary` is not a known dictionary type)
if "key" in not_dict:
    value = not_dict["key"]
else:
    value = None
```

The same unsafe transformation applies to conditional expressions; a fallback with possible
effects is still left unchanged.

```py
# snapshot: if-else-block-instead-of-dict-get
var = a_dict[key] if key in a_dict else "default3"

# snapshot: if-else-block-instead-of-dict-get
var = "default-1" if key not in a_dict else a_dict[key]

# OK (default contains effect)
var = a_dict[key] if key in a_dict else val1 + val2
```

```snapshot
error[SIM401]: Use `a_dict.get(key, "default3")` instead of an `if` block
   --> src/mdtest_snippet.py:131:7
    |
131 | var = a_dict[key] if key in a_dict else "default3"
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a_dict.get(key, "default3")`
    |
130 | # snapshot: if-else-block-instead-of-dict-get
    - var = a_dict[key] if key in a_dict else "default3"
131 + var = a_dict.get(key, "default3")
132 |
    |
note: This is an unsafe fix and may change runtime behavior

error[SIM401]: Use `a_dict.get(key, "default-1")` instead of an `if` block
   --> src/mdtest_snippet.py:134:7
    |
134 | var = "default-1" if key not in a_dict else a_dict[key]
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a_dict.get(key, "default-1")`
    |
133 | # snapshot: if-else-block-instead-of-dict-get
    - var = "default-1" if key not in a_dict else a_dict[key]
134 + var = a_dict.get(key, "default-1")
135 |
    |
note: This is an unsafe fix and may change runtime behavior
```

A lambda with literal parameter defaults is a valid fallback. A lambda whose defaults invoke a
function would be evaluated eagerly by `dict.get`, so those forms are not rewritten.

```py
# snapshot: if-else-block-instead-of-dict-get
if key in a_dict:
    var = a_dict[key]
else:
    var = lambda x=0, /, y=1, *, z=2: (x, y, z)

# OK: dict.get would evaluate the lambda's default even when the key exists.
if key in a_dict:
    var = a_dict[key]
else:
    var = lambda value=initialize(): value

# OK: positional-only defaults are also evaluated when the lambda is created.
if key in a_dict:
    var = a_dict[key]
else:
    var = lambda value=initialize(), /: value

# OK: keyword-only defaults can contain nested side effects.
if key in a_dict:
    var = a_dict[key]
else:
    var = lambda *, value=(initialize(),): value
```

```snapshot
error[SIM401]: Use `var = a_dict.get(key, lambda x=0, /, y=1, *, z=2: (x, y, z))` instead of an `if` block
   --> src/mdtest_snippet.py:139:1
    |
139 | / if key in a_dict:
140 | |     var = a_dict[key]
141 | | else:
142 | |     var = lambda x=0, /, y=1, *, z=2: (x, y, z)
    | |_______________________________________________^
help: Replace with `var = a_dict.get(key, lambda x=0, /, y=1, *, z=2: (x, y, z))`
    |
138 | # snapshot: if-else-block-instead-of-dict-get
    - if key in a_dict:
    -     var = a_dict[key]
    - else:
    -     var = lambda x=0, /, y=1, *, z=2: (x, y, z)
139 + var = a_dict.get(key, lambda x=0, /, y=1, *, z=2: (x, y, z))
140 |
    |
note: This is an unsafe fix and may change runtime behavior
```

## Unknown and subclassed dictionaries in conditional expressions

Like `if` statements, conditional expressions are only flagged when the target is known to be a
`dict`. In a `dict` subclass's own `get`, the rewrite would call itself.

```py
class Cache(dict):
    def get(self, key, default=None):
        return self[key] if key in self else default


def lookup(d, key):
    return d[key] if key in d else 0


def lookup_dict(d: dict, key):
    # snapshot: if-else-block-instead-of-dict-get
    return d[key] if key in d else 0
```

```snapshot
error[SIM401]: Use `d.get(key, 0)` instead of an `if` block
  --> src/mdtest_snippet.py:12:12
   |
12 |     return d[key] if key in d else 0
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `d.get(key, 0)`
   |
11 |     # snapshot: if-else-block-instead-of-dict-get
   -     return d[key] if key in d else 0
12 +     return d.get(key, 0)
   |
note: This is an unsafe fix and may change runtime behavior
```
