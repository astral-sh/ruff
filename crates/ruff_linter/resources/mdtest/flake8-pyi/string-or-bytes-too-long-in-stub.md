# `string-or-bytes-too-long-in-stub` (`PYI053`)

```toml
target-version = "py315"
lint.select = ["PYI053"]
```

## Literal lengths

Stub string and bytes literals longer than 50 characters are replaced with `...`. Values at the
limit are accepted.

```pyi
import warnings
import typing_extensions
from typing_extensions import deprecated
```

```pyi
def f1(x: str = "50 character stringggggggggggggggggggggggggggggggg") -> None: ...  # OK
```

```pyi
def f2(
    # snapshot: string-or-bytes-too-long-in-stub
    x: str = "51 character stringgggggggggggggggggggggggggggggggg",  # Error: PYI053
) -> None: ...
```

```snapshot
error[PYI053]: String and bytes literals longer than 50 characters are not permitted
 --> src/mdtest_snippet.pyi:7:14
  |
7 |     x: str = "51 character stringgggggggggggggggggggggggggggggggg",  # Error: PYI053
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `...`
  |
6 |     # snapshot: string-or-bytes-too-long-in-stub
  -     x: str = "51 character stringgggggggggggggggggggggggggggggggg",  # Error: PYI053
7 +     x: str = ...,  # Error: PYI053
8 | ) -> None: ...
  |
```

```pyi
def f5(
    x: bytes = b"50 character byte stringgggggggggggggggggggggggggg",  # OK
) -> None: ...
```

```pyi
def f6(
    x: bytes = b"51 character byte stringgggggggggggggggggggggggggg",
) -> None: ...
```

```pyi
foo: str = "50 character stringggggggggggggggggggggggggggggggg"  # OK
```

```pyi
# snapshot: string-or-bytes-too-long-in-stub
bar: str = "51 character stringgggggggggggggggggggggggggggggggg"  # Error: PYI053
```

```snapshot
error[PYI053]: String and bytes literals longer than 50 characters are not permitted
  --> src/mdtest_snippet.pyi:17:12
   |
17 | bar: str = "51 character stringgggggggggggggggggggggggggggggggg"  # Error: PYI053
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `...`
   |
16 | # snapshot: string-or-bytes-too-long-in-stub
   - bar: str = "51 character stringgggggggggggggggggggggggggggggggg"  # Error: PYI053
17 + bar: str = ...  # Error: PYI053
18 | baz: bytes = b"50 character byte stringgggggggggggggggggggggggggg"  # OK
   |
```

```pyi
baz: bytes = b"50 character byte stringgggggggggggggggggggggggggg"  # OK
ffoo: str = f"50 character stringggggggggggggggggggggggggggggggg"  # OK
```

```pyi
# snapshot: string-or-bytes-too-long-in-stub
fbar: str = f"51 character stringgggggggggggggggggggggggggggggggg"  # Error: PYI053
```

```snapshot
error[PYI053]: String and bytes literals longer than 50 characters are not permitted
  --> src/mdtest_snippet.pyi:21:13
   |
21 | fbar: str = f"51 character stringgggggggggggggggggggggggggggggggg"  # Error: PYI053
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `...`
   |
20 | # snapshot: string-or-bytes-too-long-in-stub
   - fbar: str = f"51 character stringgggggggggggggggggggggggggggggggg"  # Error: PYI053
21 + fbar: str = ...  # Error: PYI053
22 | class Demo:
   |
```

Docstrings and messages passed to recognized `deprecated` decorators are accepted. An unrelated
decorator does not receive that exemption.

```pyi
class Demo:
    """Docstrings are excluded from this rule. Some padding."""  # OK

def func() -> None:
    """Docstrings are excluded from this rule. Some padding."""  # OK
```

```pyi
@warnings.deprecated(
    "Veeeeeeeeeeeeeeeeeeeeeeery long deprecation message, but that's okay"  # OK
)
def deprecated_function() -> None: ...
@typing_extensions.deprecated(
    "Another loooooooooooooooooooooong deprecation message, it's still okay"  # OK
)
def another_deprecated_function() -> None: ...
@deprecated("A third loooooooooooooooooooooooooooooong deprecation message")  # OK
def a_third_deprecated_function() -> None: ...
```

```pyi
def not_warnings_dot_deprecated(
    msg: str,
) -> Callable[[Callable[[], None]], Callable[[], None]]: ...
@not_warnings_dot_deprecated(
    # snapshot: string-or-bytes-too-long-in-stub
    "Not warnings.deprecated, so this one *should* lead to PYI053 in a stub!"  # Error: PYI053
)
def not_a_deprecated_function() -> None: ...
```

