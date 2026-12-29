# `starmap-zip` (`RUF058`) fix whitespace

```toml
target-version = "py315"
lint.select = ["RUF058"]
```

## Continued and parenthesized calls

Multiline calls exercise edits around comments, parenthesized qualified names, and explicit continuations. Strict-argument calls are covered separately for Python 3.14 and Python 3.15.

```py
from itertools import starmap
import itertools
```

A multiline `zip` call retains its comment and blank line.

<!-- fmt:off -->

```py
# snapshot: starmap-zip
starmap(
    func,  # Foo
    zip(
        # Foo

    )
)
```

```snapshot
error[RUF058]: `itertools.starmap` called on `zip` iterable
  --> src/mdtest_snippet.py:4:1
   |
 4 | / starmap(
 5 | |     func,  # Foo
 6 | |     zip(
 7 | |         # Foo
 8 | |
 9 | |     )
10 | | )
   | |_^
help: Use `map` instead
   |
3  | # snapshot: starmap-zip
   - starmap(
4  + map(
5  |     func,  # Foo
   -     zip(
6  +     []
7  |         # Foo
8  |
   -     )
9  +     
10 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

For a qualified call, the rewrite removes the parentheses around `itertools` and their `# Foo`
comment. It retains the space before `(` in `map (`.

<!-- fmt:off -->

```py
# snapshot: starmap-zip
(  # Foo
    itertools
    ) . starmap (

    func,  zip (
        a, b, c,
    ),
)
```

```snapshot
error[RUF058]: `itertools.starmap` called on `zip` iterable
  --> src/mdtest_snippet.py:12:1
   |
12 | / (  # Foo
13 | |     itertools
14 | |     ) . starmap (
15 | |
16 | |     func,  zip (
17 | |         a, b, c,
18 | |     ),
19 | | )
   | |_^
help: Use `map` instead
   |
11 | # snapshot: starmap-zip
   - (  # Foo
   -     itertools
   -     ) . starmap (
12 + map (
13 |
   -     func,  zip (
14 +     func,   
15 |         a, b, c,
   -     ),
16 +     
17 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

For nested calls, Ruff keeps `# Foobar` and `# Bazqux` around `map` and the comments on the iterable
arguments. Removing `zip` also removes both `# Zip` comments.

<!-- fmt:off -->

```py
# snapshot: starmap-zip
(  # Foobar
  (  starmap  )
    # Bazqux
) \
(func,
 ( (
     (  # Zip
    (
        (  zip
           # Zip
           )
    )
  )
     (a,  # A
         b,  # B
         c,  # C
   )      )
   ),
)
```

```snapshot
error[RUF058]: `itertools.starmap` called on `zip` iterable
  --> src/mdtest_snippet.py:21:1
   |
21 | / (  # Foobar
22 | |   (  starmap  )
23 | |     # Bazqux
24 | | ) \
25 | | (func,
26 | |  ( (
27 | |      (  # Zip
28 | |     (
29 | |         (  zip
30 | |            # Zip
31 | |            )
32 | |     )
33 | |   )
34 | |      (a,  # A
35 | |          b,  # B
36 | |          c,  # C
37 | |    )      )
38 | |    ),
39 | | )
   | |_^
help: Use `map` instead
   |
21 | (  # Foobar
   -   (  starmap  )
22 +   (  map  )
23 |     # Bazqux
24 | ) \
25 | (func,
   -  ( (
   -      (  # Zip
   -     (
   -         (  zip
   -            # Zip
   -            )
   -     )
   -   )
   -      (a,  # A
26 +  
27 +      a,  # A
28 |          b,  # B
29 |          c,  # C
   -    )      )
   -    ),
30 +    
31 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Explicit line continuations are preserved when rewriting the call.

<!-- fmt:off -->

```py
# snapshot: starmap-zip
starmap(
    func \
    , \
    zip \
        (
            a,\
            b,\
            c,\
        )
)
```

```snapshot
error[RUF058]: `itertools.starmap` called on `zip` iterable
  --> src/mdtest_snippet.py:41:1
   |
41 | / starmap(
42 | |     func \
43 | |     , \
44 | |     zip \
45 | |         (
46 | |             a,\
47 | |             b,\
48 | |             c,\
49 | |         )
50 | | )
   | |_^
help: Use `map` instead
   |
40 | # snapshot: starmap-zip
   - starmap(
41 + map(
42 |     func \
43 |     , \
   -     zip \
   -         (
44 +      \
45 +         
46 |             a,\
47 |             b,\
48 |             c,\
   -         )
49 +         
50 | )
   |
```

<!-- fmt:on -->

Calls with unsupported argument shapes are accepted. In particular, unpacking in `zip` does not cause a diagnostic ([#15742](https://github.com/astral-sh/ruff/issues/15742)).

```py
starmap(func)
starmap(func, zip(a, b, c, **kwargs))
starmap(func, zip(a, b, c), foo)
starmap(func, zip(a, b, c, lorem=ipsum))
starmap(func, zip(a, b, c), lorem=ipsum)
starmap(func, zip(*a))
starmap(func, zip(*a, *b))
```
