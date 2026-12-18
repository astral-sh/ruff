# `missing-whitespace` (`E231`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["E231"]
```

Commas and colons need a following space unless their syntactic context permits omitting it. The fix inserts a space without changing surrounding expressions.

<!-- fmt:off -->

## Commas and colons

Tuple items, subscription indices, dictionary values, and conditions are checked. Slice colons, trailing commas, and explicit line continuations are accepted.

```py
# snapshot: missing-whitespace
a = (1,2)
# snapshot: missing-whitespace
a[b1,:]
# snapshot: missing-whitespace
a = [{'a':''}]
a = (4,)
b = (5, )
c = {'text': text[5:]}

result = {
    'key1': 'value',
    'key2': 'value',
}

def foo() -> None:
    # error: 10 [missing-whitespace] "Missing whitespace after `,`"
    if (1,2):
        pass

a = (1,\
2)
```

```snapshot
error[E231]: Missing whitespace after `,`
 --> src/mdtest_snippet.py:2:7
  |
2 | a = (1,2)
  |       ^
help: Add missing whitespace
  |
1 | # snapshot: missing-whitespace
  - a = (1,2)
2 + a = (1, 2)
3 | # snapshot: missing-whitespace
  |


error[E231]: Missing whitespace after `,`
 --> src/mdtest_snippet.py:4:5
  |
4 | a[b1,:]
  |     ^
help: Add missing whitespace
  |
3 | # snapshot: missing-whitespace
  - a[b1,:]
4 + a[b1, :]
5 | # snapshot: missing-whitespace
  |


error[E231]: Missing whitespace after `:`
 --> src/mdtest_snippet.py:6:10
  |
6 | a = [{'a':''}]
  |          ^
help: Add missing whitespace
  |
5 | # snapshot: missing-whitespace
  - a = [{'a':''}]
6 + a = [{'a': ''}]
7 | a = (4,)
  |
```

```py
mdtypes_template = {
    'tag_full': [('mdtype', 'u4'), ('byte_count', 'u4')],
    # snapshot: missing-whitespace
    'tag_smalldata':[('byte_count_mdtype', 'u4'), ('data', 'S4')],
}
```

```snapshot
error[E231]: Missing whitespace after `:`
  --> src/mdtest_snippet.py:26:20
   |
26 |     'tag_smalldata':[('byte_count_mdtype', 'u4'), ('data', 'S4')],
   |                    ^
help: Add missing whitespace
   |
25 |     # snapshot: missing-whitespace
   -     'tag_smalldata':[('byte_count_mdtype', 'u4'), ('data', 'S4')],
26 +     'tag_smalldata': [('byte_count_mdtype', 'u4'), ('data', 'S4')],
27 | }
   |
```

## Formatted strings

The rule checks commas in replacement expressions and dictionary colons outside the string. Ambiguous colon uses inside the replacement field are accepted.

```py
# snapshot: missing-whitespace
f"{(a,b)}"

# Okay because it's hard to differentiate between the usages of a colon in a f-string
f"{a:=1}"
f"{ {'a':1} }"
f"{a:.3f}"
f"{(a:=1)}"
f"{(lambda x:x)}"
f"normal{f"{a:.3f}"}normal"

snapshot.file_uri[len(f's3://{self.s3_bucket_name}/'):]

# snapshot: missing-whitespace
{len(f's3://{self.s3_bucket_name}/'):1}

a = (1,)
```

```snapshot
error[E231]: Missing whitespace after `,`
 --> src/mdtest_snippet.py:2:6
  |
2 | f"{(a,b)}"
  |      ^
help: Add missing whitespace
  |
1 | # snapshot: missing-whitespace
  - f"{(a,b)}"
2 + f"{(a, b)}"
3 |
  |


error[E231]: Missing whitespace after `:`
  --> src/mdtest_snippet.py:15:37
   |
15 | {len(f's3://{self.s3_bucket_name}/'):1}
   |                                     ^
help: Add missing whitespace
   |
14 | # snapshot: missing-whitespace
   - {len(f's3://{self.s3_bucket_name}/'):1}
15 + {len(f's3://{self.s3_bucket_name}/'): 1}
16 |
   |
```

## Nested collections

Missing spaces are reported throughout nested dictionaries, tuples, and lists ([#10113](https://github.com/astral-sh/ruff/issues/10113)).

```py
"""Minimal repo."""

