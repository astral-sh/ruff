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

```py {data-mdtest="snapshot"}
def f():
    # fmt: off
    a = 10

    if True:
        with_semicolon = 10   \
            ;


formatted = true
```

The final comment belongs to the line with the semicolon. We keep the line continuation and the
single space before `# comment`, even at the end of the file.

```py
def f():
    # fmt: off

    if True:
        with_semicolon = 20 \
            ; # comment
```

At module scope we preserve both the continued semicolon and the one on the last line, even
though the second region has no closing directive.

```py
# fmt: off
statement = 0 \
    ;
# fmt: on
a = 10

# fmt: off
last_statement_with_semi   ;
```
