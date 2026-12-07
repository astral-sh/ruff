# SQLModel

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["sqlmodel==0.0.38"]
```

## Basic model

```py
from sqlmodel import SQLModel

class User(SQLModel):
    id: int
    name: str

user = User(id=1, name="John Doe")

reveal_type(user.id)  # revealed: int
reveal_type(user.name)  # revealed: str

reveal_type(User.__init__)  # revealed: (self: User, /, *, id: LaxInt, name: LaxStr, **extra: Any) -> None

User()  # error: [missing-argument]
User(id=1, name="John Doe", age=30)  # error: [pydantic-discarded-extra-argument]
```

## Extra arguments

SQLModel discards extra arguments by default, including on table models. A relationship is a valid
constructor argument, even though SQLModel handles it separately from Pydantic fields.

```py
from sqlmodel import Field, Relationship, SQLModel

class Team(SQLModel, table=True):
    id: int = Field(primary_key=True)

class Player(SQLModel, table=True):
    id: int = Field(primary_key=True)
    team_id: int = Field(foreign_key="team.id")
    team: Team | None = Relationship()

Player(id=1, team_id=2, team=Team(id=2))
Player(id=1, team_id=2, tem=Team(id=2))  # error: [pydantic-discarded-extra-argument]
```

Models can opt into storing extra arguments with `extra="allow"`.

```py
from sqlmodel._compat import SQLModelConfig

class Flexible(SQLModel):
    model_config = SQLModelConfig(extra="allow")
    name: str

Flexible(name="Alice", age=30)
```

A subclass can consume extra arguments in its own initializer.

```py
from typing import Any

class Base(SQLModel):
    def __init__(self, **data: Any) -> None:
        if trace_id := data.pop("trace_id", None):
            print(trace_id)
        super().__init__(**data)

class User(Base):
    name: str

User(name="Alice", trace_id=42)
```
