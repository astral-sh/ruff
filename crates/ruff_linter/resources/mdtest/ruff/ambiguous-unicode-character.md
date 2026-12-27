# `ambiguous-unicode-character` (`RUF001`)

```toml
lint.select = ["RUF001"]
```

Emoji presentation selectors do not make an ambiguous character part of an ASCII-like word.

```py
# error: 14 [ambiguous-unicode-character-string] "String contains ambiguous `ℹ` (INFORMATION SOURCE). Did you mean `i` (LATIN SMALL LETTER I)?"
ambiguous = "ℹ"  # The unqualified character is ambiguous.
emoji = "ℹ️"
```
