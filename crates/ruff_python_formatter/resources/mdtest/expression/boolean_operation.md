# Boolean expressions

## Conditions and return values

A chain of `and` or `or` expressions can break before the operator. Parentheses around part of
the chain can also provide a place to break.

```py
if (
    self._proc
    # has the child process finished?
    and self._returncode
    # the child process has finished, but the
    # transport hasn't been notified yet?
    and self._proc.poll()
):
    pass
```

Even without comments the chain is long enough to break before each `and`.

```py
if (
    self._proc
    and self._returncode
    and self._proc.poll()
    and self._proc
    and self._returncode
    and self._proc.poll()
):
    pass
```

We use the same layout when every operand is a name and none has its own brackets to break
inside.

```py
if (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    and aaaaaaaaaaaaaaaaa
    and aaaaaaaaaaaaaaaaaaaaaa
    and aaaaaaaaaaaaaaaaaaaaaaaa
    and aaaaaaaaaaaaaaaaaaaaaaaaaa
    and aaaaaaaaaaaaaaaaaaaaaaaaaaaa
):
    pass
```

With just two names, the first can take up almost a whole line by itself.

```py
if (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaas
    and aaaaaaaaaaaaaaaaa
):
    pass
```

A list on the right gives us a place to break after `and` without wrapping the whole condition.

```py
if [2222, 333] and [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
]:
    pass
```

The list on the left can provide that break too. Here `and` and the short list fit on the line
with the closing bracket.

```py
if [
    aaaaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbb,
    cccccccccccccccccccc,
    dddddddddddddddddddd,
    eeeeeeeeee,
] and [2222, 333]:
    pass
```

With several `and` operators we no longer try to split just the last operand. We wrap the
condition and break before each `and`.

```py
if (
    aaaaaaaaaaaaaaaaaaaaaaaaaa
    and bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    and ccccccccccccccccc
    and [dddddddddddddd, eeeeeeeeee, fffffffffffffff]
):
    pass
```

