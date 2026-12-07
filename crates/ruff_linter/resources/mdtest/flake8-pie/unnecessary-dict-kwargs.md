# `unnecessary-dict-kwargs` (`PIE804`)

```toml
target-version = "py315"
lint.select = ["PIE804"]
```

## Dictionary keyword unpacking

A dictionary containing valid keyword names can be replaced with keyword arguments. The
fix preserves the callee and accepts digits or leading underscores in valid names.

```py
foo(**{"bar": True})  # error: 5 [unnecessary-dict-kwargs] "Unnecessary `dict` kwargs"
foo(**{"r2d2": True})  # snapshot: unnecessary-dict-kwargs
Foo.objects.create(**{"bar": True})  # error: 20 [unnecessary-dict-kwargs] "Unnecessary `dict` kwargs"
Foo.objects.create(**{"_id": some_id})  # snapshot: unnecessary-dict-kwargs
```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
 --> src/mdtest_snippet.py:2:5
  |
2 | foo(**{"r2d2": True})  # snapshot: unnecessary-dict-kwargs
  |     ^^^^^^^^^^^^^^^^
help: Remove unnecessary kwargs
  |
1 | foo(**{"bar": True})  # error: 5 [unnecessary-dict-kwargs] "Unnecessary `dict` kwargs"
  - foo(**{"r2d2": True})  # snapshot: unnecessary-dict-kwargs
2 + foo(r2d2=True)  # snapshot: unnecessary-dict-kwargs
3 | Foo.objects.create(**{"bar": True})  # error: 20 [unnecessary-dict-kwargs] "Unnecessary `dict` kwargs"
  |


error[PIE804]: Unnecessary `dict` kwargs
 --> src/mdtest_snippet.py:4:20
  |
4 | Foo.objects.create(**{"_id": some_id})  # snapshot: unnecessary-dict-kwargs
  |                    ^^^^^^^^^^^^^^^^^^
help: Remove unnecessary kwargs
  |
3 | Foo.objects.create(**{"bar": True})  # error: 20 [unnecessary-dict-kwargs] "Unnecessary `dict` kwargs"
  - Foo.objects.create(**{"_id": some_id})  # snapshot: unnecessary-dict-kwargs
4 + Foo.objects.create(_id=some_id)  # snapshot: unnecessary-dict-kwargs
5 | Foo.objects.create(**{**bar})  # snapshot: unnecessary-dict-kwargs
  |
```

A dictionary that only unpacks another expression can be unpacked directly.

```py
Foo.objects.create(**{**bar})  # snapshot: unnecessary-dict-kwargs
```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
 --> src/mdtest_snippet.py:5:20
  |
5 | Foo.objects.create(**{**bar})  # snapshot: unnecessary-dict-kwargs
  |                    ^^^^^^^^^
help: Remove unnecessary kwargs
  |
4 | Foo.objects.create(**{"_id": some_id})  # snapshot: unnecessary-dict-kwargs
  - Foo.objects.create(**{**bar})  # snapshot: unnecessary-dict-kwargs
5 + Foo.objects.create(**bar)  # snapshot: unnecessary-dict-kwargs
6 | foo(**{})  # snapshot: unnecessary-dict-kwargs
  |
```

An empty dictionary argument can be removed entirely.

```py
foo(**{})  # snapshot: unnecessary-dict-kwargs
```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
 --> src/mdtest_snippet.py:6:5
  |
6 | foo(**{})  # snapshot: unnecessary-dict-kwargs
  |     ^^^^
help: Remove unnecessary kwargs
  |
5 | Foo.objects.create(**{**bar})  # snapshot: unnecessary-dict-kwargs
  - foo(**{})  # snapshot: unnecessary-dict-kwargs
6 + foo()  # snapshot: unnecessary-dict-kwargs
7 | foo(**{**data, "foo": "buzz"})
  |
```

Mixed unpacking, nonliteral keys, invalid identifiers, and Python keywords are left
unchanged. A trailing comma on an empty argument is removed with the argument.

```py
foo(**{**data, "foo": "buzz"})
foo(**buzz)
foo(**{"bar-foo": True})
foo(**{"bar foo": True})
foo(**{"1foo": True})
foo(**{buzz: True})
foo(**{"": True})
foo(**{f"buzz__{bar}": True})
abc(**{"for": 3})
foo(**{},)  # snapshot: unnecessary-dict-kwargs
```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:16:5
   |
16 | foo(**{},)  # snapshot: unnecessary-dict-kwargs
   |     ^^^^
help: Remove unnecessary kwargs
   |
15 | abc(**{"for": 3})
   - foo(**{},)  # snapshot: unnecessary-dict-kwargs
16 + foo()  # snapshot: unnecessary-dict-kwargs
17 | # snapshot: unnecessary-dict-kwargs
   |
```