def main() -> None:
    """Primary function."""
    results = {
        "k1": [1],
        # snapshot: missing-whitespace
        "k2":[2],
    }
    results_in_tuple = (
        {
            "k1": [1],
            # error: 17 [missing-whitespace] "Missing whitespace after `:`"
            "k2":[2],
        },
    )
    results_in_list = [
        {
            "k1": [1],
            # error: 17 [missing-whitespace] "Missing whitespace after `:`"
            "k2":[2],
        }
    ]
    results_in_list_first = [
        {
            # error: 17 [missing-whitespace] "Missing whitespace after `:`"
            "k2":[2],
        }
    ]
```

```snapshot
error[E231]: Missing whitespace after `:`
 --> src/mdtest_snippet.py:8:13
  |
8 |         "k2":[2],
  |             ^
help: Add missing whitespace
  |
7 |         # snapshot: missing-whitespace
  -         "k2":[2],
8 +         "k2": [2],
9 |     }
  |
```

```py
x = [
    {
        # error: 13 [missing-whitespace] "Missing whitespace after `:`"
        "k1":[2], # E231
        "k2": x[2:4],
        # error: 13 [missing-whitespace] "Missing whitespace after `:`"
        "k3":[2],  # E231
        "k4": [2],
        "k5": [2],
        # error: 26 [missing-whitespace] "Missing whitespace after `,`"
        # error: 28 [missing-whitespace] "Missing whitespace after `,`"
        # error: 30 [missing-whitespace] "Missing whitespace after `,`"
        "k6": [1, 2, 3, 4,5,6,7]  # E231
    },
    {
        "k1": [
            {
                # snapshot: missing-whitespace
                # snapshot: missing-whitespace
                "ka":[2,3],  # E231
            },
            {
                # error: 25 [missing-whitespace] "Missing whitespace after `,`"
                "kb": [2,3],  # E231
            },
            {
                # error: 21 [missing-whitespace] "Missing whitespace after `:`"
                "ka":[2, 3],  # E231
                "kb": [2, 3],  # Ok
                "kc": [2, 3],  # Ok
                # error: 25 [missing-whitespace] "Missing whitespace after `,`"
                "kd": [2,3],  # E231
                # error: 21 [missing-whitespace] "Missing whitespace after `:`"
                # error: 24 [missing-whitespace] "Missing whitespace after `,`"
                "ke":[2,3],  # E231
            },
        ]
    }
]
```

```snapshot
error[E231]: Missing whitespace after `:`
  --> src/mdtest_snippet.py:49:21
   |
49 |                 "ka":[2,3],  # E231
   |                     ^
help: Add missing whitespace
   |
48 |                 # snapshot: missing-whitespace
   -                 "ka":[2,3],  # E231
49 +                 "ka": [2,3],  # E231
50 |             },
   |


error[E231]: Missing whitespace after `,`
  --> src/mdtest_snippet.py:49:24
   |
49 |                 "ka":[2,3],  # E231
   |                        ^
help: Add missing whitespace
   |
48 |                 # snapshot: missing-whitespace
   -                 "ka":[2,3],  # E231
49 +                 "ka":[2, 3],  # E231
50 |             },
   |
```

## Type parameters and annotations

Type parameter bounds and parameter annotations need a space after the colon. Defaults and slice notation are handled separately.

```py
# snapshot: missing-whitespace
# error: 40 [missing-whitespace] "Missing whitespace after `:`"
# error: 70 [missing-whitespace] "Missing whitespace after `:`"
def pep_696_bad[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
    # snapshot: missing-whitespace
    x:A = "foo"[::-1],
    # error: 6 [missing-whitespace] "Missing whitespace after `:`"
    y:B = [[["foo", "bar"]]],
    # error: 6 [missing-whitespace] "Missing whitespace after `:`"
    z:object = "fooo",
):
    pass
```

```snapshot
error[E231]: Missing whitespace after `:`
 --> src/mdtest_snippet.py:4:18
  |
