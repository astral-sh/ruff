# Tuples

We preserve the optional parentheses around the whole tuple in `a2` and around the individual
elements in `a5`. In `a3` the parentheses make `(1, 2)` the first element of a larger tuple.

```py
a1 = 1, 2
a2 = (1, 2)
a3 = (1, 2), 3
a4 = ((1, 2), 3)
a5 = (1), (2)
a6 = ((1), (2))
```

When the nested tuples no longer fit together, the outer parentheses let us put the elements on
separate lines.

```py
b1 = (("Michael", "Ende"), ("Der", "satanarchäolügenialkohöllische", "Wunschpunsch"), ("Beelzebub", "Irrwitzer"), ("Tyrannja", "Vamperl"),)
b2 = ("akjdshflkjahdslkfjlasfdahjlfds", "ljklsadhflakfdajflahfdlajfhafldkjalfj", "ljklsadhflakfdajflahfdlajfhafldkjalf2",)
b3 = ("The", "Night", "of", "Wishes:", "Or", "the", "Satanarchaeolidealcohellish", "Notion", "Potion",)

c1 = (("cicero"), ("Qui", "autem,", "si", "maxime", "hoc", "placeat,", "moderatius", "tamen", "id", "uolunt", "fieri,", "difficilem", "quandam", "temperantiam", "postulant", "in", "eo,", "quod", "semel", "admissum", "coerceri", "reprimique", "non", "potest,", "ut", "propemodum", "iustioribus", "utamur", "illis,", "qui", "omnino", "auocent", "a", "philosophia,", "quam", "his,", "qui", "rebus", "infinitis", "modum", "constituant", "in", "reque", "eo", "meliore,", "quo", "maior", "sit,", "mediocritatem", "desiderent."), ("de", "finibus", "bonorum", "et", "malorum"))
```

```py {data-mdtest="snapshot"}
b1 = (
    ("Michael", "Ende"),
    ("Der", "satanarchäolügenialkohöllische", "Wunschpunsch"),
    ("Beelzebub", "Irrwitzer"),
    ("Tyrannja", "Vamperl"),
)
b2 = (
    "akjdshflkjahdslkfjlasfdahjlfds",
    "ljklsadhflakfdajflahfdlajfhafldkjalfj",
    "ljklsadhflakfdajflahfdlajfhafldkjalf2",
)
b3 = (
    "The",
    "Night",
    "of",
    "Wishes:",
    "Or",
    "the",
    "Satanarchaeolidealcohellish",
    "Notion",
    "Potion",
)

c1 = (
    ("cicero"),
    (
        "Qui",
        "autem,",
        "si",
        "maxime",
        "hoc",
        "placeat,",
        "moderatius",
        "tamen",
        "id",
        "uolunt",
        "fieri,",
        "difficilem",
        "quandam",
        "temperantiam",
        "postulant",
        "in",
        "eo,",
        "quod",
        "semel",
        "admissum",
        "coerceri",
        "reprimique",
        "non",
        "potest,",
        "ut",
        "propemodum",
        "iustioribus",
        "utamur",
        "illis,",
        "qui",
        "omnino",
        "auocent",
        "a",
        "philosophia,",
        "quam",
        "his,",
        "qui",
        "rebus",
        "infinitis",
        "modum",
        "constituant",
        "in",
        "reque",
        "eo",
        "meliore,",
        "quo",
        "maior",
        "sit,",
        "mediocritatem",
        "desiderent.",
    ),
    ("de", "finibus", "bonorum", "et", "malorum"),
)
```

The required comma in `e3` allows a one-line tuple. The optional trailing comma in `e2` forces a
break. In `d2` the nesting alone exceeds the line limit.

```py
d1 = ((("3D",),),)
d2 = (((((((((((((((((((((((((((("¯\_(ツ)_/¯",),),),),),),),),),),),),),),),),),),),),),),),),),),),)

e1 = (
    1,
    2
)
e2 = (
    1,
    2,
)
e3 = (
    1,
)
```

```py {data-mdtest="snapshot"}
d1 = ((("3D",),),)
d2 = (
    (
        (
            (
                (
                    (
                        (
                            (
                                (
                                    (
                                        (
                                            (
                                                (
                                                    (
                                                        (
                                                            (
                                                                (
                                                                    (
                                                                        (
                                                                            (
                                                                                (
                                                                                    (
                                                                                        (
                                                                                            (
                                                                                                (
                                                                                                    (
                                                                                                        (
                                                                                                            (
                                                                                                                "¯\_(ツ)_/¯",
                                                                                                            ),
                                                                                                        ),
                                                                                                    ),
                                                                                                ),
                                                                                            ),
                                                                                        ),
                                                                                    ),
                                                                                ),
                                                                            ),
                                                                        ),
                                                                    ),
                                                                ),
                                                            ),
                                                        ),
                                                    ),
                                                ),
                                            ),
                                        ),
                                    ),
                                ),
                            ),
                        ),
                    ),
                ),
            ),
        ),
    ),
)

e1 = (1, 2)
e2 = (
    1,
    2,
)
e3 = (1,)
```

The two elements of `e4` don't fit on one line, so we add a comma after the second. Even an
empty tuple can span several lines when there are comments inside.

```py
e4 = (
    "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor",
    "incididunt"
)

f1 = (
    # empty
)
f2 = ()
f3 = ( # end-of-line
    # own-line
) # trailing
```

```py {data-mdtest="snapshot"}
e4 = (
    "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor",
    "incididunt",
)

f1 = (
    # empty
)
f2 = ()
f3 = (  # end-of-line
    # own-line
)  # trailing
```

The comments between the empty tuple's parentheses stay in source order. In the one-element
tuple we keep the comments on either side of the element separate.

```py
f4 = ( # end-of-line
    # own-line
    # own-line 2
) # trailing

g1 = ( # a
    # b
    1, # c
    # d
) # e
```

```py {data-mdtest="snapshot"}
f4 = (  # end-of-line
    # own-line
    # own-line 2
)  # trailing

g1 = (  # a
    # b
    1,  # c
    # d
)  # e
```

With two elements, the first trailing comment stays beside `1,` and the next comment stays above
`2`.

```py
g2 = ( # a
    # b
    1, # c
    # d
    2, # e
    # f
) # g
```

```py {data-mdtest="snapshot"}
g2 = (  # a
    # b
    1,  # c
    # d
    2,  # e
    # f
)  # g
```

The long tuples end up with one pair of parentheses whether they start with four pairs or none.
In `i1` the string fits on one line, but its trailing comment forces the tuple to expand.

```py
h1 = ((((1, 2))))
h2 = ((((1, "qweiurpoiqwurepqiurpqirpuqoiwrupqoirupqoirupqoiurpqiorupwqiourpqurpqurpqurpqurpqurpqurüqurqpuriq"))))
h3 = 1, "qweiurpoiqwurepqiurpqirpuqoiwrupqoirupqoirupqoiurpqiorupwqiourpqurpqurpqurpqurpqurpqurüqurqpuriq"

i1 = ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",)  # This should break

```

```py {data-mdtest="snapshot"}
h1 = (1, 2)
h2 = (
    1,
    "qweiurpoiqwurepqiurpqirpuqoiwrupqoirupqoirupqoiurpqiorupwqiourpqurpqurpqurpqurpqurpqurüqurqpuriq",
)
h3 = (
    1,
    "qweiurpoiqwurepqiurpqirpuqoiwrupqoirupqoirupqoiurpqiorupwqiourpqurpqurpqurpqurpqurpqurüqurqpuriq",
)

i1 = (
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
)  # This should break
```
