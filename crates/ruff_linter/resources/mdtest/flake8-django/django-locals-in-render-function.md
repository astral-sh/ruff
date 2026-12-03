# `django-locals-in-render-function` (`DJ003`)

```toml
target-version = "py315"
lint.select = ["DJ003"]
```

## Render context

Passing `locals()` as the positional context argument to `render` is reported.

```py
from django.shortcuts import render

def test_view1(request):
    # snapshot: django-locals-in-render-function
    return render(request, "index.html", locals())
```

```snapshot
error[DJ003]: Avoid passing `locals()` as context to a `render` function
 --> src/mdtest_snippet.py:5:42
  |
5 |     return render(request, "index.html", locals())
  |                                          ^^^^^^^^
```

The keyword context argument is checked too; only the `locals()` call is highlighted.

```py
def test_view2(request):
    # snapshot: django-locals-in-render-function
    return render(request, "index.html", context=locals())
```

```snapshot
error[DJ003]: Avoid passing `locals()` as context to a `render` function
 --> src/mdtest_snippet.py:8:50
  |
8 |     return render(request, "index.html", context=locals())
  |                                                  ^^^^^^^^
```

Omitting the context or passing a dictionary is accepted.

```py
def test_view3(request):  # ok
    return render(request, "index.html")

def test_view4(request):  # ok
    return render(request, "index.html", {})

def test_view5(request):  # ok
    return render(request, "index.html", context={})
```