Duplicate names are diagnosed without a fix if rewriting them would create duplicate
keyword arguments. An independent key in the same call can still be fixed.

```py
# snapshot: unnecessary-dict-kwargs
# snapshot: unnecessary-dict-kwargs
abc(**{'a': b}, **{'a': c})  # preserved comment
# snapshot: unnecessary-dict-kwargs
# snapshot: unnecessary-dict-kwargs
abc(a=1, **{'a': c}, **{'b': c})  # preserved comment
```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:19:5
   |
19 | abc(**{'a': b}, **{'a': c})  # preserved comment
   |     ^^^^^^^^^^
help: Remove unnecessary kwargs


error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:19:17
   |
19 | abc(**{'a': b}, **{'a': c})  # preserved comment
   |                 ^^^^^^^^^^
help: Remove unnecessary kwargs


error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:22:10
   |
22 | abc(a=1, **{'a': c}, **{'b': c})  # preserved comment
   |          ^^^^^^^^^^
help: Remove unnecessary kwargs


error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:22:22
   |
22 | abc(a=1, **{'a': c}, **{'b': c})  # preserved comment
   |                      ^^^^^^^^^^
help: Remove unnecessary kwargs
   |
21 | # snapshot: unnecessary-dict-kwargs
   - abc(a=1, **{'a': c}, **{'b': c})  # preserved comment
22 + abc(a=1, **{'a': c}, b=c)  # preserved comment
23 | def foo():
   |
```

Assignment and yield expressions retain the parentheses required in keyword values.

```py
def foo():
    abc(foo=1, **{'bar': (bar := 1)})  # snapshot: unnecessary-dict-kwargs
    abc(foo=1, **{'bar': (yield 1)})  # snapshot: unnecessary-dict-kwargs
```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:24:16
   |
24 |     abc(foo=1, **{'bar': (bar := 1)})  # snapshot: unnecessary-dict-kwargs
   |                ^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary kwargs
   |
23 | def foo():
   -     abc(foo=1, **{'bar': (bar := 1)})  # snapshot: unnecessary-dict-kwargs
24 +     abc(foo=1, bar=(bar := 1))  # snapshot: unnecessary-dict-kwargs
25 |     abc(foo=1, **{'bar': (yield 1)})  # snapshot: unnecessary-dict-kwargs
   |


error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:25:16
   |
25 |     abc(foo=1, **{'bar': (yield 1)})  # snapshot: unnecessary-dict-kwargs
   |                ^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary kwargs
   |
24 |     abc(foo=1, **{'bar': (bar := 1)})  # snapshot: unnecessary-dict-kwargs
   -     abc(foo=1, **{'bar': (yield 1)})  # snapshot: unnecessary-dict-kwargs
25 +     abc(foo=1, bar=(yield 1))  # snapshot: unnecessary-dict-kwargs
26 | foo(
   |
```

Comments inside the dictionary make the fix unsafe because they are removed
([#18036](https://github.com/astral-sh/ruff/issues/18036)).

```py
foo(
    # snapshot: unnecessary-dict-kwargs
    **{
        # Comment 1
        "x": 1.0,
        # Comment 2
        "y": 2.0,
    }
)
```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:28:5
   |
28 | /     **{
29 | |         # Comment 1
30 | |         "x": 1.0,
31 | |         # Comment 2
32 | |         "y": 2.0,
33 | |     }
   | |_____^
help: Remove unnecessary kwargs
   |
27 |     # snapshot: unnecessary-dict-kwargs
   -     **{
   -         # Comment 1
   -         "x": 1.0,
   -         # Comment 2
   -         "y": 2.0,
   -     }
28 +     x=1.0, y=2.0
29 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

Parentheses around an unpacked assignment expression are preserved.

```py
foo(**{**(options := defaults)})  # snapshot: unnecessary-dict-kwargs

```

```snapshot
error[PIE804]: Unnecessary `dict` kwargs
  --> src/mdtest_snippet.py:35:5
   |
35 | foo(**{**(options := defaults)})  # snapshot: unnecessary-dict-kwargs
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary kwargs
   |
34 | )
   - foo(**{**(options := defaults)})  # snapshot: unnecessary-dict-kwargs
35 + foo(**(options := defaults))  # snapshot: unnecessary-dict-kwargs
   |
```
