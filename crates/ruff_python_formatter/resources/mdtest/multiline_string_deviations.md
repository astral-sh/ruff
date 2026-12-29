# Multiline strings and parentheses

## Percent formatting

The argument to `dedent` is a `%` expression. We break after `dedent(` and put `%` and its
right operand on the line below the string.

```py
call(3, "dogsay", textwrap.dedent("""dove
    coo""" % "cowabunga"))
```

```py {data-mdtest="snapshot"}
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

When the string is the only argument to `dedent`, we can keep its opening quotes next to
`dedent(`. The outer call takes a call as its argument, so we still break after `write_text(`.

```py
path.write_text(textwrap.dedent("""\
    A triple-quoted string
    actually leveraging the textwrap.dedent functionality
    that ends in a trailing newline,
    representing e.g. file contents.
"""))
```

```py {data-mdtest="snapshot"}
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

The newlines are part of the lambda's string literal. The opening quotes stay beside the colon
and the calls to `strip` and `format` follow the closing quotes directly.

```py
generated_readme = lambda project_name: """
{}

<Add content here!>
""".strip().format(project_name)
```
