Scripts with PEP 723 metadata are single-file projects with their own dependencies. They inherit the
enclosing project's rules and analysis settings unless they define a `[tool.ty]` table.

```toml
[environment]
python-version = "3.12"

[rules]
unresolved-reference = "error"

[analysis]
respect-type-ignore-comments = false
```

# Inline settings

A script can change its `rules`, `analysis`, and `environment` settings.

```py
# /// script
# [tool.ty.rules]
# all = "ignore"
# unresolved-reference = "error"
# [tool.ty.analysis]
# respect-type-ignore-comments = false
# ///

# error: [unresolved-reference]
print(missing)  # type: ignore
```

# A metadata block without `tool.ty`

This project disables `type: ignore` comments, so the script reports both assignments.

```py
# /// script
# dependencies = []
# ///

value: int = "not an int"  # error: [invalid-assignment]
# error: [invalid-assignment]
also_invalid: int = "not an int"  # type: ignore
```

# Other Python source kinds

Script metadata is also recognized in stubs and extensionless Python files.

## Stub

```pyi
# /// script
# dependencies = []
# ///

value: Missing  # error: [unresolved-reference]
```

## Extensionless file

`script`:

```py
# /// script
# dependencies = []
# ///

# error: [unresolved-reference]
print(missing)
```

# Invalid delimiters

An invalid opening tag or an unclosed block leaves the file in the enclosing project.

## Indented opening tag

```py
if True:
    # /// script
    # [tool.ty.rules]
    # unresolved-reference = "ignore"
    # ///
    pass

# error: [unresolved-reference]
print(missing)
```

## Trailing opening tag

```py
value = 1  # /// script
# [tool.ty.rules]
# unresolved-reference = "ignore"
# ///

# error: [unresolved-reference]
print(missing)
```

## Unclosed block

```py
# /// script
# [tool.ty.rules]
# unresolved-reference = "ignore"

# error: [unresolved-reference]
print(missing)
```

# Invalid TOML

When the delimiters are valid, ty recognizes the script even if the TOML is invalid. The script
inherits the enclosing project's rules and analysis settings but keeps its dependencies separate.

```py
# /// script
# [tool.ty.rules
# unresolved-reference = "ignore"
# ///

# error: [unresolved-reference]
print(missing)
```

# Valid blocks after invalid opening tags

Invalid opening tags do not prevent a later valid metadata block from being recognized.

```py
value = 1  # /// script
# [tool.ty.rules]
# unresolved-reference = "error"
# ///

# /// script invalid
# [tool.ty.rules]
# unresolved-reference = "error"
# ///

# /// script
# [tool.ty.rules]
# unresolved-reference = "ignore"
# ///

print(missing)
```

# Valid blocks after unclosed blocks

An earlier unclosed block does not prevent a later valid metadata block from being recognized.

```py
# /// script
# [tool.ty.rules]
# unresolved-reference = "error"
value = 1

# /// script
# [tool.ty.rules]
# unresolved-reference = "ignore"
# ///

print(missing)
```
