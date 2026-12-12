# `redefined-slots-in-subclass` (`PLW0244`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLW0244"]
```

## Inherited slots

A subclass must not redeclare a slot defined by its base.

```py
class Base:
    __slots__ = ("a", "b")


class Subclass(Base):
    # snapshot: redefined-slots-in-subclass
    __slots__ = ("a", "d")  # [redefined-slots-in-subclass]
```

```snapshot
error[PLW0244]: Slot `a` redefined from base class `Base`
 --> src/mdtest_snippet.py:7:18
  |
7 |     __slots__ = ("a", "d")  # [redefined-slots-in-subclass]
  |                  ^^^
```

Slots inherited through an intermediate class are also checked.

```py
class Grandparent:
    __slots__ = ("a", "b")


class Parent(Grandparent):
    pass


class Child(Parent):
    # snapshot: redefined-slots-in-subclass
    __slots__ = ("c", "a")
```

```snapshot
error[PLW0244]: Slot `a` redefined from base class `Grandparent`
  --> src/mdtest_snippet.py:18:23
   |
18 |     __slots__ = ("c", "a")
   |                       ^^^
```

Each repeated slot is reported separately.

```py
class AnotherBase:
    __slots__ = ["a", "b", "c", "d"]


class AnotherChild(AnotherBase):
    # snapshot: redefined-slots-in-subclass
    # snapshot: redefined-slots-in-subclass
    __slots__ = ["a", "b", "e", "f"]
```

```snapshot
error[PLW0244]: Slot `a` redefined from base class `AnotherBase`
  --> src/mdtest_snippet.py:26:18
   |
26 |     __slots__ = ["a", "b", "e", "f"]
   |                  ^^^


error[PLW0244]: Slot `b` redefined from base class `AnotherBase`
  --> src/mdtest_snippet.py:26:23
   |
26 |     __slots__ = ["a", "b", "e", "f"]
   |                       ^^^
```
