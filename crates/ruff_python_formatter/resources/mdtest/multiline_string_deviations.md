# Multiline strings and parentheses

The first and last lines of a triple-quoted string can share a line with the surrounding
expression.

## Percent formatting

```py
call(3, "dogsay", textwrap.dedent("""dove
    coo""" % "cowabunga"))
```

```snapshot
call(
    3,
    "dogsay",
    textwrap.dedent(
        """dove
    coo"""
        % "cowabunga"
    ),
)
```

## Nested calls

We split the outer call but keep the string next to the opening parenthesis of `dedent`.

```py
path.write_text(textwrap.dedent("""\
    A triple-quoted string
    actually leveraging the textwrap.dedent functionality
    that ends in a trailing newline,
    representing e.g. file contents.
"""))
```

```snapshot
path.write_text(
    textwrap.dedent("""\
    A triple-quoted string
    actually leveraging the textwrap.dedent functionality
    that ends in a trailing newline,
    representing e.g. file contents.
""")
)
```

## A lambda returning a multiline string

```py
generated_readme = lambda project_name: """
{}

<Add content here!>
""".strip().format(project_name)
```
