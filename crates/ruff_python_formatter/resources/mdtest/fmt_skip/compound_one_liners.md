# Single-line compound statements

When the body starts and ends on the same line as the colon, a trailing `# fmt: skip` preserves
both the header and the body. The header itself can span several lines.

## A single statement in the body

```py
def simple_func(): return "hello"  # fmt: skip
if True: print("condition met")  # fmt: skip
for i in range(5): print(i)  # fmt: skip
while x < 10: x += 1  # fmt: skip
```

```py {data-mdtest="snapshot"}
def simple_func(): return "hello"  # fmt: skip


if True: print("condition met")  # fmt: skip
for i in range(5): print(i)  # fmt: skip
while x < 10: x += 1  # fmt: skip
```

Even the long `if` stays on one line. We still insert the two blank lines separating it from the
function above.

```py
def long_params(a, b, c, d, e, f, g): return a + b + c + d + e + f + g  # fmt: skip
if some_very_long_condition_that_might_wrap: do_something_else_that_is_long()  # fmt: skip
```

```py {data-mdtest="snapshot"}
def long_params(a, b, c, d, e, f, g): return a + b + c + d + e + f + g  # fmt: skip


if some_very_long_condition_that_might_wrap: do_something_else_that_is_long()  # fmt: skip
```

## Nested statements

Inside a block the directive can keep a whole loop on one line or preserve just the extra spaces
in an assignment.

```py
if True:
    for i in range(10): print(i)  # fmt: skip

if True:
    x = 1
    y   =   2  # fmt: skip
```

## Decorated functions and classes

The decorator stays directly above each skipped definition. We still insert the second blank
line before `@property`.

```py
@overload
def decorated_func(x: int) -> str: return str(x)  # fmt: skip

@property
def prop_method(self): return self._value  # fmt: skip
```

```py {data-mdtest="snapshot"}
@overload
def decorated_func(x: int) -> str: return str(x)  # fmt: skip


@property
def prop_method(self): return self._value  # fmt: skip
```

We still separate the two classes with blank lines, even though each class body stays on its
header line.

```py
class SimpleClass: pass  # fmt: skip
class GenericClass(Generic[T]): pass  # fmt: skip
```

```py {data-mdtest="snapshot"}
class SimpleClass: pass  # fmt: skip


class GenericClass(Generic[T]): pass  # fmt: skip
```

## Individual clauses

Each `except`, `else` and `finally` clause has its own directive to keep the body on the header
line.

```py
try: risky_operation()  # fmt: skip
except ValueError: handle_error()  # fmt: skip
except: handle_any_error()  # fmt: skip
else: success_case()  # fmt: skip
finally: cleanup()  # fmt: skip
```

Each `case` can keep its body on the same line while the enclosing `match` spans several lines.

```py
match value:
    case 1: print("one")  # fmt: skip
    case _: print("other")  # fmt: skip
```

A `with` statement can keep both the context manager and its body on one line.

```py
with open("file.txt") as f: content = f.read()  # fmt: skip
with context_manager() as cm: result = cm.process()  # fmt: skip
```

## Async statements

```py
async def async_func(): return await some_call()  # fmt: skip
async for item in async_iterator(): await process(item)  # fmt: skip
async with async_context() as ctx: await ctx.work()  # fmt: skip
```

```py {data-mdtest="snapshot"}
async def async_func(): return await some_call()  # fmt: skip


async for item in async_iterator(): await process(item)  # fmt: skip
async with async_context() as ctx: await ctx.work()  # fmt: skip
```

## Long expressions

The condition and its body together exceed the line limit even without the comment. The
directive keeps them on one line.

```py
def complex_expr(): return [x for x in range(100) if x % 2 == 0 and x > 50]  # fmt: skip
if condition_a and condition_b or (condition_c and not condition_d): execute_complex_logic()  # fmt: skip
```

```py {data-mdtest="snapshot"}
def complex_expr(): return [x for x in range(100) if x % 2 == 0 and x > 50]  # fmt: skip


if condition_a and condition_b or (condition_c and not condition_d): execute_complex_logic()  # fmt: skip
```

## Other comments on the same line

In the first function only the `return` line is skipped. In the second, repeating the directive
keeps both copies of the comment after the one-line definition.

```py
def func_with_comment():  # some comment
    return "value"  # fmt: skip

def multiple_skip(): return "test"  # fmt: skip  # fmt: skip
```

```py {data-mdtest="snapshot"}
def func_with_comment():  # some comment
    return "value"  # fmt: skip


def multiple_skip(): return "test"  # fmt: skip  # fmt: skip
```

## Statements spanning multiple lines

Neither statement has a skip directive. The full condition fits on one line, so we can remove
the explicit continuation.

```py
def multiline_func():
    return "this should format normally"

if long_condition_that_spans \
   and continues_on_next_line:
    print("multiline condition")
```