Regression test for [#6068](https://github.com/astral-sh/ruff/issues/6068).

```py
if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb) or numpy and isinstance(ccccccccccc, dddddd)
):
    pass
```

```py {data-mdtest="snapshot"}
if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb)
    or numpy
    and isinstance(ccccccccccc, dddddd)
):
    pass
```

Inside `not (...)`, we align `and` and `or` even though `and` binds more tightly. A long sum
breaks before `+` at the same indentation, whether the sum follows `and` or `or`.

```py
if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb) and numpy or isinstance(ccccccccccc, dddddd)
):
    pass

if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb) or xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy and isinstance(ccccccccccc, dddddd)
):
    pass

if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb) and xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy or isinstance(ccccccccccc, dddddd)
):
    pass
```

```py {data-mdtest="snapshot"}
if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb)
    and numpy
    or isinstance(ccccccccccc, dddddd)
):
    pass

if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb)
    or xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
    and isinstance(ccccccccccc, dddddd)
):
    pass

if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb)
    and xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
    + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
    or isinstance(ccccccccccc, dddddd)
):
    pass
```

Explicit parentheses around the sum give its operands an extra level of indentation, whether the
sum follows `and` or `or`.

```py
if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb) or (xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) and isinstance(ccccccccccc, dddddd)
):
    pass

if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb) and (xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy) or isinstance(ccccccccccc, dddddd)
):
    pass
```

```py {data-mdtest="snapshot"}
if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb)
    or (
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
        + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
    )
    and isinstance(ccccccccccc, dddddd)
):
    pass

if not (
    isinstance(aaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbb)
    and (
        xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
        + yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
    )
    or isinstance(ccccccccccc, dddddd)
):
    pass
```

Splitting the second dictionary comprehension is enough to fit the return statement. We can keep
`and` and `==` on the first line.

```py
def test():
    return (
        isinstance(other, Mapping)
        and {k.lower(): v for k, v in self.items()}
        == {k.lower(): v for k, v in other.items()}
    )
```

```py {data-mdtest="snapshot"}
def test():
    return isinstance(other, Mapping) and {k.lower(): v for k, v in self.items()} == {
        k.lower(): v for k, v in other.items()
    }
```

The comment introduces the entire `and` expression. We keep it inside the parentheses after
`or`.

```py
if "_continue" in request.POST or (
    # Redirecting after "Save as new".
    "_saveasnew" in request.POST
    and self.save_as_continue
    and self.has_change_permission(request, obj)
):
    pass
```

Here both operands of `or` span multiple lines. We can break inside the parentheses on the left
and inside the subscript on the right.

```py
if True:
    if False:
        if True:
            if (
                self.validate_max
                and self.total_form_count() - len(self.deleted_forms) > self.max_num
            ) or self.management_form.cleaned_data[
                TOTAL_FORM_COUNT
            ] > self.absolute_max:
                pass
```

A comment introducing the next alternative can leave `or` on a line of its own.

```py
if True:
    if (
        reference_field_name is None
        or
        # Unspecified to_field(s).
        to_fields is None
        or
        # Reference to primary key.
        (
            None in to_fields
            and (reference_field is None or reference_field.primary_key)
        )
        or
        # Reference to field.
        reference_field_name in to_fields
    ):
        pass
```

```py {data-mdtest="snapshot"}
if True:
    if (
        reference_field_name is None
        or
        # Unspecified to_field(s).
        to_fields is None
        or
        # Reference to primary key.
        (None in to_fields and (reference_field is None or reference_field.primary_key))
        or
        # Reference to field.
        reference_field_name in to_fields
    ):
        pass
```

The inner parentheses group the two checks joined by `and`. The outer pair keeps the whole `or`
expression on the right of the first `and`.

```py
field = opts.get_field(name)
if (
    field.is_relation
    and
    # Generic foreign keys OR reverse relations
    ((field.many_to_one and not field.related_model) or field.one_to_many)
):
    pass
```

```py {data-mdtest="snapshot"}
# --- preview
field = opts.get_field(name)
if (
    field.is_relation and
    # Generic foreign keys OR reverse relations
    ((field.many_to_one and not field.related_model) or field.one_to_many)
):
    pass
```

The comment explains the second check. We keep it below `and` and above the parenthesized `or`
expression.

```py
if True:
    return (
        filtered.exists()
        and
        # It may happen that the object is deleted from the DB right after
        # this check, causing the subsequent UPDATE to return zero matching
        # rows. The same result can occur in some rare cases when the
        # database returns zero despite the UPDATE being executed
        # successfully (a row is matched and updated). In order to
        # distinguish these two cases, the object's existence in the
        # database is again checked for if the UPDATE query returns 0.
        (filtered._update(values) > 0 or filtered.exists())
    )
```

```py {data-mdtest="snapshot"}
# --- preview
if True:
    return (
        filtered.exists() and
        # It may happen that the object is deleted from the DB right after
        # this check, causing the subsequent UPDATE to return zero matching
        # rows. The same result can occur in some rare cases when the
        # database returns zero despite the UPDATE being executed
        # successfully (a row is matched and updated). In order to
        # distinguish these two cases, the object's existence in the
        # database is again checked for if the UPDATE query returns 0.
        (filtered._update(values) > 0 or filtered.exists())
    )
```

With comments between the checks, we put the first check on a line below `if (` and the closing
parenthesis on its own line with the colon.

```py
if (self._proc is not None
    # has the child process finished?
    and self._returncode is None
    # the child process has finished, but the
    # transport hasn't been notified yet?
    and self._proc.poll() is None):
    pass
```

```py {data-mdtest="snapshot"}
if (
    self._proc is not None
    # has the child process finished?
    and self._returncode is None
    # the child process has finished, but the
    # transport hasn't been notified yet?
    and self._proc.poll() is None
):
    pass
```

The comments force the same breaks with arithmetic operators. The multiplication still binds
more tightly than the addition.

```py
if (self._proc
    # has the child process finished?
    * self._returncode
    # the child process has finished, but the
    # transport hasn't been notified yet?
    + self._proc.poll()):
    pass
```

```py {data-mdtest="snapshot"}
if (
    self._proc
    # has the child process finished?
    * self._returncode
    # the child process has finished, but the
    # transport hasn't been notified yet?
    + self._proc.poll()
):
    pass
```

## Standalone expressions

In preview, we add parentheses so we can break before `and` or `or`.

```toml
line-width = 24
```

```py
is_ready and process_item()
is_connected or reconnect()
```

```py {data-mdtest="snapshot"}
# --- preview
(
    is_ready
    and process_item()
)
(
    is_connected
    or reconnect()
)
```
