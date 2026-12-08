# `whitespace-after-decorator` (`E204`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["E204"]
```

## Decorator spacing

No whitespace is needed between `@` and its decorator expression.

```py
def foo(fun):
    def wrapper():
        print("before")
        fun()
        print("after")

    return wrapper


@foo
def bar():
    print("bar")
```

<!-- fmt:off -->

```py
# snapshot: whitespace-after-decorator
@ foo
def baz():
    print('baz')
```

```snapshot
error[E204]: Whitespace after decorator
  --> src/mdtest_snippet.py:14:2
   |
14 | @ foo
   |  ^
help: Remove whitespace
   |
13 | # snapshot: whitespace-after-decorator
   - @ foo
14 + @foo
15 | def baz():
   |
```

<!-- fmt:on -->

The same applies to methods.

<!-- fmt:off -->

```py
class Test:
    @foo
    def bar(self):
        print('bar')

    # snapshot: whitespace-after-decorator
    @ foo
    def baz(self):
        print('baz')
```

```snapshot
error[E204]: Whitespace after decorator
  --> src/mdtest_snippet.py:23:6
   |
23 |     @ foo
   |      ^
help: Remove whitespace
   |
22 |     # snapshot: whitespace-after-decorator
   -     @ foo
23 +     @foo
24 |     def baz(self):
   |
```

<!-- fmt:on -->

An explicit line continuation after `@` is removed together with the whitespace.

<!-- fmt:off -->

```py
# snapshot: whitespace-after-decorator
@ \
foo
def baz():
    print('baz')
```

```snapshot
error[E204]: Whitespace after decorator
  --> src/mdtest_snippet.py:27:2
   |
27 | @ \
   |  ^^
help: Remove whitespace
   |
26 | # snapshot: whitespace-after-decorator
   - @ \
   - foo
27 + @foo
28 | def baz():
   |
```

<!-- fmt:on -->
