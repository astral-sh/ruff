# Constant attribute names (`B009`, `B010`)

```toml
target-version = "py315"
lint.select = ["B009", "B010"]
```

## Reading an attribute

We can replace `getattr` with attribute access when we know the attribute name and the call
doesn't supply a default. The name has to be a valid identifier and can't be a keyword. We also
avoid names like `__123abc` that are subject to name mangling inside a class.

```py
getattr(foo, bar)
getattr(foo, "bar", None)
getattr(foo, "bar{foo}".format(foo="a"), None)
getattr(foo, "bar{foo}".format(foo="a"))
getattr(foo, bar, None)
getattr(foo, "123abc")
getattr(foo, r"123\abc")
getattr(foo, "except")
getattr(foo, "__123abc")
```

A leading underscore is fine, as are two leading underscores if the name also ends in two
underscores.

```py
# snapshot: getattr-with-constant
getattr(foo, "bar")
# snapshot: getattr-with-constant
getattr(foo, "_123abc")
# snapshot: getattr-with-constant
getattr(foo, "__123abc__")
# snapshot: getattr-with-constant
getattr(foo, "abc123")
# snapshot: getattr-with-constant
getattr(foo, r"abc123")
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:11:1
   |
11 | getattr(foo, "bar")
   | ^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
10 | # snapshot: getattr-with-constant
   - getattr(foo, "bar")
11 + foo.bar
12 | # snapshot: getattr-with-constant
   |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:13:1
   |
13 | getattr(foo, "_123abc")
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
12 | # snapshot: getattr-with-constant
   - getattr(foo, "_123abc")
13 + foo._123abc
14 | # snapshot: getattr-with-constant
   |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:15:1
   |
15 | getattr(foo, "__123abc__")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
14 | # snapshot: getattr-with-constant
   - getattr(foo, "__123abc__")
15 + foo.__123abc__
16 | # snapshot: getattr-with-constant
   |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:17:1
   |
17 | getattr(foo, "abc123")
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
16 | # snapshot: getattr-with-constant
   - getattr(foo, "abc123")
17 + foo.abc123
18 | # snapshot: getattr-with-constant
   |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:19:1
   |
19 | getattr(foo, r"abc123")
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
18 | # snapshot: getattr-with-constant
   - getattr(foo, r"abc123")
19 + foo.abc123
20 | # snapshot: getattr-with-constant
   |
```

An attribute access is an expression, so it can appear in a lambda body or an `if` condition.

```py
# snapshot: getattr-with-constant
_ = lambda x: getattr(x, "bar")
# snapshot: getattr-with-constant
if getattr(x, "bar"):
    pass
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:21:15
   |
21 | _ = lambda x: getattr(x, "bar")
   |               ^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
20 | # snapshot: getattr-with-constant
   - _ = lambda x: getattr(x, "bar")
21 + _ = lambda x: x.bar
22 | # snapshot: getattr-with-constant
   |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:23:4
   |
23 | if getattr(x, "bar"):
   |    ^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
22 | # snapshot: getattr-with-constant
   - if getattr(x, "bar"):
23 + if x.bar:
24 |     pass
   |
```

## Parentheses around the object

In `1.real`, the dot would be part of the number. We put parentheses around the integer so
that `.real` is parsed as an attribute access.

```py
# snapshot: getattr-with-constant
getattr(1, "real")
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:2:1
  |
2 | getattr(1, "real")
  | ^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
  |
1 | # snapshot: getattr-with-constant
  - getattr(1, "real")
2 + (1).real
3 | # snapshot: getattr-with-constant
  |
```

If the float already ends in a dot, we keep it inside the parentheses. The second dot belongs
to the attribute access.

<!-- fmt:off -->

```py
# snapshot: getattr-with-constant
getattr(1., "real")
```

<!-- fmt:on -->

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:4:1
  |
4 | getattr(1., "real")
  | ^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
  |
3 | # snapshot: getattr-with-constant
  - getattr(1., "real")
4 + (1.).real
5 | # snapshot: getattr-with-constant
  |
```

We also parenthesize other numeric literals and booleans, even when the attribute access would
be unambiguous without parentheses.

```py
# snapshot: getattr-with-constant
getattr(1.0, "real")
# snapshot: getattr-with-constant
getattr(1j, "real")
# snapshot: getattr-with-constant
getattr(True, "real")
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:6:1
  |
6 | getattr(1.0, "real")
  | ^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
  |
5 | # snapshot: getattr-with-constant
  - getattr(1.0, "real")
6 + (1.0).real
7 | # snapshot: getattr-with-constant
  |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:8:1
  |
8 | getattr(1j, "real")
  | ^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
  |
7 | # snapshot: getattr-with-constant
  - getattr(1j, "real")
8 + (1j).real
9 | # snapshot: getattr-with-constant
  |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:10:1
   |
10 | getattr(True, "real")
   | ^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
9  | # snapshot: getattr-with-constant
   - getattr(True, "real")
10 + (True).real
11 | # snapshot: getattr-with-constant
   |
