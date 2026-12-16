# `django-all-with-model-form` (`DJ007`)

```toml
target-version = "py315"
lint.select = ["DJ007"]
```

## Model form fields

Using the string `"__all__"` as a model form’s fields is reported.

```py
from django import forms

class TestModelForm1(forms.ModelForm):
    class Meta:
        # snapshot: django-all-with-model-form
        fields = "__all__"
```

```snapshot
error[DJ007]: Do not use `__all__` with `ModelForm`, use `fields` instead
 --> src/mdtest_snippet.py:6:9
  |
6 |         fields = "__all__"
  |         ^^^^^^^^^^^^^^^^^^
```

The byte-string spelling is reported as well.

```py
class TestModelForm2(forms.ModelForm):
    class Meta:
        # snapshot: django-all-with-model-form
        fields = b"__all__"
```

```snapshot
error[DJ007]: Do not use `__all__` with `ModelForm`, use `fields` instead
  --> src/mdtest_snippet.py:10:9
   |
10 |         fields = b"__all__"
   |         ^^^^^^^^^^^^^^^^^^^
```

An explicit list of fields is accepted.

```py
class TestModelForm3(forms.ModelForm):  # ok
    class Meta:
        fields = ["foo"]
```
