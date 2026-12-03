from itertools import starmap
import itertools


# Errors

# Multiline calls below exercise edits around comments,
# parenthesized qualified names, and explicit continuations.

# Strict-argument calls are covered separately for Python 3.14
# and Python 3.15.


starmap(
    func,  # Foo
    zip(
        # Foo

    )
)

(  # Foo
    itertools
    ) . starmap (

    func,  zip (
        a, b, c,
    ),
)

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


# No errors

starmap(func)
starmap(func, zip(a, b, c, **kwargs))
starmap(func, zip(a, b, c), foo)
starmap(func, zip(a, b, c, lorem=ipsum))
starmap(func, zip(a, b, c), lorem=ipsum)

# https://github.com/astral-sh/ruff/issues/15742
starmap(func, zip(*a))
starmap(func, zip(*a, *b))