```

For an assignment expression or a sum, the parentheses make `.real` apply to the whole
expression.

```py
# snapshot: getattr-with-constant
getattr(x := 1, "real")
# snapshot: getattr-with-constant
getattr(x + y, "real")
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:12:1
   |
12 | getattr(x := 1, "real")
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
11 | # snapshot: getattr-with-constant
   - getattr(x := 1, "real")
12 + (x := 1).real
13 | # snapshot: getattr-with-constant
   |

error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:14:1
   |
14 | getattr(x + y, "real")
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
13 | # snapshot: getattr-with-constant
   - getattr(x + y, "real")
14 + (x + y).real
15 | # snapshot: getattr-with-constant
   |
```

The call lets us split two adjacent string literals across lines. We keep parentheses around
them so they still form a single string after the fix.

<!-- fmt:off -->

```py
# snapshot: getattr-with-constant
getattr("foo"
        "bar", "real")
```

<!-- fmt:on -->

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:16:1
   |
16 | / getattr("foo"
17 | |         "bar", "real")
   | |______________________^
help: Replace `getattr` with attribute access
   |
15 | # snapshot: getattr-with-constant
   - getattr("foo"
   -         "bar", "real")
16 + ("foo"
17 +         "bar").real
   |
```

## Writing an attribute

The same restrictions on the name apply to `setattr`.

```py
setattr(foo, bar, None)
setattr(foo, "bar{foo}".format(foo="a"), None)
setattr(foo, "123abc", None)
setattr(foo, "__123abc", None)
setattr(foo, r"123\abc", None)
setattr(foo, "except", None)
```

An assignment is a statement, so we can't use it in place of the call in either expression.

```py
_ = lambda x: setattr(x, "bar", 1)
if setattr(x, "bar", 1):
    pass
```

We can replace a standalone call, including one that assigns to an attribute of `foo.bar`.

```py
# snapshot: setattr-with-constant
setattr(foo, "bar", None)
# snapshot: setattr-with-constant
setattr(foo, "_123abc", None)
# snapshot: setattr-with-constant
setattr(foo, "__123abc__", None)
# snapshot: setattr-with-constant
setattr(foo, "abc123", None)
# snapshot: setattr-with-constant
setattr(foo, r"abc123", None)
# snapshot: setattr-with-constant
setattr(foo.bar, r"baz", None)
```

```snapshot
error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:11:1
   |
11 | setattr(foo, "bar", None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
   |
10 | # snapshot: setattr-with-constant
   - setattr(foo, "bar", None)
11 + foo.bar = None
12 | # snapshot: setattr-with-constant
   |

error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:13:1
   |
13 | setattr(foo, "_123abc", None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
   |
12 | # snapshot: setattr-with-constant
   - setattr(foo, "_123abc", None)
13 + foo._123abc = None
14 | # snapshot: setattr-with-constant
   |

error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:15:1
   |
15 | setattr(foo, "__123abc__", None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
   |
14 | # snapshot: setattr-with-constant
   - setattr(foo, "__123abc__", None)
15 + foo.__123abc__ = None
16 | # snapshot: setattr-with-constant
   |

error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:17:1
   |
17 | setattr(foo, "abc123", None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
   |
16 | # snapshot: setattr-with-constant
   - setattr(foo, "abc123", None)
17 + foo.abc123 = None
18 | # snapshot: setattr-with-constant
   |

error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:19:1
   |
19 | setattr(foo, r"abc123", None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
   |
18 | # snapshot: setattr-with-constant
   - setattr(foo, r"abc123", None)
19 + foo.abc123 = None
20 | # snapshot: setattr-with-constant
   |

error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:21:1
   |
21 | setattr(foo.bar, r"baz", None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
   |
20 | # snapshot: setattr-with-constant
   - setattr(foo.bar, r"baz", None)
21 + foo.bar.baz = None
   |
```

## Parenthesized calls

We remove the parentheses around the call because `(foo.bar = None)` is invalid syntax.

```py
# snapshot: setattr-with-constant
(setattr(foo, "bar", None))
```

```snapshot
error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:2:2
  |
2 | (setattr(foo, "bar", None))
  |  ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
  |
1 | # snapshot: setattr-with-constant
  - (setattr(foo, "bar", None))
2 + foo.bar = None
3 | # snapshot: setattr-with-constant
  |
```

If the call is wrapped in two pairs of parentheses, we have to remove both.

<!-- fmt:off -->

```py
# snapshot: setattr-with-constant
((setattr(foo, "bar", None)))
```

<!-- fmt:on -->

```snapshot
error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:4:3
  |
4 | ((setattr(foo, "bar", None)))
  |   ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
  |
3 | # snapshot: setattr-with-constant
  - ((setattr(foo, "bar", None)))
4 + foo.bar = None
5 | (
  |
```

Here the snapshot comment is outside the call but inside the parentheses. Replacing the
whole statement would delete the comment, so the fix is unsafe.

```py
(
    setattr(foo, "bar", None)  # snapshot: setattr-with-constant
)
```

