# Groups of decorated definitions

In preview, adjacent decorated functions with the same name form a group.
Separate the group from other members, even if those members have decorators too.

```pyi
class Container:
    size: int
    @overload
    def get(self, index: int) -> str: ...
    @overload
    def get(self, index: slice) -> list[str]: ...
    @property
    def width(self) -> int: ...
    @width.setter
    def width(self, value: int) -> None: ...
    def clear(self) -> None: ...
```

```py {data-mdtest="snapshot"}
# --- preview
class Container:
    size: int

    @overload
    def get(self, index: int) -> str: ...
    @overload
    def get(self, index: slice) -> list[str]: ...

    @property
    def width(self) -> int: ...
    @width.setter
    def width(self, value: int) -> None: ...

    def clear(self) -> None: ...
```
