# `non-lowercase-function-name` (`N802`)

```toml
target-version = "py315"
lint.select = ["N802"]
```

## Function names

Function names containing uppercase letters are reported.

```py
import unittest


# snapshot: non-lowercase-function-name
def Bad():
    pass


# error: [non-lowercase-function-name] "Function name `_Bad` should be lowercase"
def _Bad():
    pass


# error: [non-lowercase-function-name] "Function name `BAD` should be lowercase"
def BAD():
    pass


# error: [non-lowercase-function-name] "Function name `BAD_FUNC` should be lowercase"
def BAD_FUNC():
    pass
```

```snapshot
error[N802]: Function name `Bad` should be lowercase
 --> src/mdtest_snippet.py:5:5
  |
5 | def Bad():
  |     ^^^
```

Lowercase functions and the `unittest` tear-down hooks are accepted. A test method with a mixed-case
name is still reported.

```py
def good():
    pass


def _good():
    pass


def good_func():
    pass


def tearDownModule():
    pass


class Test(unittest.TestCase):
    def tearDown(self):
        return super().tearDown()

    # snapshot: non-lowercase-function-name
    def testTest(self):
        assert True
```

```snapshot
error[N802]: Function name `testTest` should be lowercase
  --> src/mdtest_snippet.py:43:9
   |
43 |     def testTest(self):
   |         ^^^^^^^^
help: Consider adding `@typing.override` if this method overrides a method from a superclass
```

Functions marked with `typing.override` or `typing.overload` are exempt.

```py
from typing import override, overload


@override
def BAD_FUNC():
    pass


@overload
def BAD_FUNC():
    pass
```

AST visitor and transformer `visit_` methods are accepted, including on a subclass. Other methods
with mixed-case names are reported.

```py
import ast
from ast import NodeTransformer


class Visitor(ast.NodeVisitor):
    def visit_Constant(self, node):
        pass

    # error: [non-lowercase-function-name] "Function name `bad_Name` should be lowercase"
    def bad_Name(self):
        pass


class ExtendsVisitor(Visitor):
    def visit_Constant(self, node):
        pass


class Transformer(NodeTransformer):
    def visit_Constant(self, node):
        pass
```

HTTP request handlers may define `do_GET` and `do_OPTIONS`, but unrelated methods do not gain that
exemption.

```py
from http.server import BaseHTTPRequestHandler


class MyRequestHandler(BaseHTTPRequestHandler):
    def do_GET(self):
        pass

    # error: [non-lowercase-function-name] "Function name `dont_GET` should be lowercase"
    def dont_GET(self):
        pass


from http.server import CGIHTTPRequestHandler


class MyCGIRequestHandler(CGIHTTPRequestHandler):
    def do_OPTIONS(self):
        pass

    # error: [non-lowercase-function-name] "Function name `dont_OPTIONS` should be lowercase"
    def dont_OPTIONS(self):
        pass


from http.server import SimpleHTTPRequestHandler


class MySimpleRequestHandler(SimpleHTTPRequestHandler):
    def do_OPTIONS(self):
        pass

    # error: [non-lowercase-function-name] "Function name `dont_OPTIONS` should be lowercase"
    def dont_OPTIONS(self):
        pass
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N802"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Configured ignore patterns apply to functions and methods; unmatched mixed-case names are reported
in either scope.

```py
import unittest


def badAllowed():
    pass


# error: [non-lowercase-function-name] "Function name `stillBad` should be lowercase"
def stillBad():
    pass


class Test(unittest.TestCase):
    def badAllowed(self):
        return super().tearDown()

    # error: [non-lowercase-function-name] "Function name `stillBad` should be lowercase"
    def stillBad(self):
        return super().tearDown()
```
