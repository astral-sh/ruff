# `duplicate-class-field-definition` (`PIE794`)

```toml
target-version = "py315"
lint.select = ["PIE794"]
```

## Duplicate fields

A repeated class field is reported, with an unsafe fix that removes the later definition.

```py
class Foo(BaseModel):
    name = StringField()
    # ....
    name = StringField()  # snapshot: duplicate-class-field-definition

    def remove(self) -> None:
        ...
```

```snapshot
error[PIE794]: Class field `name` is defined multiple times
 --> src/mdtest_snippet.py:4:5
  |
4 |     name = StringField()  # snapshot: duplicate-class-field-definition
  |     ^^^^^^^^^^^^^^^^^^^^
help: Remove duplicate field definition for `name`
  |
3 |     # ....
  -     name = StringField()  # snapshot: duplicate-class-field-definition
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

The first declaration may have an annotation, and other fields may appear between
repeated definitions.

```py
class Foo(BaseModel):
    name: str = StringField()
    # ....
    name = StringField()  # error: [duplicate-class-field-definition] "field `name`"

    def foo(self) -> None:
        ...

class User(BaseModel):
    bar: str = StringField()
    foo: bool = BooleanField()
    # ...
    bar = StringField()  # snapshot: duplicate-class-field-definition
```

```snapshot
error[PIE794]: Class field `bar` is defined multiple times
  --> src/mdtest_snippet.py:20:5
   |
20 |     bar = StringField()  # snapshot: duplicate-class-field-definition
   |     ^^^^^^^^^^^^^^^^^^^
help: Remove duplicate field definition for `bar`
   |
19 |     # ...
   -     bar = StringField()  # snapshot: duplicate-class-field-definition
20 | class User(BaseModel):  # ok
   |
note: This is an unsafe fix and may change runtime behavior
```

A property getter and setter may share a name. Ordinary classes are checked too.

```py
class User(BaseModel):  # ok
    @property
    def buzz(self) -> str:
        ...

    @buzz.setter
    def buzz(self, value: str | int) -> None:
        ...

class User:
    bar: str = StringField()
    foo: bool = BooleanField()
    # ...
    bar = StringField()  # snapshot: duplicate-class-field-definition

```

```snapshot
error[PIE794]: Class field `bar` is defined multiple times
  --> src/mdtest_snippet.py:34:5
   |
34 |     bar = StringField()  # snapshot: duplicate-class-field-definition
   |     ^^^^^^^^^^^^^^^^^^^
help: Remove duplicate field definition for `bar`
   |
33 |     # ...
   -     bar = StringField()  # snapshot: duplicate-class-field-definition
   |
note: This is an unsafe fix and may change runtime behavior
```

## Reassignments using the prior value

An assignment that reads the previous value is accepted. A later independent definition
is still a duplicate, including when it is annotated.

```py
class Person:
    name = "Foo"
    name = name + " Bar"
    name = "Bar"  # error: [duplicate-class-field-definition] "field `name`"

class Person:
    name: str = "Foo"
    name: str = name + " Bar"
    name: str = "Bar"  # snapshot: duplicate-class-field-definition

```

```snapshot
error[PIE794]: Class field `name` is defined multiple times
 --> src/mdtest_snippet.py:9:5
  |
9 |     name: str = "Bar"  # snapshot: duplicate-class-field-definition
  |     ^^^^^^^^^^^^^^^^^
help: Remove duplicate field definition for `name`
  |
8 |     name: str = name + " Bar"
  -     name: str = "Bar"  # snapshot: duplicate-class-field-definition
  |
note: This is an unsafe fix and may change runtime behavior
```

## Annotation-only fields

A repeated annotation without a value is also reported and can be removed.

```py
class TextEdit:
    start_line: int
    start_line: int  # snapshot: duplicate-class-field-definition

```

```snapshot
error[PIE794]: Class field `start_line` is defined multiple times
 --> src/mdtest_snippet.py:3:5
  |
3 |     start_line: int  # snapshot: duplicate-class-field-definition
  |     ^^^^^^^^^^^^^^^
help: Remove duplicate field definition for `start_line`
  |
2 |     start_line: int
  -     start_line: int  # snapshot: duplicate-class-field-definition
  |
note: This is an unsafe fix and may change runtime behavior
```
