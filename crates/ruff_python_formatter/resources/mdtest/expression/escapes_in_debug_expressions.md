# Escape sequences in debug expressions

The spelling of the expression before `=` can appear in the resulting string. Changing the
case of a hexadecimal escape inside a raw string would change that text.

## Raw strings

Regression test for [#14766](https://github.com/astral-sh/ruff/issues/14766).

```py
f"{r"\xFF"=}"
f"{r"\xff"=}"
```

## Other strings

We also preserve the spelling of escapes in non-raw strings
([#14926](https://github.com/astral-sh/ruff/issues/14926)).

```py
f"{"\xFF\N{space}"=}"
f"{"\xff\N{SPACE}"=}"
```
