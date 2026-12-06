# `redundant-final-literal` (`PYI064`)

```toml
target-version = "py315"
lint.select = ["PYI064"]
```

## Final literal values

A single-value `Literal` inside `Final` can use a bare `Final` and that value as its initializer.
An existing matching initializer is preserved.

```pyi
from typing import Final, Literal

# snapshot: redundant-final-literal
x: Final[Literal[True]]  # PYI064
# snapshot: redundant-final-literal
y: Final[Literal[None]] = None  # PYI064
```

```snapshot
error[PYI064]: `Final[Literal[True]]` can be replaced with a bare `Final`
 --> src/mdtest_snippet.pyi:4:1
  |
4 | x: Final[Literal[True]]  # PYI064
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Final`
  |
3 | # snapshot: redundant-final-literal
  - x: Final[Literal[True]]  # PYI064
4 + x: Final = True  # PYI064
5 | # snapshot: redundant-final-literal
  |


error[PYI064]: `Final[Literal[None]]` can be replaced with a bare `Final`
 --> src/mdtest_snippet.pyi:6:1
  |
6 | y: Final[Literal[None]] = None  # PYI064
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Final`
  |
5 | # snapshot: redundant-final-literal
  - y: Final[Literal[None]] = None  # PYI064
6 + y: Final = None  # PYI064
7 | # snapshot: redundant-final-literal
  |
```

Long literal values are abbreviated in the diagnostic, but copied in full into the fix.

<!-- fmt:off -->

```pyi
# snapshot: redundant-final-literal
z: Final[Literal["this is a really long literal, that won't be rendered in the issue text"]]  # PYI064
```

```snapshot
error[PYI064]: `Final[Literal[...]]` can be replaced with a bare `Final`
 --> src/mdtest_snippet.pyi:8:1
  |
8 | z: Final[Literal["this is a really long literal, that won't be rendered in the issue text"]]  # PYI064
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Final`
  |
7 | # snapshot: redundant-final-literal
  - z: Final[Literal["this is a really long literal, that won't be rendered in the issue text"]]  # PYI064
8 + z: Final = "this is a really long literal, that won't be rendered in the issue text"  # PYI064
9 | # snapshot: redundant-final-literal
  |
```

<!-- fmt:on -->

The fix is safe when Ruff inserts the literal value. If an existing initializer contradicts that
literal, Ruff reports the diagnostic without an edit.

```pyi
# snapshot: redundant-final-literal
w1: Final[Literal[123]]  # PYI064
# snapshot: redundant-final-literal
w2: Final[Literal[123]] = "random value"  # PYI064
```

```snapshot
error[PYI064]: `Final[Literal[123]]` can be replaced with a bare `Final`
  --> src/mdtest_snippet.pyi:10:1
   |
10 | w1: Final[Literal[123]]  # PYI064
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Final`
   |
9  | # snapshot: redundant-final-literal
   - w1: Final[Literal[123]]  # PYI064
10 + w1: Final = 123  # PYI064
11 | # snapshot: redundant-final-literal
   |


error[PYI064]: `Final[Literal[123]]` can be replaced with a bare `Final`
  --> src/mdtest_snippet.pyi:12:1
   |
12 | w2: Final[Literal[123]] = "random value"  # PYI064
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Final`
```

Multiple literal values, bare `Literal` annotations, and other `Final` type arguments are accepted.

```pyi
n1: Final[Literal[True, False]]  # No issue here
n2: Literal[True]  # No issue here

PlatformName = Literal["linux", "macos", "windows"]
PLATFORMS: Final[set[PlatformName]] = {"linux", "macos", "windows"}  # No issue here
foo: Final[{1, 2, 3}] = {1, 2, 3}  # No issue here
```
