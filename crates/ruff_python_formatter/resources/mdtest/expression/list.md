# List displays

A comment inside an otherwise empty list has no element to attach to. We keep it between the
brackets, as in [this example from CPython](https://github.com/python/cpython/blob/03160630319ca26dcbbad65225da4248e54c45ec/Tools/c-analyzer/c_analyzer/datafiles.py#L14-L16).

```py
a1 = [  # a
]
a2 = [  # a
    # b
]
a3 = [
    # b
]
```

A single long element can force the list to expand. We preserve an existing trailing comma but
don't add one just because the element occupies its own line.

```py
b1 = [
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
]
b2 = [
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
]
b3 = [
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
]
```

```py {data-mdtest="snapshot"}
b1 = [
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
]
b2 = [
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
]
b3 = [
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
]
```

The blank lines around the comment between the elements disappear. The comments beside the
brackets and the second element stay on their lines.

```py
c1 = [ # trailing open bracket
    # leading item
    1,

    # between

    2, # trailing item
    # leading close bracket
] # trailing close bracket
```

```py {data-mdtest="snapshot"}
c1 = [  # trailing open bracket
    # leading item
    1,
    # between
    2,  # trailing item
    # leading close bracket
]  # trailing close bracket
```

Even without any elements, the opening bracket can carry an end-of-line comment followed by a
separate comment inside the list.

```py
[  # end-of-line comment
]

[  # end-of-line comment
    # own-line comment
]
```

With several elements we add a trailing comma after the last one. The comments on the opening
and closing brackets stay in place.

```py
[  # end-of-line comment
    1
]

[  # inner comment
    first,
    second,
    third
]  # outer comment
```

```py {data-mdtest="snapshot"}
[  # end-of-line comment
    1
]

[  # inner comment
    first,
    second,
    third,
]  # outer comment
```

Here both the list and its sole tuple have comments after their opening delimiters. The tuple's
own-line comment stays one indentation level deeper.

```py
[  # inner comment
    # own-line comment
    (  # end-of-line comment
        # own-line comment
        first,
    ),
]  # outer comment
```
