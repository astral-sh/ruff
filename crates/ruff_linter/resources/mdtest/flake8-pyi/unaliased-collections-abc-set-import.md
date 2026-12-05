# `unaliased-collections-abc-set-import` (`PYI025`)

```toml
target-version = "py315"
lint.select = ["PYI025"]
```

## Runtime imports

An unaliased `collections.abc.Set` import can be renamed to `AbstractSet`, including references in
annotations. Imports already using that alias are accepted.

```py
def f():
    from collections.abc import Set as AbstractSet  # Ok


def f():
    from collections.abc import Container, Sized, Set as AbstractSet, ValuesView  # Ok


def f():
    # snapshot: unaliased-collections-abc-set-import
    from collections.abc import Set  # PYI025
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
  --> src/mdtest_snippet.py:11:33
   |
11 |     from collections.abc import Set  # PYI025
   |                                 ^^^
help: Alias `Set` to `AbstractSet`
   |
10 |     # snapshot: unaliased-collections-abc-set-import
   -     from collections.abc import Set  # PYI025
11 +     from collections.abc import Set as AbstractSet  # PYI025
12 | def f():
   |
```

```py
def f():
    # snapshot: unaliased-collections-abc-set-import
    from collections.abc import Container, Sized, Set, ValuesView  # PYI025

    GLOBAL: Set[int] = set()

    class Class:
        member: Set[int]
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
  --> src/mdtest_snippet.py:14:51
   |
14 |     from collections.abc import Container, Sized, Set, ValuesView  # PYI025
   |                                                   ^^^
help: Alias `Set` to `AbstractSet`
   |
13 |     # snapshot: unaliased-collections-abc-set-import
   -     from collections.abc import Container, Sized, Set, ValuesView  # PYI025
14 +     from collections.abc import Container, Sized, Set as AbstractSet, ValuesView  # PYI025
15 |
   -     GLOBAL: Set[int] = set()
16 +     GLOBAL: AbstractSet[int] = set()
17 |
18 |     class Class:
   -         member: Set[int]
19 +         member: AbstractSet[int]
   |
```

## Stub imports and binding scopes

The stub fix also renames local, global, and nonlocal bindings and their references.

```pyi
def f():
    from collections.abc import Set as AbstractSet  # Ok

def f():
    from collections.abc import Container, Sized, Set as AbstractSet, ValuesView  # Ok

def f():
    # snapshot: unaliased-collections-abc-set-import
    from collections.abc import Set  # PYI025
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
 --> src/mdtest_snippet.pyi:9:33
  |
9 |     from collections.abc import Set  # PYI025
  |                                 ^^^
help: Alias `Set` to `AbstractSet`
   |
8  |     # snapshot: unaliased-collections-abc-set-import
   -     from collections.abc import Set  # PYI025
9  +     from collections.abc import Set as AbstractSet  # PYI025
10 | def f():
   |
```

```pyi
def f():
    # snapshot: unaliased-collections-abc-set-import
    from collections.abc import Container, Sized, Set, ValuesView  # PYI025
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
  --> src/mdtest_snippet.pyi:12:51
   |
12 |     from collections.abc import Container, Sized, Set, ValuesView  # PYI025
   |                                                   ^^^
help: Alias `Set` to `AbstractSet`
   |
11 |     # snapshot: unaliased-collections-abc-set-import
   -     from collections.abc import Container, Sized, Set, ValuesView  # PYI025
12 +     from collections.abc import Container, Sized, Set as AbstractSet, ValuesView  # PYI025
13 | def f():
   |
```

```pyi
def f():
    """Test: local symbol renaming."""
    if True:
        # snapshot: unaliased-collections-abc-set-import
        from collections.abc import Set
    else:
        Set = 1

    x: Set = set()
    x: Set
    del Set

    def f():
        print(Set)

        def Set():
            pass
        print(Set)
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
  --> src/mdtest_snippet.pyi:17:37
   |
17 |         from collections.abc import Set
   |                                     ^^^
help: Alias `Set` to `AbstractSet`
   |
16 |         # snapshot: unaliased-collections-abc-set-import
   -         from collections.abc import Set
17 +         from collections.abc import Set as AbstractSet
18 |     else:
   -         Set = 1
19 +         AbstractSet = 1
20 |
21 |     x: Set = set()
22 |     x: Set
   -     del Set
23 +     del AbstractSet
24 |
25 |     def f():
   -         print(Set)
26 +         print(AbstractSet)
27 |
   |
```

```pyi
# snapshot: unaliased-collections-abc-set-import
from collections.abc import Set

def f():
    """Test: global symbol renaming."""
    global Set

    Set = 1
    print(Set)
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
  --> src/mdtest_snippet.pyi:32:29
   |
32 | from collections.abc import Set
   |                             ^^^
help: Alias `Set` to `AbstractSet`
   |
20 |
   -     x: Set = set()
   -     x: Set
21 +     x: AbstractSet = set()
22 +     x: AbstractSet
23 |     del Set
--------------------------------------------------------------------------------
31 | # snapshot: unaliased-collections-abc-set-import
   - from collections.abc import Set
32 + from collections.abc import Set as AbstractSet
33 |
34 | def f():
35 |     """Test: global symbol renaming."""
   -     global Set
36 +     global AbstractSet
37 |
   -     Set = 1
   -     print(Set)
38 +     AbstractSet = 1
39 +     print(AbstractSet)
40 | def f():
   |
```

