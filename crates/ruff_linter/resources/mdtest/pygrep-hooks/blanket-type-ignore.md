# `blanket-type-ignore` (`PGH003`)

```toml
target-version = "py315"
lint.select = ["PGH003"]
```

## Type ignores

A blanket `type: ignore` is reported because it does not name a specific type-checker rule.

```py
# snapshot: blanket-type-ignore
x = 1  # type: ignore
```

```snapshot
error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:2:8
  |
2 | x = 1  # type: ignore
  |        ^^^^^^^^^^^^^^
```

Omitting whitespace after the colon does not change the check.

```py
# snapshot: blanket-type-ignore
x = 1  # type:ignore
```

```snapshot
error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:4:8
  |
4 | x = 1  # type:ignore
  |        ^^^^^^^^^^^^^
```

A second blanket ignore is reported even if the preceding comment is a specific ignore or an unrelated tag.

```py
# snapshot: blanket-type-ignore
x = 1  # type: ignore[attr-defined]  # type: ignore
# snapshot: blanket-type-ignore
x = 1  # type: ignoreme # type: ignore
```

```snapshot
error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:6:38
  |
6 | x = 1  # type: ignore[attr-defined]  # type: ignore
  |                                      ^^^^^^^^^^^^^^


error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:8:25
  |
8 | x = 1  # type: ignoreme # type: ignore
  |                         ^^^^^^^^^^^^^^
```

A missing colon is not treated as a type-ignore directive.

```py
x = 1
x = 1  # type ignore
x = 1  # type ignore  # noqa
```

One or more specified codes, including codes separated from `ignore` by whitespace, are accepted.

```py
x = 1  # type: ignore[attr-defined]
x = 1  # type: ignore[attr-defined, name-defined]
x = 1  # type: ignore[attr-defined]  # type: ignore[type-mismatch]
x = 1  # type: ignore[type-mismatch]  # noqa
x = 1  # type: ignore [attr-defined]
x = 1  # type: ignore [attr-defined, name-defined]
x = 1  # type: ignore [type-mismatch]  # noqa
```

Codes with a type checker's prefix, such as mypy's `mypy:` prefix, also count as specific codes.

```py
x = 1  # type: ignore[mypy:attr-defined]
```

A type annotation or an unrecognized tag is outside the check.

```py
x = 1  # type: Union[int, str]
x = 1  # type: ignoreme

```

## Pyright ignores

The same rule applies to `pyright: ignore`, with or without whitespace after the colon.

```py
# snapshot: blanket-type-ignore
x = 1  # pyright: ignore
# snapshot: blanket-type-ignore
x = 1  # pyright:ignore
```

```snapshot
error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:2:8
  |
2 | x = 1  # pyright: ignore
  |        ^^^^^^^^^^^^^^^^^


error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:4:8
  |
4 | x = 1  # pyright:ignore
  |        ^^^^^^^^^^^^^^^^
```

A later blanket ignore is reported after a specific Pyright ignore.

```py
# snapshot: blanket-type-ignore
x = 1  # pyright: ignore[attr-defined]  # pyright: ignore
```

```snapshot
error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:6:41
  |
6 | x = 1  # pyright: ignore[attr-defined]  # pyright: ignore
  |                                         ^^^^^^^^^^^^^^^^^
```

Malformed directives and ordinary assignments are accepted.

```py
x = 1
x = 1  # pyright ignore
x = 1  # pyright ignore  # noqa
```

Specific Pyright codes are accepted, including comma-separated codes and a later specific ignore.

```py
x = 1  # pyright: ignore[attr-defined]
x = 1  # pyright: ignore[attr-defined, name-defined]
x = 1  # pyright: ignore[attr-defined]  # pyright: ignore[type-mismatch]
x = 1  # pyright: ignore[type-mismatch]  # noqa
x = 1  # pyright: ignore [attr-defined]
x = 1  # pyright: ignore [attr-defined, name-defined]
x = 1  # pyright: ignore [type-mismatch]  # noqa
```

An annotation or an unrecognized Pyright tag is not an ignore directive.

```py
x = 1  # pyright: Union[int, str]
x = 1  # pyright: ignoreme

```

## Mypy ignores

The same rule applies to `mypy: ignore`, with or without whitespace after the colon.

```py
# snapshot: blanket-type-ignore
x = 1  # mypy: ignore
# snapshot: blanket-type-ignore
x = 1  # mypy:ignore
```

```snapshot
error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:2:8
  |
2 | x = 1  # mypy: ignore
  |        ^^^^^^^^^^^^^^


error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:4:8
  |
4 | x = 1  # mypy:ignore
  |        ^^^^^^^^^^^^^
```

A later blanket ignore is reported after a specific mypy ignore.

```py
# snapshot: blanket-type-ignore
x = 1  # mypy: ignore[attr-defined]  # mypy: ignore
```

```snapshot
error[PGH003]: Use specific rule codes when ignoring type issues
 --> src/mdtest_snippet.py:6:38
  |
6 | x = 1  # mypy: ignore[attr-defined]  # mypy: ignore
  |                                      ^^^^^^^^^^^^^^
```

Malformed directives and ordinary assignments are accepted.

```py
x = 1
x = 1  # mypy ignore
x = 1  # mypy ignore  # noqa
```

Specific mypy codes are accepted, including comma-separated codes and a later specific ignore.

```py
x = 1  # mypy: ignore[attr-defined]
x = 1  # mypy: ignore[attr-defined, name-defined]
x = 1  # mypy: ignore[attr-defined]  # mypy: ignore[type-mismatch]
x = 1  # mypy: ignore[type-mismatch]  # noqa
x = 1  # mypy: ignore [attr-defined]
x = 1  # mypy: ignore [attr-defined, name-defined]
x = 1  # mypy: ignore [type-mismatch]  # noqa
```

File-level `# mypy:` options and unrecognized tags are not ignore directives.

```py
# mypy: ignore-errors
# mypy: disallow-any-generics
x = 1  # mypy: ignoreme
```
