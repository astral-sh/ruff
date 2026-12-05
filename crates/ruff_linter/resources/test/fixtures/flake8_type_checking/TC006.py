def f():
    # Really complex case with nested forward references
    from typing import cast, Annotated, Literal

    cast(list[Annotated["list['Literal[\"A\"]']", "Foo"]], ['A'])