4 | def pep_696_bad[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
  |                  ^
help: Add missing whitespace
  |
3 | # error: 70 [missing-whitespace] "Missing whitespace after `:`"
  - def pep_696_bad[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
4 + def pep_696_bad[A: object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
5 |     # snapshot: missing-whitespace
  |


error[E231]: Missing whitespace after `:`
 --> src/mdtest_snippet.py:6:6
  |
6 |     x:A = "foo"[::-1],
  |      ^
help: Add missing whitespace
  |
5 |     # snapshot: missing-whitespace
  -     x:A = "foo"[::-1],
6 +     x: A = "foo"[::-1],
7 |     # error: 6 [missing-whitespace] "Missing whitespace after `:`"
  |
```

```py
# snapshot: missing-whitespace
# error: 40 [missing-whitespace] "Missing whitespace after `:`"
# error: 70 [missing-whitespace] "Missing whitespace after `:`"
class PEP696Bad[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes]:
    # snapshot: missing-whitespace
    # error: 51 [missing-whitespace] "Missing whitespace after `:`"
    # error: 81 [missing-whitespace] "Missing whitespace after `:`"
    def pep_696_bad_method[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
        self,
        # error: 10 [missing-whitespace] "Missing whitespace after `:`"
        x:A = "foo"[::-1],
        # error: 10 [missing-whitespace] "Missing whitespace after `:`"
        y:B = [[["foo", "bar"]]],
        # error: 10 [missing-whitespace] "Missing whitespace after `:`"
        z:object = "fooo",
    ):
        pass

# error: 32 [missing-whitespace] "Missing whitespace after `:`"
# error: 54 [missing-whitespace] "Missing whitespace after `:`"
# error: 84 [missing-whitespace] "Missing whitespace after `:`"
class PEP696BadWithEmptyBases[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes]():
    # error: 47 [missing-whitespace] "Missing whitespace after `:`"
    # error: 69 [missing-whitespace] "Missing whitespace after `:`"
    # error: 99 [missing-whitespace] "Missing whitespace after `:`"
    class IndentedPEP696BadWithNonEmptyBases[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](object, something_dynamic[x::-1]):
        pass
```

```snapshot
error[E231]: Missing whitespace after `:`
  --> src/mdtest_snippet.py:16:18
   |
16 | class PEP696Bad[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes]:
   |                  ^
help: Add missing whitespace
   |
15 | # error: 70 [missing-whitespace] "Missing whitespace after `:`"
   - class PEP696Bad[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes]:
16 + class PEP696Bad[A: object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes]:
17 |     # snapshot: missing-whitespace
   |


error[E231]: Missing whitespace after `:`
  --> src/mdtest_snippet.py:20:29
   |
20 |     def pep_696_bad_method[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
   |                             ^
help: Add missing whitespace
   |
19 |     # error: 81 [missing-whitespace] "Missing whitespace after `:`"
   -     def pep_696_bad_method[A:object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
20 +     def pep_696_bad_method[A: object="foo"[::-1], B:object =[[["foo", "bar"]]], C:object= bytes](
21 |         self,
   |
```

```py
# Should be no E231 errors on any of these:
def pep_696_good[A: object="foo"[::-1], B: object =[[["foo", "bar"]]], C: object= bytes](
    x: A = "foo"[::-1],
    y: B = [[["foo", "bar"]]],
    z: object = "fooo",
):
    pass

class PEP696Good[A: object="foo"[::-1], B: object =[[["foo", "bar"]]], C: object= bytes]:
    pass

class PEP696GoodWithEmptyBases[A: object="foo"[::-1], B: object =[[["foo", "bar"]]], C: object= bytes]():
    pass

class PEP696GoodWithNonEmptyBases[A: object="foo"[::-1], B: object =[[["foo", "bar"]]], C: object= bytes](object, something_dynamic[x::-1]):
    pass
```

## Template strings

Template string replacement fields follow the same punctuation checks and colon exceptions as formatted strings.

```py
# snapshot: missing-whitespace
t"{(a,b)}"

# Okay because it's hard to differentiate between the usages of a colon in a t-string
t"{a:=1}"
t"{ {'a':1} }"
t"{a:.3f}"
t"{(a:=1)}"
t"{(lambda x:x)}"
t"normal{t"{a:.3f}"}normal"

snapshot.file_uri[len(t's3://{self.s3_bucket_name}/'):]

# snapshot: missing-whitespace
{len(t's3://{self.s3_bucket_name}/'):1}
```

```snapshot
error[E231]: Missing whitespace after `,`
 --> src/mdtest_snippet.py:2:6
  |
2 | t"{(a,b)}"
  |      ^
help: Add missing whitespace
  |
1 | # snapshot: missing-whitespace
  - t"{(a,b)}"
2 + t"{(a, b)}"
3 |
  |


error[E231]: Missing whitespace after `:`
  --> src/mdtest_snippet.py:15:37
   |
15 | {len(t's3://{self.s3_bucket_name}/'):1}
   |                                     ^
help: Add missing whitespace
   |
14 | # snapshot: missing-whitespace
   - {len(t's3://{self.s3_bucket_name}/'):1}
15 + {len(t's3://{self.s3_bucket_name}/'): 1}
   |
```

<!-- fmt:on -->
