# Blank lines after nested classes in stubs

## Consecutive classes

At module scope, we insert a blank line between two classes whose bodies consist of `pass`.

```pyi
class Top1:
    pass
class Top2:
    pass
```

```py {data-mdtest="snapshot"}
class Top1:
    pass

class Top2:
    pass
```

Inside a class, two nested classes with ellipsis bodies can appear on consecutive lines.

```pyi
class Top:
    class Ellipsis: ...
    class Ellipsis: ...
```

If the second class uses `pass` instead of an ellipsis, we insert a blank line before it.

```pyi
class Top:
    class Ellipsis: ...
    class Pass:
        pass
```

```py {data-mdtest="snapshot"}
class Top:
    class Ellipsis: ...

    class Pass:
        pass
```

A field can immediately follow a class with an ellipsis body.

```pyi
class Top:
    class Ellipsis: ...
    class_variable = 1
```

## Comments between nested classes

When the comment immediately precedes the second class, we put the blank line before
the comment.

```pyi
class Top:
    class TrailingComment:
        pass
    # comment
    class Other:
        pass
```

```py {data-mdtest="snapshot"}
class Top:
    class TrailingComment:
        pass

    # comment
    class Other:
        pass
```

We don't need a blank line if both classes have ellipsis bodies.

```pyi
class Top:
    class CommentWithEllipsis: ...
    # comment
    class Other: ...
```

If there are several blank lines before the comment, we keep just one.

```pyi
class Top:
    class TrailingCommentWithMultipleBlankLines:
        pass


    # comment
    class Other:
        pass
```

```py {data-mdtest="snapshot"}
class Top:
    class TrailingCommentWithMultipleBlankLines:
        pass

    # comment
    class Other:
        pass
```

Here the blank line is already above the comment, so the comment stays directly above
`LeadingComment`.

```pyi
class Top:
    class Nested:
        pass

    # comment
    class LeadingComment:
        pass
```

## Decorated classes

A decorated class gets a blank line after it even when both classes have ellipsis bodies.

```pyi
class Top:
    @decorator
    class Ellipsis: ...
    class Ellipsis: ...
```

```py {data-mdtest="snapshot"}
class Top:
    @decorator
    class Ellipsis: ...

    class Ellipsis: ...
```

If the next class is also decorated, the blank line goes before its decorator.

```pyi
class Top:
    @decorator
    class Ellipsis: ...
    @decorator
    class Ellipsis: ...
```

```py {data-mdtest="snapshot"}
class Top:
    @decorator
    class Ellipsis: ...

    @decorator
    class Ellipsis: ...
```

A body containing `pass` keeps its indentation. We still separate the second decorator from the
preceding one-line class.

```pyi
class Top:
    @decorator
    class Ellipsis: ...
    @decorator
    class Pass:
        pass
```

```py {data-mdtest="snapshot"}
class Top:
    @decorator
    class Ellipsis: ...

    @decorator
    class Pass:
        pass
```

## Extra blank lines

We keep at most one blank line between nested classes.

```pyi
class Top:
    class Foo:
        pass




    class AfterMultipleEmptyLines:
        pass
```

```py {data-mdtest="snapshot"}
class Top:
    class Foo:
        pass

    class AfterMultipleEmptyLines:
        pass
```

## Multiple levels of nesting

Even though both `Nested12` and `Nested11` end here, we insert only one blank line before
`Nested21`.

```pyi
class Top:
    class Nested11:
        class Nested12:
            pass
    class Nested21:
        pass
```

```py {data-mdtest="snapshot"}
class Top:
    class Nested11:
        class Nested12:
            pass

    class Nested21:
        pass
```

The indentation determines which class a comment belongs to. Here the comment is still
inside `Nested11`.

```pyi
class Top:
    class Nested11:
        class Nested12:
            pass
        # comment
    class Nested21:
        pass
```

```py {data-mdtest="snapshot"}
class Top:
    class Nested11:
        class Nested12:
            pass

        # comment

    class Nested21:
        pass
```

At the outer indentation level, the first comment stays with `Nested21`. We insert
a blank line before the comment that follows the class.

