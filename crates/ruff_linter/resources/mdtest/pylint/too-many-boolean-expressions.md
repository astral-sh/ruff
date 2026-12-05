# `too-many-boolean-expressions` (`PLR0916`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR0916"]
lint.pylint.max-bool-expr = 5
```

## Boolean expression counts

Conditions at or below the configured limit are accepted. Larger conditions report their counted Boolean expressions.

<!-- fmt:off -->

```py
if a:
    ...
elif (a and b):
    ...
elif (a and b) and c:
    ...
elif (a and b) and c and d:
    ...
elif (a and b) and c and d and e:
    ...
# snapshot: too-many-boolean-expressions
elif (a and b) and c and d and e and f:
    ...
# error: 6 [too-many-boolean-expressions] "(7 > 5)"
elif (a and b) and c and d and e and f and g:
    ...
# error: 6 [too-many-boolean-expressions] "(8 > 5)"
elif (a and b) and c and d and e and f and g and h:
    ...
# error: 6 [too-many-boolean-expressions] "(9 > 5)"
elif (a and b) and c and d and e and f and g and h and i:
    ...
# error: 6 [too-many-boolean-expressions] "(10 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j:
    ...
# error: 6 [too-many-boolean-expressions] "(11 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k:
    ...
# error: 6 [too-many-boolean-expressions] "(12 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l:
    ...
# error: 6 [too-many-boolean-expressions] "(13 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m:
    ...
# error: 6 [too-many-boolean-expressions] "(14 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n:
    ...
# error: 6 [too-many-boolean-expressions] "(15 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o:
    ...
# error: 6 [too-many-boolean-expressions] "(16 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p:
    ...
# error: 6 [too-many-boolean-expressions] "(17 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q:
    ...
# error: 6 [too-many-boolean-expressions] "(18 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r:
    ...
# error: 6 [too-many-boolean-expressions] "(19 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s:
    ...
# error: 6 [too-many-boolean-expressions] "(20 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t:
    ...
# error: 6 [too-many-boolean-expressions] "(21 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t and u:
    ...
# error: 6 [too-many-boolean-expressions] "(22 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t and u and v:
    ...
# error: 6 [too-many-boolean-expressions] "(23 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t and u and v and w:
    ...
# error: 6 [too-many-boolean-expressions] "(24 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t and u and v and w and x:
    ...
# error: 6 [too-many-boolean-expressions] "(25 > 5)"
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t and u and v and w and x and y:
    ...
# snapshot: too-many-boolean-expressions
elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t and u and v and w and x and y and z:
    ...
else:
    ...
```

```snapshot
error[PLR0916]: Too many Boolean expressions (6 > 5)
  --> src/mdtest_snippet.py:12:6
   |
12 | elif (a and b) and c and d and e and f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PLR0916]: Too many Boolean expressions (26 > 5)
  --> src/mdtest_snippet.py:72:6
   |
72 | elif (a and b) and c and d and e and f and g and h and i and j and k and l and m and n and o and p and q and r and s and t and u and v and w and x and y and z:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->
