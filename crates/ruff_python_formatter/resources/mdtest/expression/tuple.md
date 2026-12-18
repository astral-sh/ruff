# Tuples

A trailing comma can distinguish a one-element tuple from a parenthesized expression.

```py
# Non-wrapping parentheses checks
a1 = 1, 2
a2 = (1, 2)
a3 = (1, 2), 3
a4 = ((1, 2), 3)
a5 = (1), (2)
a6 = ((1), (2))
```

```py
# Wrapping parentheses checks
b1 = (("Michael", "Ende"), ("Der", "satanarchäolügenialkohöllische", "Wunschpunsch"), ("Beelzebub", "Irrwitzer"), ("Tyrannja", "Vamperl"),)
b2 = ("akjdshflkjahdslkfjlasfdahjlfds", "ljklsadhflakfdajflahfdlajfhafldkjalfj", "ljklsadhflakfdajflahfdlajfhafldkjalf2",)
b3 = ("The", "Night", "of", "Wishes:", "Or", "the", "Satanarchaeolidealcohellish", "Notion", "Potion",)

# Nested wrapping parentheses check
c1 = (("cicero"), ("Qui", "autem,", "si", "maxime", "hoc", "placeat,", "moderatius", "tamen", "id", "uolunt", "fieri,", "difficilem", "quandam", "temperantiam", "postulant", "in", "eo,", "quod", "semel", "admissum", "coerceri", "reprimique", "non", "potest,", "ut", "propemodum", "iustioribus", "utamur", "illis,", "qui", "omnino", "auocent", "a", "philosophia,", "quam", "his,", "qui", "rebus", "infinitis", "modum", "constituant", "in", "reque", "eo", "meliore,", "quo", "maior", "sit,", "mediocritatem", "desiderent."), ("de", "finibus", "bonorum", "et", "malorum"))
```

```snapshot
# Wrapping parentheses checks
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

# Nested wrapping parentheses check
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

```py
# Deeply nested parentheses
d1 = ((("3D",),),)
d2 = (((((((((((((((((((((((((((("¯\_(ツ)_/¯",),),),),),),),),),),),),),),),),),),),),),),),),),),),)

# Join and magic trailing comma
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

```snapshot
# Deeply nested parentheses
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

# Join and magic trailing comma
e1 = (1, 2)
e2 = (
    1,
    2,
)
e3 = (1,)
```

```py
e4 = (
    "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor",
    "incididunt"
)

# Empty tuples and comments
f1 = (
    # empty
)
f2 = ()
f3 = ( # end-of-line
    # own-line
) # trailing
```

```snapshot
e4 = (
    "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor",
    "incididunt",
)

# Empty tuples and comments
f1 = (
    # empty
)
f2 = ()
f3 = (  # end-of-line
    # own-line
)  # trailing
```

```py
f4 = ( # end-of-line
    # own-line
    # own-line 2
) # trailing

# Comments in other tuples
g1 = ( # a
    # b
    1, # c
    # d
) # e
```

```snapshot
f4 = (  # end-of-line
    # own-line
    # own-line 2
)  # trailing

# Comments in other tuples
g1 = (  # a
    # b
    1,  # c
    # d
)  # e
```

```py
g2 = ( # a
    # b
    1, # c
    # d
    2, # e
    # f
) # g
```

```snapshot
g2 = (  # a
    # b
    1,  # c
    # d
    2,  # e
    # f
)  # g
```

```py
# Ensure the correct number of parentheses
h1 = ((((1, 2))))
h2 = ((((1, "qweiurpoiqwurepqiurpqirpuqoiwrupqoirupqoirupqoiurpqiorupwqiourpqurpqurpqurpqurpqurpqurüqurqpuriq"))))
h3 = 1, "qweiurpoiqwurepqiurpqirpuqoiwrupqoirupqoirupqoiurpqiorupwqiourpqurpqurpqurpqurpqurpqurüqurqpuriq"

i1 = ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",)  # This should break

```

```snapshot
# Ensure the correct number of parentheses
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
