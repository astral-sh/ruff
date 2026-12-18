# Semicolons in a suppressed region

A semicolon can be on the next physical line if the preceding line ends in a backslash.

```py
def f():
    # fmt: off
    a = 10

    if True:
        with_semicolon = 10   \
            ;

formatted   = true;
```

```snapshot
def f():
    # fmt: off
    a = 10

    if True:
        with_semicolon = 10   \
            ;


formatted = true
```

```py
def f():
    # fmt: off

    if True:
        with_semicolon = 20 \
            ; # comment
```

```py
# fmt: off
statement = 0 \
    ;
# fmt: on
a = 10

# fmt: off
last_statement_with_semi   ;
```
