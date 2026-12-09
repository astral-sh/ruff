# `delattr-with-constant` (`B043`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["B043"]
```

## Constant attribute names

A constant attribute name can be deleted directly. Names with underscores or digits are valid Python identifiers, and raw string prefixes do not become part of the attribute name.

```py
# snapshot: delattr-with-constant
delattr(foo, "bar")
# error: 1 [delattr-with-constant] "Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion."
delattr(foo, "_123abc")
# snapshot: delattr-with-constant
delattr(foo, "__123abc__")
# error: 1 [delattr-with-constant] "Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion."
delattr(foo, "abc123")
```

```snapshot
error[B043]: Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion.
 --> src/mdtest_snippet.py:2:1
  |
2 | delattr(foo, "bar")
  | ^^^^^^^^^^^^^^^^^^^
help: Replace `delattr` with `del` statement
  |
1 | # snapshot: delattr-with-constant
  - delattr(foo, "bar")
2 + del foo.bar
3 | # error: 1 [delattr-with-constant] "Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion."
  |


error[B043]: Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion.
 --> src/mdtest_snippet.py:6:1
  |
6 | delattr(foo, "__123abc__")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `delattr` with `del` statement
  |
5 | # snapshot: delattr-with-constant
  - delattr(foo, "__123abc__")
6 + del foo.__123abc__
7 | # error: 1 [delattr-with-constant] "Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion."
  |
```

```py
# snapshot: delattr-with-constant
delattr(foo, r"abc123")
```

```snapshot
error[B043]: Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion.
  --> src/mdtest_snippet.py:10:1
   |
10 | delattr(foo, r"abc123")
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `delattr` with `del` statement
   |
9  | # snapshot: delattr-with-constant
   - delattr(foo, r"abc123")
10 + del foo.abc123
   |
```

## Accepted calls

Dynamic names, invalid identifiers, private names subject to name mangling, and calls whose result is used are accepted.

```py
delattr(foo, bar)
delattr(foo, "bar{foo}".format(foo="a"))
delattr(foo, "123abc")
delattr(foo, "__123abc")
delattr(foo, r"123\abc")
delattr(foo, "except")
_ = lambda x: delattr(x, "bar")
if delattr(x, "bar"):
    pass
```

## Unsafe rewrites

A non-NFKC-normalized name may resolve to a different attribute in dot syntax. Removing a comment from the call is also unsafe.

```py
# snapshot: delattr-with-constant
delattr(foo, "\u017f")
```

```snapshot
error[B043]: Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion.
 --> src/mdtest_snippet.py:2:1
  |
2 | delattr(foo, "\u017f")
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `delattr` with `del` statement
  |
1 | # snapshot: delattr-with-constant
  - delattr(foo, "\u017f")
2 + del foo.ſ
3 | # snapshot: delattr-with-constant
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: delattr-with-constant
delattr(
    obj,
    # text
    "foo",
)
```

```snapshot
error[B043]: Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion.
 --> src/mdtest_snippet.py:4:1
  |
4 | / delattr(
5 | |     obj,
6 | |     # text
7 | |     "foo",
8 | | )
  | |_^
help: Replace `delattr` with `del` statement
  |
3 | # snapshot: delattr-with-constant
  - delattr(
  -     obj,
  -     # text
  -     "foo",
  - )
4 + del obj.foo
  |
note: This is an unsafe fix and may change runtime behavior
```

## Qualified builtin

The qualified builtin can be rewritten to the same `del` statement.

```py
import builtins

# snapshot: delattr-with-constant
builtins.delattr(foo, "bar")
```

```snapshot
error[B043]: Do not call `delattr` with a constant attribute value. It is not any safer than normal property deletion.
 --> src/mdtest_snippet.py:4:1
  |
4 | builtins.delattr(foo, "bar")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `delattr` with `del` statement
  |
3 | # snapshot: delattr-with-constant
  - builtins.delattr(foo, "bar")
4 + del foo.bar
  |
```

## Starred and extra arguments

Calls with starred positional arguments or extra keyword arguments are accepted. The extra arguments can have side effects ([#28732](https://github.com/astral-sh/ruff/issues/28732)).

```py
delattr(*foo, "bar")
```

```py
delattr(1, "real", extra=0)
delattr(1, "real", **(events.append("kw") or {}))
```