```pyi
def f():
    """Test: nonlocal symbol renaming."""
    # snapshot: unaliased-collections-abc-set-import
    from collections.abc import Set

    def g():
        nonlocal Set

        Set = 1
        print(Set)
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
  --> src/mdtest_snippet.pyi:43:33
   |
43 |     from collections.abc import Set
   |                                 ^^^
help: Alias `Set` to `AbstractSet`
   |
42 |     # snapshot: unaliased-collections-abc-set-import
   -     from collections.abc import Set
43 +     from collections.abc import Set as AbstractSet
44 |
45 |     def g():
   -         nonlocal Set
46 +         nonlocal AbstractSet
47 |
   -         Set = 1
   -         print(Set)
48 +         AbstractSet = 1
49 +         print(AbstractSet)
   |
```

## Exported names

Renaming a name exposed through `__all__` also updates each export string. The fix is unsafe because
it changes the module's public API.

<!-- fmt:off -->

```pyi
"""Tests to ensure we correctly rename references inside `__all__`"""

# snapshot: unaliased-collections-abc-set-import
from collections.abc import Set

__all__ = ["Set"]

if True:
    __all__ += [r'''Set''']

if 1:
    __all__ += ["S" "e" "t"]

if not False:
    __all__ += ["Se" 't']
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
 --> src/mdtest_snippet.pyi:4:29
  |
4 | from collections.abc import Set
  |                             ^^^
help: Alias `Set` to `AbstractSet`
   |
3  | # snapshot: unaliased-collections-abc-set-import
   - from collections.abc import Set
4  + from collections.abc import Set as AbstractSet
5  |
   - __all__ = ["Set"]
6  + __all__ = ["AbstractSet"]
7  |
8  | if True:
   -     __all__ += [r'''Set''']
9  +     __all__ += ["AbstractSet"]
10 |
11 | if 1:
   -     __all__ += ["S" "e" "t"]
12 +     __all__ += ["AbstractSet"]
13 |
14 | if not False:
   -     __all__ += ["Se" 't']
15 +     __all__ += ["AbstractSet"]
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Explicit re-exports

A redundant `Set as Set` alias marks an explicit re-export, so renaming it is unsafe too.

```pyi
"""
Tests for PYI025 where the import is marked as re-exported
through usage of a "redundant" `import Set as Set` alias
"""

# snapshot: unaliased-collections-abc-set-import
from collections.abc import Set as Set  # PYI025 triggered but fix is not marked as safe
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
 --> src/mdtest_snippet.pyi:7:36
  |
7 | from collections.abc import Set as Set  # PYI025 triggered but fix is not marked as safe
  |                                    ^^^
help: Alias `Set` to `AbstractSet`
  |
6 | # snapshot: unaliased-collections-abc-set-import
  - from collections.abc import Set as Set  # PYI025 triggered but fix is not marked as safe
7 + from collections.abc import Set as AbstractSet  # PYI025 triggered but fix is not marked as safe
  |
note: This is an unsafe fix and may change runtime behavior
```

## Renaming exported runtime imports

The unsafe fix updates `__all__` references when aliasing `Set`, including raw and implicitly
concatenated strings.

<!-- fmt:off -->

```py
# snapshot: unaliased-collections-abc-set-import
from collections.abc import Set

__all__ = ["Set"]

if True:
    __all__ += [r'''Set''']

if 1:
    __all__ += ["S" "e" "t"]

if not False:
    __all__ += ["Se" 't']
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
 --> src/mdtest_snippet.py:2:29
  |
2 | from collections.abc import Set
  |                             ^^^
help: Alias `Set` to `AbstractSet`
   |
1  | # snapshot: unaliased-collections-abc-set-import
   - from collections.abc import Set
2  + from collections.abc import Set as AbstractSet
3  |
   - __all__ = ["Set"]
4  + __all__ = ["AbstractSet"]
5  |
6  | if True:
   -     __all__ += [r'''Set''']
7  +     __all__ += ["AbstractSet"]
8  |
9  | if 1:
   -     __all__ += ["S" "e" "t"]
10 +     __all__ += ["AbstractSet"]
11 |
12 | if not False:
   -     __all__ += ["Se" 't']
13 +     __all__ += ["AbstractSet"]
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Explicit runtime re-exports

An explicit `Set as Set` re-export is also renamed with an unsafe fix.

```py
# snapshot: unaliased-collections-abc-set-import
from collections.abc import Set as Set  # PYI025 triggered but fix is not marked as safe
```

```snapshot
error[PYI025]: Use `from collections.abc import Set as AbstractSet` to avoid confusion with the `set` builtin
 --> src/mdtest_snippet.py:2:36
  |
2 | from collections.abc import Set as Set  # PYI025 triggered but fix is not marked as safe
  |                                    ^^^
help: Alias `Set` to `AbstractSet`
  |
1 | # snapshot: unaliased-collections-abc-set-import
  - from collections.abc import Set as Set  # PYI025 triggered but fix is not marked as safe
2 + from collections.abc import Set as AbstractSet  # PYI025 triggered but fix is not marked as safe
  |
note: This is an unsafe fix and may change runtime behavior
```
