# `django-exclude-with-model-form` (`DJ006`)

```toml
target-version = "py315"
lint.select = ["DJ006"]
```

## Model form fields

A model form should list included fields instead of excluding fields.

```py
from django import forms

class TestModelForm1(forms.ModelForm):
    class Meta:
        # snapshot: django-exclude-with-model-form
        exclude = ["bar"]
```

```snapshot
error[DJ006]: Do not use `exclude` with `ModelForm`, use `fields` instead
 --> src/mdtest_snippet.py:6:9
  |
6 |         exclude = ["bar"]
  |         ^^^^^^^
```

An explicit `fields` list is accepted.

```py
class TestModelForm2(forms.ModelForm):  # ok
    class Meta:
        fields = ["foo"]
```
