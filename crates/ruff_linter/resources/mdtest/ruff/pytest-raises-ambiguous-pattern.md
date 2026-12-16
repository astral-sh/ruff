# `pytest-raises-ambiguous-pattern` (`RUF043`)

```toml
target-version = "py315"
lint.select = ["RUF043"]
```

## Literal patterns

Ruff reports regex metacharacters in a non-raw literal passed to `pytest.raises(match=...)`. A literal closing parenthesis is reported too.

```py
import re
import pytest


def test_basic_patterns():
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(FooAtTheEnd, match="foo."):
        ...
    # error: 41 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(MiddleDot, match="foo.bar"):
        ...
    # error: 38 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(EndDot, match="foobar."):
        ...
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(ClosingParenthesis, match="foo)"):
        ...
```

```snapshot
error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
 --> src/mdtest_snippet.py:7:43
  |
7 |     with pytest.raises(FooAtTheEnd, match="foo."):
  |                                           ^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit


error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
  --> src/mdtest_snippet.py:16:50
   |
16 |     with pytest.raises(ClosingParenthesis, match="foo)"):
   |                                                  ^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit
```

Long literals and implicit concatenation retain the complete source range of the pattern.

<!-- fmt:off -->

```py
def test_long_patterns():
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(PackageExtraSpecifier, match="Install `foo[bar]` to enjoy all features"): ...
    # error: 48 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(InnocentQuestion, match="Did you mean to use `Literal` instead?"): ...
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(StringConcatenation, match="Huh"
                                                  "?"): ...
```

```snapshot
error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
  --> src/mdtest_snippet.py:20:53
   |
20 |     with pytest.raises(PackageExtraSpecifier, match="Install `foo[bar]` to enjoy all features"): ...
   |                                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit


error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
  --> src/mdtest_snippet.py:24:51
   |
24 |       with pytest.raises(StringConcatenation, match="Huh"
   |  ___________________________________________________^
25 | |                                                   "?"): ...
   | |_____________________________________________________^
help: Use a raw string or `re.escape()` to make the intention explicit
```

<!-- fmt:on -->

An unescaped dot is still reported when a later metacharacter is escaped.

```py
def test_mixed_escaping():
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(UnescapedFollowedByEscaped, match="foo.\\*bar"):
        ...
```

```snapshot
error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
  --> src/mdtest_snippet.py:28:58
   |
28 |     with pytest.raises(UnescapedFollowedByEscaped, match="foo.\\*bar"):
   |                                                          ^^^^^^^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit
```

Regex metasequences at the end of a string are reported.

```py
def test_terminal_metasequences():
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(StartOfInput2, match="foobar\\A"):
        ...
    # error: 45 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(WordBoundary2, match="foobar\\b"):
        ...
    # error: 48 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(NonWordBoundary2, match="foobar\\B"):
        ...
    # error: 38 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(Digit2, match="foobar\\d"):
        ...
    # error: 41 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(NonDigit2, match="foobar\\D"):
        ...
    # error: 43 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(Whitespace2, match="foobar\\s"):
        ...
    # error: 46 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(NonWhitespace2, match="foobar\\S"):
        ...
    # error: 46 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(WordCharacter2, match="foobar\\w"):
        ...
    # error: 49 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(NonWordCharacter2, match="foobar\\W"):
        ...
    # error: 43 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(EndOfInput2, match="foobar\\z"):
        ...
    # error: 44 [pytest-raises-ambiguous-pattern] "Pattern passed to `match=` contains metacharacters but is neither escaped nor raw"
    with pytest.raises(EndOfInputZ2, match="foobar\\Z"):
        ...
```

```snapshot
error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
  --> src/mdtest_snippet.py:32:45
   |
32 |     with pytest.raises(StartOfInput2, match="foobar\\A"):
   |                                             ^^^^^^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit
```

Ruff also reports a valid regex Unicode named escape because its braces look like metacharacters.

```py
def test_unicode_escape():
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(NameEscape, match="\\N{EN DASH}"):
        ...
```

```snapshot
error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
  --> src/mdtest_snippet.py:66:42
   |
66 |     with pytest.raises(NameEscape, match="\\N{EN DASH}"):
   |                                          ^^^^^^^^^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit
```