```snapshot
error[PYI053]: String and bytes literals longer than 50 characters are not permitted
  --> src/mdtest_snippet.pyi:42:5
   |
42 |     "Not warnings.deprecated, so this one *should* lead to PYI053 in a stub!"  # Error: PYI053
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `...`
   |
41 |     # snapshot: string-or-bytes-too-long-in-stub
   -     "Not warnings.deprecated, so this one *should* lead to PYI053 in a stub!"  # Error: PYI053
42 +     ...  # Error: PYI053
43 | )
   |
```

```pyi
# snapshot: string-or-bytes-too-long-in-stub
fbaz: str = f"51 character {foo} stringgggggggggggggggggggggggggg"  # Error: PYI053
```

```snapshot
error[PYI053]: String and bytes literals longer than 50 characters are not permitted
  --> src/mdtest_snippet.pyi:46:13
   |
46 | fbaz: str = f"51 character {foo} stringgggggggggggggggggggggggggg"  # Error: PYI053
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `...`
   |
45 | # snapshot: string-or-bytes-too-long-in-stub
   - fbaz: str = f"51 character {foo} stringgggggggggggggggggggggggggg"  # Error: PYI053
46 + fbaz: str = ...  # Error: PYI053
47 | from typing import TypeAlias, Literal, Annotated
   |
```

Long strings in `Literal` and `Annotated` annotations, quoted return annotations, and template
strings are accepted.

```pyi
from typing import TypeAlias, Literal, Annotated
```

```pyi
def foo(
    bar: typing.Literal["a", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"],
): ...
```

```pyi
def f(x: int) -> "AnnotationsForClassesWithVeryLongNamesInQuotesAsReturnTypes": ...
```

```pyi
x: TypeAlias = Literal[
    "fooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooO"
]
y: TypeAlias = Annotated[int, "metadataaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"]
ttoo: str = t"50 character stringggggggggggggggggggggggggggggggg"  # OK
tbar: str = t"51 character stringgggggggggggggggggggggggggggggggg"
```

## Long name in `__all__`

Strings in `__all__` correspond to exported names and should be exempt from the rule.

```pyi
__all__ = [
    "aaaaaaaaaabbbbbbbbbbccccccccccddddddddddeeeeeeeeeef",
]
```

## Escaped literal lengths

The limit counts decoded characters and bytes rather than the number of characters used to spell an escape. Values at 50 are accepted; values at 51 are replaced with `...`.

```pyi
def f3(
    x: str = "50 character stringgggggggggggggggggggggggggggggg\U0001f600",  # OK
) -> None: ...
def f7(
    x: bytes = b"50 character byte stringggggggggggggggggggggggggg\xff",  # OK
) -> None: ...
```

```pyi
def f4(
    # snapshot: string-or-bytes-too-long-in-stub
    x: str = "51 character stringggggggggggggggggggggggggggggggg\U0001f600",  # Error: PYI053
) -> None: ...
```

```snapshot
error[PYI053]: String and bytes literals longer than 50 characters are not permitted
 --> src/mdtest_snippet.pyi:9:14
  |
9 |     x: str = "51 character stringggggggggggggggggggggggggggggggg\U0001f600",  # Error: PYI053
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `...`
   |
8  |     # snapshot: string-or-bytes-too-long-in-stub
   -     x: str = "51 character stringggggggggggggggggggggggggggggggg\U0001f600",  # Error: PYI053
9  +     x: str = ...,  # Error: PYI053
10 | ) -> None: ...
   |
```

```pyi
def f8(
    # snapshot: string-or-bytes-too-long-in-stub
    x: bytes = b"51 character byte stringgggggggggggggggggggggggggg\xff",  # Error: PYI053
) -> None: ...
```

```snapshot
error[PYI053]: String and bytes literals longer than 50 characters are not permitted
  --> src/mdtest_snippet.pyi:13:16
   |
13 |     x: bytes = b"51 character byte stringgggggggggggggggggggggggggg\xff",  # Error: PYI053
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `...`
   |
12 |     # snapshot: string-or-bytes-too-long-in-stub
   -     x: bytes = b"51 character byte stringgggggggggggggggggggggggggg\xff",  # Error: PYI053
13 +     x: bytes = ...,  # Error: PYI053
14 | ) -> None: ...
   |
```

```pyi
# error: 14 [string-or-bytes-too-long-in-stub]
qux: bytes = b"51 character byte stringggggggggggggggggggggggggggg\xff"  # Error: PYI053
```