```snapshot
error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:6:5
  |
6 |     setattr(foo, "bar", None)  # snapshot: setattr-with-constant
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
  |
4 | ((setattr(foo, "bar", None)))
  - (
  -     setattr(foo, "bar", None)  # snapshot: setattr-with-constant
  - )
5 + foo.bar = None
  |
note: This is an unsafe fix and may change runtime behavior
```

## Preserving the surrounding syntax

There's no space before `is` in the input. We need to
[insert one](https://github.com/astral-sh/ruff/issues/7455#issuecomment-1722458885) to keep it
separate from `_rpc`.

<!-- fmt:off -->

```py
# snapshot: getattr-with-constant
assert getattr(func, '_rpc')is True
```

<!-- fmt:on -->

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:2:8
  |
2 | assert getattr(func, '_rpc')is True
  |        ^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
  |
1 | # snapshot: getattr-with-constant
  - assert getattr(func, '_rpc')is True
2 + assert func._rpc is True
3 | getattr(*foo, "bar")
  |
```

With a [starred argument](https://github.com/astral-sh/ruff/issues/7455#issuecomment-1732387247),
we don't know which object the call will operate on.

```py
getattr(*foo, "bar")
setattr(*foo, "bar", None)
```

When the [object spans multiple lines](https://github.com/astral-sh/ruff/issues/7455#issuecomment-1739800901),
the fix has to keep the implicit line continuation.

<!-- fmt:off -->

```py
# snapshot: getattr-with-constant
getattr(self.
   registration.registry, '__name__')
```

<!-- fmt:on -->

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:6:1
  |
6 | / getattr(self.
7 | |    registration.registry, '__name__')
  | |_____________________________________^
help: Replace `getattr` with attribute access
  |
5 | # snapshot: getattr-with-constant
  - getattr(self.
  -    registration.registry, '__name__')
6 + (self.
7 +    registration.registry).__name__
8 | import builtins
  |
```

We also recognize the built-in when it's accessed through the module.

```py
import builtins

# snapshot: getattr-with-constant
builtins.getattr(foo, "bar")
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:11:1
   |
11 | builtins.getattr(foo, "bar")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
   |
10 | # snapshot: getattr-with-constant
   - builtins.getattr(foo, "bar")
11 + foo.bar
12 | setattr(foo, "__debug__", 0)
   |
```

Python [forbids assignment to `__debug__`](https://github.com/astral-sh/ruff/issues/18353), even
when it's an attribute name.

```py
setattr(foo, "__debug__", 0)
```

## Fix safety

Python applies [NFKC normalization](https://github.com/astral-sh/ruff/issues/21126) to identifiers.
For example, `foo.ſ` accesses `foo.s`. The string passed to `getattr` or `setattr` keeps the long
s, so the fix can change which attribute we access.

```py
# snapshot: getattr-with-constant
getattr(foo, "ſ")
# snapshot: setattr-with-constant
setattr(foo, "ſ", 1)
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:2:1
  |
2 | getattr(foo, "ſ")
  | ^^^^^^^^^^^^^^^^^
help: Replace `getattr` with attribute access
  |
1 | # snapshot: getattr-with-constant
  - getattr(foo, "ſ")
2 + foo.ſ
3 | # snapshot: setattr-with-constant
  |
note: This is an unsafe fix and may change runtime behavior

error[B010]: Do not call `setattr` with a constant attribute value. It is not any safer than normal property access.
 --> src/mdtest_snippet.py:4:1
  |
4 | setattr(foo, "ſ", 1)
  | ^^^^^^^^^^^^^^^^^^^^
help: Replace `setattr` with assignment
  |
3 | # snapshot: setattr-with-constant
  - setattr(foo, "ſ", 1)
4 + foo.ſ = 1
5 | # snapshot: getattr-with-constant
  |
note: This is an unsafe fix and may change runtime behavior
```

Removing the call would also discard the comment on the attribute name.

```py
# snapshot: getattr-with-constant
getattr(
    obj,
    # text
    "foo",
)
```

```snapshot
error[B009]: Do not call `getattr` with a constant attribute value. It is not any safer than normal property access.
  --> src/mdtest_snippet.py:6:1
   |
 6 | / getattr(
 7 | |     obj,
 8 | |     # text
 9 | |     "foo",
10 | | )
   | |_^
help: Replace `getattr` with attribute access
  |
5 | # snapshot: getattr-with-constant
  - getattr(
  -     obj,
  -     # text
  -     "foo",
  - )
6 + obj.foo
7 | getattr(1, "real", extra=0)
  |
note: This is an unsafe fix and may change runtime behavior
```

We leave calls with [keyword arguments](https://github.com/astral-sh/ruff/issues/28732) alone.
Even if `**` unpacks an empty dictionary, evaluating the expression can have side effects.

```py
getattr(1, "real", extra=0)
getattr(1, "real", **(events.append("kw") or {}))
setattr(1, "real", 0, extra=0)
setattr(1, "real", 0, **(events.append("kw") or {}))
```
