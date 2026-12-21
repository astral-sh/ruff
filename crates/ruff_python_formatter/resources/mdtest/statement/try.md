# Exception handlers

```toml
[[case]]
name = "py313"
target-version = "3.13"

[[case]]
name = "py314"
target-version = "3.14"
```

Starting with Python 3.14, we can omit the parentheses around multiple exception types if the
handler has neither an unpacking expression nor an `as` binding.

## Comments on exception handlers

```py
try:
    pass
except:
    pass

try:
    pass
except (KeyError):  # should remove brackets and be a single line
    pass
```

```py {data-mdtest="snapshot"}
try:
    pass
except:
    pass

try:
    pass
except KeyError:  # should remove brackets and be a single line
    pass
```

We keep the indented comments inside their respective bodies. A blank line before a comment
introducing the next clause stays above that comment.

```py
try: # try
    pass
    # end of body
# before except
except (Exception, ValueError) as exc:  # except line
    pass
# before except 2
except KeyError as key:  # except line 2
    pass
    # in body 2
# before else
else:
    pass
# before finally
finally:
    pass



# with line breaks
try: # try
    pass
    # end of body

# before except
except (Exception, ValueError) as exc:  # except line
    pass

# before except 2
except KeyError as key:  # except line 2
    pass
    # in body 2

# before else
else:
    pass

# before finally
finally:
    pass
```

```py {data-mdtest="snapshot"}
try:  # try
    pass
    # end of body
# before except
except (Exception, ValueError) as exc:  # except line
    pass
# before except 2
except KeyError as key:  # except line 2
    pass
    # in body 2
# before else
else:
    pass
# before finally
finally:
    pass


# with line breaks
try:  # try
    pass
    # end of body

# before except
except (Exception, ValueError) as exc:  # except line
    pass

# before except 2
except KeyError as key:  # except line 2
    pass
    # in body 2

# before else
else:
    pass

# before finally
finally:
    pass
```

A blank line before a bare `except` stays in place even without a comment introducing the
handler.

```py
# with line breaks
try:
    pass

except:
    pass
```

When the exception list expands, the binding and the trailing comment stay with the closing
parenthesis.

```py
try:
    pass
except (Exception, Exception, Exception, Exception, Exception, Exception, Exception) as exc:  # splits exception over multiple lines
    pass
```

```py {data-mdtest="snapshot"}
try:
    pass
except (
    Exception,
    Exception,
    Exception,
    Exception,
    Exception,
    Exception,
    Exception,
) as exc:  # splits exception over multiple lines
    pass
```

Each assignment in the handler keeps its own trailing comment, including the last one before the
end of the file.

```py
try:
    pass
except:
    a = 10 # trailing comment1
    b = 11 # trailing comment2
```

```py {data-mdtest="snapshot"}
try:
    pass
except:
    a = 10  # trailing comment1
    b = 11  # trailing comment2
```

## Exception groups

An indented comment stays at the end of the preceding body. Comments aligned with `except*`,
`else` or `finally` stay directly above those clauses.

```py
try: # try
    pass
    # end of body
# before except
except* (Exception, ValueError) as exc:  # except line
    pass
# before except 2
except* KeyError as key:  # except line 2
    pass
    # in body 2
# before else
else:
    pass
# before finally
finally:
    pass
```

```py {data-mdtest="snapshot"}
try:  # try
    pass
    # end of body
# before except
except* (Exception, ValueError) as exc:  # except line
    pass
# before except 2
except* KeyError as key:  # except line 2
    pass
    # in body 2
# before else
else:
    pass
# before finally
finally:
    pass
```

## Comments in a `try` statement

