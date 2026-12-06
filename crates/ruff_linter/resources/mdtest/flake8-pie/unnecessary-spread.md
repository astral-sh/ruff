# `unnecessary-spread` (`PIE800`)

```toml
target-version = "py315"
lint.select = ["PIE800"]
```

## Literal dictionary spreads

Entries from a literal dictionary can be written directly in the surrounding dictionary,
whether the spread comes after or before other entries.

```py
{"foo": 1, **{"bar": 1}}  # snapshot: unnecessary-spread
{**{"bar": 10}, "a": "b"}  # snapshot: unnecessary-spread
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:1:14
  |
1 | {"foo": 1, **{"bar": 1}}  # snapshot: unnecessary-spread
  |              ^^^^^^^^^^
help: Remove unnecessary dict
  |
  - {"foo": 1, **{"bar": 1}}  # snapshot: unnecessary-spread
1 + {"foo": 1, "bar": 1}  # snapshot: unnecessary-spread
2 | {**{"bar": 10}, "a": "b"}  # snapshot: unnecessary-spread
  |


error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:2:4
  |
2 | {**{"bar": 10}, "a": "b"}  # snapshot: unnecessary-spread
  |    ^^^^^^^^^^^
help: Remove unnecessary dict
  |
1 | {"foo": 1, **{"bar": 1}}  # snapshot: unnecessary-spread
  - {**{"bar": 10}, "a": "b"}  # snapshot: unnecessary-spread
2 + {"bar": 10, "a": "b"}  # snapshot: unnecessary-spread
3 | foo({**foo, **{"bar": True}})  # snapshot: unnecessary-spread
  |
```

Other spreads and an enclosing call are preserved.

```py
foo({**foo, **{"bar": True}})  # snapshot: unnecessary-spread
{**foo, **{"bar": 10}}  # snapshot: unnecessary-spread
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:3:15
  |
3 | foo({**foo, **{"bar": True}})  # snapshot: unnecessary-spread
  |               ^^^^^^^^^^^^^
help: Remove unnecessary dict
  |
2 | {**{"bar": 10}, "a": "b"}  # snapshot: unnecessary-spread
  - foo({**foo, **{"bar": True}})  # snapshot: unnecessary-spread
3 + foo({**foo, "bar": True})  # snapshot: unnecessary-spread
4 | {**foo, **{"bar": 10}}  # snapshot: unnecessary-spread
  |


error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:4:11
  |
4 | {**foo, **{"bar": 10}}  # snapshot: unnecessary-spread
  |           ^^^^^^^^^^^
help: Remove unnecessary dict
  |
3 | foo({**foo, **{"bar": True}})  # snapshot: unnecessary-spread
  - {**foo, **{"bar": 10}}  # snapshot: unnecessary-spread
4 + {**foo, "bar": 10}  # snapshot: unnecessary-spread
5 | {**foo, **buzz, **{bar: 10}}  # snapshot: unnecessary-spread
  |
```

A literal dictionary with an expression key can be merged after multiple other spreads.

```py
{**foo, **buzz, **{bar: 10}}  # snapshot: unnecessary-spread

```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:5:19
  |
5 | {**foo, **buzz, **{bar: 10}}  # snapshot: unnecessary-spread
  |                   ^^^^^^^^^
help: Remove unnecessary dict
  |
4 | {**foo, **{"bar": 10}}  # snapshot: unnecessary-spread
  - {**foo, **buzz, **{bar: 10}}  # snapshot: unnecessary-spread
5 + {**foo, **buzz, bar: 10}  # snapshot: unnecessary-spread
  |
```
