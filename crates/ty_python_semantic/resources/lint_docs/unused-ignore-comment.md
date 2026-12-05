## What it does

Checks for `ty: ignore` directives that are no longer applicable.

## Why is this bad?

A `ty: ignore` directive that no longer matches any diagnostic violations is likely included by
mistake, and should be removed to avoid confusion.

## Examples

```py
# error
a = 20 / 2  # ty: ignore[division-by-zero]
```

Use instead:

```py
a = 20 / 2
```

## Fix safety

This rule's fix removes the unused suppression comment, or only its unused rule codes. The fix is
usually safe. It's marked as unsafe when the suppression comment is on its own line and another
comment follows it on the same line, as in `# ty: ignore[invalid-assignment]  # fmt: off`, because
removing the suppression would make the following comment an own-line comment, which can change how
other tools interpret it.
