# `escape-sequence-in-docstring` (`D301`)

```toml
target-version = "py315"
lint.select = ["D301"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## An escaped quote in a multiline docstring

<!-- fmt:off -->

Ruff offers an unsafe fix that adds a raw-string prefix to a docstring containing an escaped single quote.

```py
def should_add_raw_for_single_single_quote_escape():
    # snapshot: escape-sequence-in-docstring
    '''
    This is single quote escape \'.
    '''

```

```snapshot
error[D301]: Use `r"""` if any backslashes in a docstring
 --> src/mdtest_snippet.py:3:5
  |
3 | /     '''
4 | |     This is single quote escape \'.
5 | |     '''
  | |_______^
help: Add `r` prefix
  |
2 |     # snapshot: escape-sequence-in-docstring
  -     '''
3 +     r'''
4 |     This is single quote escape \'.
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Raw strings and recognized escapes

A raw prefix or an escape that Python already recognizes does not require a change.

```py
def double_quotes_backslash_raw():
    r"""Sum\mary."""
```

```py
def double_quotes_backslash_uppercase():
    R"""Sum\\mary."""
```

```py
def shouldnt_add_raw_here():
    "Ruff \U000026a1"
```

A raw docstring can also contain a longer regular expression.

```py
def make_unique_pod_id(pod_id: str) -> str | None:
    r"""
    Generate a unique Pod name.

    Kubernetes pod names must consist of one or more lowercase
    rfc1035/rfc1123 labels separated by '.' with a maximum length of 253
    characters.

    Name must pass the following regex for validation
    ``^[a-z0-9]([-a-z0-9]*[a-z0-9])?(\\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*$``

    For more details, see:
    https://github.com/kubernetes/kubernetes/blob/release-1.1/docs/design/identifiers.md

    :param pod_id: requested pod name
    :return: ``str`` valid Pod name of appropriate length
    """
```

## Embedded quoted docstrings

Escaped embedded triple quotes are accepted when adding a raw prefix would change the string.

```py
def shouldnt_add_raw_for_double_quote_docstring_contains_docstring():
    """
    This docstring contains another double-quote docstring.

        def foo():
            \"\"\"Foo.\"\"\"
    """
```

```py
def shouldnt_add_raw_for_double_quote_docstring_contains_docstring2():
    """
    This docstring contains another double-quote docstring.

        def bar():
            \"""Bar.\"""

    More content here.
    """
```

<!-- fmt:off -->

```py
def shouldnt_add_raw_for_single_quote_docstring_contains_docstring():
    '''
    This docstring contains another single-quote docstring.

        def foo():
            \'\'\'Foo.\'\'\'

    More content here.
    '''
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
def shouldnt_add_raw_for_single_quote_docstring_contains_docstring2():
    '''
    This docstring contains another single-quote docstring.

        def bar():
            \'''Bar.\'''

    More content here.
    '''
```

<!-- fmt:on -->

Escaped triple-quote sequences are accepted with either delimiter.

```py
def shouldnt_add_raw_for_docstring_contains_escaped_double_triple_quotes():
    """
    Escaped triple quote \""" or \"\"\".
    """
```

<!-- fmt:off -->

```py
def shouldnt_add_raw_for_docstring_contains_escaped_single_triple_quotes():
    '''
    Escaped triple quote \''' or \'\'\'.
    '''
```

<!-- fmt:on -->

## Escapes and prefix compatibility

A backslash in an ordinary docstring receives an unsafe raw-string fix. A Unicode-prefixed docstring is reported without a fix because the prefixes cannot be combined.

```py
def double_quotes_backslash():
    # snapshot: escape-sequence-in-docstring
    """Sum\\mary."""
```

```snapshot
error[D301]: Use `r"""` if any backslashes in a docstring
 --> src/mdtest_snippet.py:3:5
  |
3 |     """Sum\\mary."""
  |     ^^^^^^^^^^^^^^^^
help: Add `r` prefix
  |
2 |     # snapshot: escape-sequence-in-docstring
  -     """Sum\\mary."""
3 +     r"""Sum\\mary."""
4 | def shouldnt_add_raw_here2():
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
def shouldnt_add_raw_here2():
    # snapshot: escape-sequence-in-docstring
    u"Sum\\mary."
```

```snapshot
error[D301]: Use `r"""` if any backslashes in a docstring
 --> src/mdtest_snippet.py:6:5
  |
6 |     u"Sum\\mary."
  |     ^^^^^^^^^^^^^
help: Add `r` prefix
```

<!-- fmt:on -->

An escaped double quote in a multiline docstring also receives the raw prefix.

```py
def should_add_raw_for_single_double_quote_escape():
    # snapshot: escape-sequence-in-docstring
    """
    This is single quote escape \".
    """
```

```snapshot
error[D301]: Use `r"""` if any backslashes in a docstring
  --> src/mdtest_snippet.py:9:5
   |
 9 | /     """
10 | |     This is single quote escape \".
11 | |     """
   | |_______^
help: Add `r` prefix
   |
8  |     # snapshot: escape-sequence-in-docstring
   -     """
9  +     r"""
10 |     This is single quote escape \".
   |
note: This is an unsafe fix and may change runtime behavior
```