```py {data-mdtest="snapshot"}
def multiline_func():
    return "this should format normally"


if long_condition_that_spans and continues_on_next_line:
    print("multiline condition")
```

## Formatting resumes on the next line

Both loops start out on one line. The directive applies only to the first, so we expand the
body of the second.

```py
for i in range(10): print(f"item {i}")  # fmt: skip
for j in range(5): print(f"formatted item {j}")
```

```py {data-mdtest="snapshot"}
for i in range(10): print(f"item {i}")  # fmt: skip
for j in range(5):
    print(f"formatted item {j}")
```

## Trailing commas and nested expressions

Without the directive, the comma after `c` would force the parameter list to expand.

```py
def trailing_comma_func(a, b, c,): return a + b + c  # fmt: skip
```

The directive also covers expressions inside the return statement. We still adjust the blank
lines between the functions.

```py
def dict_comp(): return {k: v for k, v in items.items() if v is not None}  # fmt: skip
def list_comp(): return [x * 2 for x in numbers if x > threshold_value]  # fmt: skip

def with_lambda(): return lambda x, y, z: x + y + z if all([x, y, z]) else None  # fmt: skip

def format_string(): return f"Hello {name}, you have {count} items in your cart totaling ${total:.2f}"  # fmt: skip
```

```py {data-mdtest="snapshot"}
def dict_comp(): return {k: v for k, v in items.items() if v is not None}  # fmt: skip


def list_comp(): return [x * 2 for x in numbers if x > threshold_value]  # fmt: skip


def with_lambda(): return lambda x, y, z: x + y + z if all([x, y, z]) else None  # fmt: skip


def format_string(): return f"Hello {name}, you have {count} items in your cart totaling ${total:.2f}"  # fmt: skip
```

## Loops with an `else` clause

The loop header and the `else` header can each have their own skip comment. The comment on one
clause doesn’t apply to the other.

```py
for i in range(2): print(i) # fmt: skip
else: print("this") # fmt: skip


while foo(): print(i) # fmt: skip
else: print("this") # fmt: skip
```

```py {data-mdtest="snapshot"}
for i in range(2): print(i)  # fmt: skip
else: print("this")  # fmt: skip


while foo(): print(i)  # fmt: skip
else: print("this")  # fmt: skip
```

If only the loop has a skip comment, we move the body of `else` onto its own line.

```py
for i in range(2): print(i) # fmt: skip
else: print("this")


while foo(): print(i) # fmt: skip
else: print("this")
```

```py {data-mdtest="snapshot"}
for i in range(2): print(i)  # fmt: skip
else:
    print("this")


while foo(): print(i)  # fmt: skip
else:
    print("this")
```

Putting the directive on `else` instead lets us expand the loop body and keep
`else: print("this")` together.

```py
for i in range(2): print(i)
else: print("this") # fmt: skip


while foo(): print(i)
else: print("this") # fmt: skip
```

```py {data-mdtest="snapshot"}
for i in range(2):
    print(i)
else: print("this")  # fmt: skip


while foo():
    print(i)
else: print("this")  # fmt: skip
```

## Semicolons

The directive covers both calls separated by the semicolon. Only the spacing before the comment
changes.

```py
if True: print("this"); print("that") # fmt: skip
```

```py {data-mdtest="snapshot"}
if True: print("this"); print("that")  # fmt: skip
```

## Comments around clauses

```py
try: risky_operation()  # fmt: skip
# leading 1
except ValueError: handle_error()  # fmt: skip
# leading 2
except: handle_any_error()  # fmt: skip
# leading 3
else: success_case()  # fmt: skip
# leading 4
finally: cleanup()  # fmt: skip
# trailing
```

## A header spanning multiple lines

The directive follows the body but also covers the header. We preserve the tab before the
condition and the extra spaces around `+`, adjusting only the gap before the comment.

```py
if (
	long_condition
):  a     +     b # fmt: skip
```

```py {data-mdtest="snapshot"}
if (
	long_condition
):  a     +     b  # fmt: skip
```

## Indented comments

The body of the `for` loop ends on the same line as its header, so the indented comment
[belongs to the `else` clause](https://github.com/astral-sh/ruff/pull/20633#issuecomment-3453288910).
We [align it with `else`](https://github.com/astral-sh/ruff/pull/21185) even though we skip
the clause itself. In the `if` statement the comment is inside the skipped header, so it stays
indented.

```py
for x in it: foo()
    # comment
else: bar() # fmt: skip


if this(
    'is a long',
    # commented
    'condition'
): with_a_skip # fmt: skip
```

```py {data-mdtest="snapshot"}
for x in it:
    foo()
# comment
else: bar()  # fmt: skip


if this(
    'is a long',
    # commented
    'condition'
): with_a_skip  # fmt: skip
```
