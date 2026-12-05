# `possibly-missing-f-string-prefix` (`RUF027`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF027"]
```

## Accepted formatting and translation strings

Strings with braces are accepted when they are deliberately passed to another formatter, used for translation or logging, or do not refer to a known variable.

```py
def do_nothing(a):
    return a


def alternative_formatter(src, **kwargs):
    src.format(**kwargs)


def format2(src, *args):
    pass
```

```py
# These should not cause an RUF027 message
def negative_cases():
    a = 4
    positive = False
    """{a}"""
    "don't format: {a}"
    c = """  {b} """
    d = "bad variable: {invalid}"
    e = "incorrect syntax: {}"
    f = "uses a builtin: {max}"
    json = "{ positive: false }"
    json2 = "{ 'positive': false }"
    json3 = "{ 'positive': 'false' }"
    alternative_formatter("{a}", a=5)
    formatted = "{a}".fmt(a=7)
    partial = "partial sentence"
    a = _("formatting of {partial} in a translation string is bad practice")
    _("formatting of {partial} in a translation string is bad practice")
    print(_("formatting of {partial} in a translation string is bad practice"))
    print(do_nothing("{a}".format(a=3)))
    print(do_nothing(alternative_formatter("{a}", a=5)))
    print(format(do_nothing("{a}"), a=5))
    print("{a}".to_upper())
    print(do_nothing("{a}").format(a="Test"))
    print(do_nothing("{a}").format2(a))
    # fmt: off
    print(("{a}" "{c}").format(a=1, c=2))
    # fmt: on
    print("{a}".attribute.chaining.call(a=2))
    print("{a} {c}".format(a))

    from gettext import gettext as foo

    should = 42
    x = foo("This {should} also be understood as a translation string")

    import django.utils.translations

    y = django.utils.translations.gettext(
        "This {should} be understood as a translation string too!"
    )

    # Calling `gettext.install()` literall monkey-patches `builtins._ = ...`,
    # so even the fully qualified access of `builtins._()` should be considered
    # a possible `gettext` call.
    import builtins

    another = 42
    z = builtins._("{another} translation string")

    # Usually logging strings use `%`-style string interpolation,
    # but `logging` can be configured to use `{}` the same as f-strings,
    # so these should also be ignored.
    # See https://docs.python.org/3/howto/logging-cookbook.html#formatting-styles
    import logging

    logging.info("yet {another} non-f-string")

    # See https://fastapi.tiangolo.com/tutorial/path-params/
    from fastapi import FastAPI

    app = FastAPI()
    item_id = 42

    @app.get("/items/{item_id}")
    async def read_item(item_id):
        return {"item_id": item_id}

    from typing import TYPE_CHECKING

    if TYPE_CHECKING:
        from datetime import date

    t = "foo/{date}"
```

## Dictionary-like text

Text that resembles a dictionary literal is not treated as an incomplete f-string.

```py
# 测试eval函数,eval()函数用来执行一个字符串表达式，并返t表达式的值。另外，可以讲字符串转换成列表或元组或字典
a = "{1: 'a', 2: 'b'}"
```