## Accepted patterns

Dynamic values, explicitly escaped patterns, raw strings, and strings without regex metacharacters are accepted. Python escapes that have no regex-specific meaning are accepted as well.

```py
import re
import pytest


def test_accepted_patterns():

    with pytest.raises(NoMatch):
        ...
    with pytest.raises(NonLiteral, match=pattern):
        ...
    with pytest.raises(FunctionCall, match=frobnicate("qux")):
        ...
    with pytest.raises(ReEscaped, match=re.escape("foobar")):
        ...
    with pytest.raises(RawString, match=r"fo()bar"):
        ...
    with pytest.raises(RawStringPart, match=r"foo" "\bar"):
        ...
    with pytest.raises(NoMetacharacters, match="foobar"):
        ...
    with pytest.raises(EndBackslash, match="foobar\\"):
        ...

    with pytest.raises(ManuallyEscaped, match="some\\.fully\\.qualified\\.name"):
        ...
    with pytest.raises(
        ManuallyEscapedWindowsPath, match="C:\\\\Users\\\\Foo\\\\file\\.py"
    ):
        ...

    with pytest.raises(MiddleEscapedDot, match="foo\\.bar"):
        ...
    with pytest.raises(MiddleEscapedBackslash, match="foo\\\\bar"):
        ...
    with pytest.raises(EndEscapedDot, match="foobar\\."):
        ...
    with pytest.raises(EndEscapedBackslash, match="foobar\\\\"):
        ...

    ## Not-so-special metasequences

    with pytest.raises(Alert, match="\\f"):
        ...
    with pytest.raises(FormFeed, match="\\f"):
        ...
    with pytest.raises(Newline, match="\\n"):
        ...
    with pytest.raises(CarriageReturn, match="\\r"):
        ...
    with pytest.raises(Tab, match="\\t"):
        ...
    with pytest.raises(VerticalTab, match="\\v"):
        ...
    with pytest.raises(HexEscape, match="\\xFF"):
        ...
    with pytest.raises(_16BitUnicodeEscape, match="\\uFFFF"):
        ...
    with pytest.raises(_32BitUnicodeEscape, match="\\U0010FFFF"):
        ...

    ## Escaped metasequences

    with pytest.raises(Whitespace, match="foo\\\\sbar"):
        ...
    with pytest.raises(NonWhitespace, match="foo\\\\Sbar"):
        ...

    ## Work by accident

    with pytest.raises(OctalEscape, match="\\042"):
        ...
```

## Escaped paths and metasequences

Ruff reports ambiguous regular-expression metacharacters or metasequences in ordinary strings,
including escaped Windows paths.

```py
import pytest


def test_foo():

    with pytest.raises(
        ManuallyEscapedWindowsPathToDotFile,
        # snapshot: pytest-raises-ambiguous-pattern
        match="C:\\\\Users\\\\Foo\\\\.config",
    ):
        ...
    # snapshot: pytest-raises-ambiguous-pattern
    with pytest.raises(EscapedFollowedByUnescaped, match="foo\\.*bar"):
        ...

    ## Metasequences inside the pattern

    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(StartOfInput, match="foo\\Abar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(WordBoundary, match="foo\\bbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(NonWordBoundary, match="foo\\Bbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(Digit, match="foo\\dbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(NonDigit, match="foo\\Dbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(Whitespace, match="foo\\sbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(NonWhitespace, match="foo\\Sbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(WordCharacter, match="foo\\wbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(NonWordCharacter, match="foo\\Wbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(EndOfInput, match="foo\\zbar"):
        ...
    # error: [pytest-raises-ambiguous-pattern]
    with pytest.raises(EndOfInputZ, match="foo\\Zbar"):
        ...
```

```snapshot
error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
 --> src/mdtest_snippet.py:9:15
  |
9 |         match="C:\\\\Users\\\\Foo\\\\.config",
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit


error[RUF043]: Pattern passed to `match=` contains metacharacters but is neither escaped nor raw
  --> src/mdtest_snippet.py:13:58
   |
13 |     with pytest.raises(EscapedFollowedByUnescaped, match="foo\\.*bar"):
   |                                                          ^^^^^^^^^^^^
help: Use a raw string or `re.escape()` to make the intention explicit
```
