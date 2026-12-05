# `comparison-of-constant` (`PLR0133`)

```toml
target-version = "py315"
lint.select = ["PLR0133"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Constant operands

Ruff reports a comparison between two constant operands, including equality and inequality
comparisons.

```py
# snapshot: comparison-of-constant
if 100 == 100:
    pass

# error: 4 [comparison-of-constant] "Two constants compared in a comparison, consider replacing `1 == 3`"
if 1 == 3:
    pass

# snapshot: comparison-of-constant
if 1 != 3:
    pass
```

```snapshot
error[PLR0133]: Two constants compared in a comparison, consider replacing `100 == 100`
 --> src/mdtest_snippet.py:2:4
  |
2 | if 100 == 100:
  |    ^^^


error[PLR0133]: Two constants compared in a comparison, consider replacing `1 != 3`
  --> src/mdtest_snippet.py:10:4
   |
10 | if 1 != 3:
   |    ^
```

A constant pair within a chained comparison is reported, while a comparison involving variables is
accepted.

```py
x = 0
# snapshot: comparison-of-constant
if 4 == 3 == x:
    pass

if x == 0:  # correct
    pass

y = 1
if x == y:  # correct
    pass
```

```snapshot
error[PLR0133]: Two constants compared in a comparison, consider replacing `4 == 3`
  --> src/mdtest_snippet.py:14:4
   |
14 | if 4 == 3 == x:
   |    ^
```

Ordering comparisons between constants also trigger the rule.

```py
# snapshot: comparison-of-constant
if 1 > 0:
    pass

if x > 0:  # correct
    pass

# snapshot: comparison-of-constant
if 1 >= 0:
    pass

if x >= 0:  # correct
    pass
```

```snapshot
error[PLR0133]: Two constants compared in a comparison, consider replacing `1 > 0`
  --> src/mdtest_snippet.py:24:4
   |
24 | if 1 > 0:
   |    ^


error[PLR0133]: Two constants compared in a comparison, consider replacing `1 >= 0`
  --> src/mdtest_snippet.py:31:4
   |
31 | if 1 >= 0:
   |    ^
```

The same check applies to the remaining ordering operators.

```py
# error: 4 [comparison-of-constant] "Two constants compared in a comparison, consider replacing `1 < 0`"
if 1 < 0:
    pass

if x < 0:  # correct
    pass

# error: 4 [comparison-of-constant] "Two constants compared in a comparison, consider replacing `1 <= 0`"
if 1 <= 0:
    pass

if x <= 0:  # correct
    pass
```

String constants are reported as well.

```py
word = "hello"
if word == "":  # correct
    pass

# snapshot: comparison-of-constant
if "hello" == "":
    pass
```

```snapshot
error[PLR0133]: Two constants compared in a comparison, consider replacing `"hello" == ""`
  --> src/mdtest_snippet.py:54:4
   |
54 | if "hello" == "":
   |    ^^^^^^^
```

A variable compared to a boolean is accepted; two boolean constants are reported.

```py
truthy = True
if truthy == True:  # correct
    pass

# snapshot: comparison-of-constant
if True == False:
    pass
```

```snapshot
error[PLR0133]: Two constants compared in a comparison, consider replacing `True == False`
  --> src/mdtest_snippet.py:61:4
   |
61 | if True == False:
   |    ^^^^
```
