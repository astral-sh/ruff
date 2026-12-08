# `hardcoded-bind-all-interfaces` (`S104`)

```toml
target-version = "py315"
lint.select = ["S104"]
```

## Binding addresses

Unrelated strings are accepted.

```py
def func(address):
    print(address)


"OK"
```

A literal `0.0.0.0` address is reported, whether quoted alone or written as an f-string.

```py
# snapshot: hardcoded-bind-all-interfaces
"0.0.0.0"
```

```snapshot
error[S104]: Possible binding to all interfaces
 --> src/mdtest_snippet.py:7:1
  |
7 | "0.0.0.0"
  | ^^^^^^^^^
```

<!-- fmt:off -->

```py
# error: [hardcoded-bind-all-interfaces] "Possible binding to all interfaces"
'0.0.0.0'
```

<!-- fmt:on -->

```py
# snapshot: hardcoded-bind-all-interfaces
f"0.0.0.0"
```

```snapshot
error[S104]: Possible binding to all interfaces
  --> src/mdtest_snippet.py:11:3
   |
11 | f"0.0.0.0"
   |   ^^^^^^^
```

The address is checked in arguments and assignments too.

```py
# error: [hardcoded-bind-all-interfaces] "Possible binding to all interfaces"
func("0.0.0.0")


def my_func():
    # error: [hardcoded-bind-all-interfaces] "Possible binding to all interfaces"
    x = "0.0.0.0"
    print(x)
```

Implicit concatenation checks each literal or f-string segment separately.

<!-- fmt:off -->

```py
# snapshot: hardcoded-bind-all-interfaces
# snapshot: hardcoded-bind-all-interfaces
# snapshot: hardcoded-bind-all-interfaces
"0.0.0.0" f"0.0.0.0{expr}0.0.0.0"
```

<!-- fmt:on -->

```snapshot
error[S104]: Possible binding to all interfaces
  --> src/mdtest_snippet.py:23:1
   |
23 | "0.0.0.0" f"0.0.0.0{expr}0.0.0.0"
   | ^^^^^^^^^


error[S104]: Possible binding to all interfaces
  --> src/mdtest_snippet.py:23:13
   |
23 | "0.0.0.0" f"0.0.0.0{expr}0.0.0.0"
   |             ^^^^^^^


error[S104]: Possible binding to all interfaces
  --> src/mdtest_snippet.py:23:26
   |
23 | "0.0.0.0" f"0.0.0.0{expr}0.0.0.0"
   |                          ^^^^^^^
```

Template strings are accepted.

<!-- fmt:off -->

```py
t"0.0.0.0"
t"0.0.0.0" t"0.0.0.0{expr}0.0.0.0"
t"0.0.0.0" t"0.0.0.0{expr}0.0.0.0" t"0.0.0.0{expr}0.0.0.0"

```

<!-- fmt:on -->
