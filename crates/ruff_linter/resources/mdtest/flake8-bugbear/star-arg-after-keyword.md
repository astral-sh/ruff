# `star-arg-after-keyword` (`B026`)

```toml
target-version = "py315"
lint.select = ["B026"]
```

## Positional unpacking after keywords

An unpacked positional argument after a keyword argument is discouraged. Calls using only ordinary
positional and keyword arguments are unaffected.

```py
def foo(bar, baz, bam):
    print(bar, baz, bam)


bar_baz = ["bar", "baz"]

foo("bar", "baz", bam="bam")
foo("bar", baz="baz", bam="bam")
foo(bar="bar", baz="baz", bam="bam")
```

A list literal or a named iterable unpacked after the keyword is reported.

```py
# snapshot: star-arg-after-keyword
foo(bam="bam", *["bar", "baz"])
# snapshot: star-arg-after-keyword
foo(bam="bam", *bar_baz)
```

```snapshot
error[B026]: Star-arg unpacking after a keyword argument is strongly discouraged
  --> src/mdtest_snippet.py:11:16
   |
11 | foo(bam="bam", *["bar", "baz"])
   |                ^^^^^^^^^^^^^^^


error[B026]: Star-arg unpacking after a keyword argument is strongly discouraged
  --> src/mdtest_snippet.py:13:16
   |
13 | foo(bam="bam", *bar_baz)
   |                ^^^^^^^^
```

The check also applies after several keywords and when the unpacked list is empty.

```py
# snapshot: star-arg-after-keyword
foo(baz="baz", bam="bam", *["bar"])
# snapshot: star-arg-after-keyword
foo(bar="bar", baz="baz", bam="bam", *[])
```

```snapshot
error[B026]: Star-arg unpacking after a keyword argument is strongly discouraged
  --> src/mdtest_snippet.py:15:27
   |
15 | foo(baz="baz", bam="bam", *["bar"])
   |                           ^^^^^^^^


error[B026]: Star-arg unpacking after a keyword argument is strongly discouraged
  --> src/mdtest_snippet.py:17:38
   |
17 | foo(bar="bar", baz="baz", bam="bam", *[])
   |                                      ^^^
```

Each positional unpacking after a keyword is reported separately. Unpacking before the keyword is
not reported.

```py
# snapshot: star-arg-after-keyword
# snapshot: star-arg-after-keyword
foo(bam="bam", *["bar"], *["baz"])
# snapshot: star-arg-after-keyword
foo(*["bar"], bam="bam", *["baz"])
```

```snapshot
error[B026]: Star-arg unpacking after a keyword argument is strongly discouraged
  --> src/mdtest_snippet.py:20:16
   |
20 | foo(bam="bam", *["bar"], *["baz"])
   |                ^^^^^^^^


error[B026]: Star-arg unpacking after a keyword argument is strongly discouraged
  --> src/mdtest_snippet.py:20:26
   |
20 | foo(bam="bam", *["bar"], *["baz"])
   |                          ^^^^^^^^


error[B026]: Star-arg unpacking after a keyword argument is strongly discouraged
  --> src/mdtest_snippet.py:22:26
   |
22 | foo(*["bar"], bam="bam", *["baz"])
   |                          ^^^^^^^^
```