```pyi
class Top:
    class Nested11:
        class Nested12:
            pass
    # comment
    class Nested21:
        pass
    # comment
```

```py {data-mdtest="snapshot"}
class Top:
    class Nested11:
        class Nested12:
            pass

    # comment
    class Nested21:
        pass

    # comment
```

## Returning to module scope

We insert one blank line before the next top-level class.

```pyi
class Top1:
    class Nested:
        pass
class Top2:
    pass
```

```py {data-mdtest="snapshot"}
class Top1:
    class Nested:
        pass

class Top2:
    pass
```

If the comment is inside `Top1`, we separate it from the nested class and from `Top2`.

```pyi
class Top1:
    class Nested:
        pass
    # comment
class Top2:
    pass
```

```py {data-mdtest="snapshot"}
class Top1:
    class Nested:
        pass

    # comment

class Top2:
    pass
```

A module-level comment immediately above `Top2` stays with it.

```pyi
class Top1:
    class Nested:
        pass
# comment
class Top2:
    pass
```

```py {data-mdtest="snapshot"}
class Top1:
    class Nested:
        pass

# comment
class Top2:
    pass
```

## Classes at the end of a branch

We insert a blank line between the last class in the `if` branch and the `else` clause.

```pyi
if foo:
    class Nested1:
        pass
    class Nested2:
        pass
else:
    pass
```

```py {data-mdtest="snapshot"}
if foo:
    class Nested1:
        pass

    class Nested2:
        pass

else:
    pass
```

A comment can belong to the preceding branch or to the next clause, depending on its
indentation.

```pyi
if foo:
    class Nested1:
        pass
    class Nested2:
        pass
    # comment
elif bar:
    class Nested1:
        pass
# comment
else:
    pass
```

```py {data-mdtest="snapshot"}
if foo:
    class Nested1:
        pass

    class Nested2:
        pass

    # comment
elif bar:
    class Nested1:
        pass

# comment
else:
    pass
```

## Consecutive `if` statements

The blank line after a nested class also separates the two `if` statements.

```pyi
if top1:
    class Nested:
        pass
if top2:
    pass
```

```py {data-mdtest="snapshot"}
if top1:
    class Nested:
        pass

if top2:
    pass
```

An indented comment stays inside the first `if` statement. We leave a blank line after the class
without adding a second one between the comment and the next `if`.

```pyi
if top1:
    class Nested:
        pass
    # comment
if top2:
    pass
```

```py {data-mdtest="snapshot"}
if top1:
    class Nested:
        pass

    # comment
if top2:
    pass
```

An unindented comment stays with the second one.

```pyi
if top1:
    class Nested:
        pass
# comment
if top2:
    pass
```

```py {data-mdtest="snapshot"}
if top1:
    class Nested:
        pass

# comment
if top2:
    pass
```

## Classes in `try` and `except` clauses

The blank line after the class in the `except` clause separates the entire `try` statement
from the following assignment.

```pyi
try:
    class Try:
        pass
except:
    class Except:
        pass
foo = 1
```

```py {data-mdtest="snapshot"}
try:
    class Try:
        pass

except:
    class Except:
        pass

foo = 1
```

## Classes in `match` cases

We separate the cases from one another and the last case from the following assignment.

```pyi
match foo:
    case 1:
        class Nested:
            pass
    case 2:
        class Nested:
            pass
    case _:
        class Nested:
            pass
foo = 1
```

```py {data-mdtest="snapshot"}
match foo:
    case 1:
        class Nested:
            pass

    case 2:
        class Nested:
            pass

    case _:
        class Nested:
            pass

foo = 1
```

## End of the file

We don't add a blank line after the last class in the file.

```pyi
class Eof:
    class Nested:
        pass
```

If a module-level comment follows the class, we keep one blank line before the comment
and remove the blank lines after it.

```pyi
class Top:
    class Nested1:
        class Nested12:
            pass
        # comment
    class Nested2:
        pass



# comment



```

```py {data-mdtest="snapshot"}
class Top:
    class Nested1:
        class Nested12:
            pass

        # comment

    class Nested2:
        pass

# comment
```