The comment on `print(1)` belongs to the last statement in the inner `finally`. Treating it as a
comment on the inner `try` used to add two more spaces before it each time we formatted the file
([#5558](https://github.com/astral-sh/ruff/pull/5558)).

```py
# Minimized from https://github.com/python/cpython/blob/99b00efd5edfd5b26bf9e2a35cbfc96277fdcbb1/Lib/getpass.py#L68-L91
try:
    try:
        pass
    finally:
        print(1)  # issue7208
except A:
    pass
```

A comment on the last statement in the `try` body stays on that line, just above `except`.

```py
try:
    f()  # end-of-line last comment
except RuntimeError:
    raise
```

Each clause ends with a nested function. Its trailing comment stays inside the function. In
preview we add a blank line between that comment and the next clause.

```py
try:
    def f():
        pass
        # a
except:
    def f():
        pass
        # b
else:
    def f():
        pass
        # c
finally:
    def f():
        pass
        # d
```

```py {data-mdtest="snapshot"}
# --- py313 (stable), py314 (stable)
try:

    def f():
        pass
        # a
except:

    def f():
        pass
        # b
else:

    def f():
        pass
        # c
finally:

    def f():
        pass
        # d

# --- py313 (preview), py314 (preview)
try:

    def f():
        pass
        # a

except:

    def f():
        pass
        # b

else:

    def f():
        pass
        # c

finally:

    def f():
        pass
        # d
```

When we expand each one-line clause, its trailing comment moves down with `pass`. A comment
after the colon stays on the header, even when we wrap `ZeroDivisionError` to make room for it.

```py
try: pass # a
except ZeroDivisionError: pass # b
except: pass # c
else: pass # d
finally: pass # e

try:  # 1 preceding: any, following: first in body, enclosing: try
    print(1)  # 2 preceding: last in body, following: fist in alt body, enclosing: try
except ZeroDivisionError:  # 3 preceding: test, following: fist in alt body, enclosing: try
    print(2)  # 4 preceding: last in body, following: fist in alt body, enclosing: exc
except:  # 5 preceding: last in body, following: fist in alt body, enclosing: try
    print(2)  # 6 preceding: last in body, following: fist in alt body, enclosing: exc
else:  # 7 preceding: last in body, following: fist in alt body, enclosing: exc
    print(3)  # 8 preceding: last in body, following: fist in alt body, enclosing: try
finally:  # 9 preceding: last in body, following: fist in alt body, enclosing: try
    print(3)  # 10 preceding: last in body, following: any, enclosing: try
```

```py {data-mdtest="snapshot"}
try:
    pass  # a
except ZeroDivisionError:
    pass  # b
except:
    pass  # c
else:
    pass  # d
finally:
    pass  # e

try:  # 1 preceding: any, following: first in body, enclosing: try
    print(1)  # 2 preceding: last in body, following: fist in alt body, enclosing: try
except (
    ZeroDivisionError
):  # 3 preceding: test, following: fist in alt body, enclosing: try
    print(2)  # 4 preceding: last in body, following: fist in alt body, enclosing: exc
except:  # 5 preceding: last in body, following: fist in alt body, enclosing: try
    print(2)  # 6 preceding: last in body, following: fist in alt body, enclosing: exc
else:  # 7 preceding: last in body, following: fist in alt body, enclosing: exc
    print(3)  # 8 preceding: last in body, following: fist in alt body, enclosing: try
finally:  # 9 preceding: last in body, following: fist in alt body, enclosing: try
    print(3)  # 10 preceding: last in body, following: any, enclosing: try
```

A single exception type usually doesn't need parentheses. Here they let us keep the comment on
its own line inside the handler header.

```py
try:
    pass
except (
    ZeroDivisionError
    # comment
):
    pass
```

A blank line can separate the `try` body from `finally` even when there are no exception
handlers.

```py
try:
    pass

finally:
    pass
```

We also preserve a blank line before each clause when all four clauses are present.

```py
try:
    pass

except ZeroDivisionError:
    pass

else:
    pass

finally:
    pass
```

## Parentheses around exception types

On Python 3.14 we can drop the parentheses around several exception types. The comma in
`(ZeroDivisionError,)` makes it a one-element tuple, which still needs its parentheses.

```py
try:
    pass
# These parens can be removed on 3.14+ but not earlier
except (BaseException, Exception, ValueError):
    pass
# But black won't remove these parentheses
except (ZeroDivisionError,):
    pass
except (  # We wrap these and preserve the parens
        BaseException, Exception, ValueError):
    pass
except (
        BaseException,
        # Same with this comment
        Exception,
        ValueError
):
    pass
```

```py {data-mdtest="snapshot"}
# --- py313
try:
    pass
# These parens can be removed on 3.14+ but not earlier
except (BaseException, Exception, ValueError):
    pass
# But black won't remove these parentheses
except (ZeroDivisionError,):
    pass
except (  # We wrap these and preserve the parens
    BaseException,
    Exception,
    ValueError,
):
    pass
except (
    BaseException,
    # Same with this comment
    Exception,
    ValueError,
):
    pass

# --- py314
try:
    pass
# These parens can be removed on 3.14+ but not earlier
except BaseException, Exception, ValueError:
    pass
# But black won't remove these parentheses
except (ZeroDivisionError,):
    pass
except (  # We wrap these and preserve the parens
    BaseException,
    Exception,
    ValueError,
):
    pass
except (
    BaseException,
    # Same with this comment
    Exception,
    ValueError,
):
    pass
```

Python 3.14 also allows an unparenthesized list of exceptions after `except*` when there's no
`as` target.

```py
try:
    pass
# They can also be omitted for `except*`
except* (BaseException, Exception, ValueError):
    pass
```

```py {data-mdtest="snapshot"}
# --- py314
try:
    pass
# They can also be omitted for `except*`
except* BaseException, Exception, ValueError:
    pass
```

Binding the exception with `as e` requires parentheses around multiple types, even on Python
3.14.

```py
try:
    pass
except (BaseException, Exception, ValueError) as e:
    pass
```

The same restriction applies when `except*` binds the matching part of an exception group.

```py
try:
    pass
except* (BaseException, Exception, ValueError) as e:
    pass
```

## Unpacking

On Python 3.14 we can usually drop the parentheses around multiple exception types. Here that
would leave a starred expression after a comma, which is a syntax error
([#23125](https://github.com/astral-sh/ruff/issues/23125)).

```py
try:
    pass
except (Exception, *exceptions):
    pass
```

With the starred expression first, dropping the parentheses would still give valid syntax. But
`except *exceptions, Exception:` would be parsed as an `except*` handler, changing what the code
means.

```py
try:
    pass
except (*exceptions, Exception):
    pass
```
